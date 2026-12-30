use crate::vad::SimpleVad;
use anyhow::{anyhow, Result};
use ort::session::Session;
use ort::value::Tensor;
use ort::environment::Environment;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static ORT_ENV: OnceLock<std::result::Result<Environment, String>> = OnceLock::new();

#[cfg(not(windows))]
fn find_onnxruntime_dll(model: &Path) -> Option<PathBuf> {
    Some(model.with_file_name(openagent_core::paths::ONNX_LIB)).filter(|p| p.is_file())
}

#[cfg(windows)]
fn find_onnxruntime_dll(model: &Path) -> Option<PathBuf> {
    let local_app_data = std::env::var("LOCALAPPDATA")
        .unwrap_or_else(|_| r"C:\Users\alish\AppData\Local".to_string());
    let candidates = [
        model.with_file_name("onnxruntime.dll"),
        PathBuf::from(r"C:\AppsNew\LocalJarvis\.venv\Lib\site-packages\onnxruntime\capi\onnxruntime.dll"),
        PathBuf::from(format!(r"{local_app_data}\Handy\onnxruntime.dll")),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

fn ensure_ort_env(model: &Path) -> Result<Environment> {
    let res = ORT_ENV.get_or_init(|| {
        let Some(dll) = find_onnxruntime_dll(model) else {
            return Err("ONNX Runtime is missing. Install the voice pack in Settings.".to_string());
        };
        let env = ort::init_from(&dll)
            .map_err(|e| format!("ort::init_from({}): {e}", dll.display()))?
            .build()
            .map_err(|e| format!("ort::EnvironmentBuilder::build: {e}"))?;
        tracing::info!("Loaded native ONNX Runtime dynamically from {}", dll.display());
        Ok(env)
    });
    match res {
        Ok(env) => Ok(env.clone()),
        Err(msg) => Err(anyhow!("{msg}")),
    }
}

/// Real neural Silero VAD (`silero_vad.onnx`) running locally on CPU via `onnxruntime.dll`.
/// Matches LocalJarvis's exact 512-sample (32ms @ 16kHz) streaming inference with 64-sample context
/// and `[2, 1, 128]` recurrent state, cleanly rejecting USB mic hum & fan noise while catching
/// natural speech at `p >= 0.50`.
pub struct SileroVad {
    session: Session,
    state: Vec<f32>,   // [2, 1, 128] = 256 f32s
    context: Vec<f32>, // 64 f32s
    in_speech: bool,
    speech_streak: usize,
    silence_frames: usize,
    silence_limit_frames: usize,
    threshold: f32,
    noise_floor: f32,
}

/// Minimum RMS energy required to start speech (rejects quiet fan/room hum and faint distant chatter).
/// Also scales dynamically with the tracked ambient `noise_floor` (SNR gate).
const MIN_SPEECH_RMS: f32 = 0.0052;
const MAX_ONSET_RMS: f32 = 0.045;
const CONTINUE_SPEECH_RMS: f32 = 0.0022;
const SNR_ONSET_MULTIPLIER: f32 = 2.2;
/// Require 3 consecutive voiced 32 ms frames (96 ms) before triggering speech.
/// The 384 ms pre-speech ring buffer ensures no opening consonants are lost.
const ONSET_FRAMES: usize = 3;

fn dynamic_onset_rms(noise_floor: f32) -> f32 {
    (noise_floor * SNR_ONSET_MULTIPLIER)
        .max(MIN_SPEECH_RMS)
        .min(MAX_ONSET_RMS)
}

fn dynamic_continue_rms(noise_floor: f32) -> f32 {
    (noise_floor * 1.15)
        .max(CONTINUE_SPEECH_RMS)
        .min(0.015)
}

fn update_noise_floor(noise_floor: f32, rms: f32, in_speech: bool, prob: f32) -> f32 {
    if in_speech || prob >= 0.45 {
        return noise_floor;
    }
    // Asymmetric tracking: fall quickly in quiet, adapt slowly upward to steady fan/AC/room hum.
    if rms < noise_floor {
        (noise_floor * 0.82 + rms * 0.18).clamp(0.0005, 0.025)
    } else {
        (noise_floor * 0.992 + rms * 0.008).clamp(0.0005, 0.025)
    }
}

/// Acoustic check on a finalized utterance buffer to filter faint distant chatter & click bursts.
pub fn is_background_audio(pcm_16k: &[f32], noise_floor: f32) -> bool {
    if pcm_16k.len() < 2_400 {
        // Under 150 ms of voiced audio is usually a cough/click/bump rather than a command.
        return true;
    }
    let mut sum_sq = 0.0f32;
    let mut peak_frame_rms = 0.0f32;
    for chunk in pcm_16k.chunks(512) {
        if chunk.is_empty() {
            continue;
        }
        let e: f32 = chunk.iter().map(|s| s * s).sum();
        sum_sq += e;
        let frame_rms = (e / chunk.len() as f32).sqrt();
        if frame_rms > peak_frame_rms {
            peak_frame_rms = frame_rms;
        }
    }
    let avg_rms = (sum_sq / pcm_16k.len() as f32).sqrt();
    let snr_peak = peak_frame_rms / noise_floor.max(0.0008);
    let snr_avg = avg_rms / noise_floor.max(0.0008);
    peak_frame_rms < MIN_SPEECH_RMS || (snr_peak < 2.3 && snr_avg < 1.6)
}

impl SileroVad {
    pub fn load(model_path: &Path, silence_ms: u64, frame_ms: u64) -> Result<Self> {
        if !model_path.is_file() {
            return Err(anyhow!("silero_vad.onnx not found at {}", model_path.display()));
        }
        let env = ensure_ort_env(model_path)?;
        let session = Session::builder(&env)
            .map_err(|e| anyhow!("Session::builder: {e}"))?
            .with_intra_threads(2)
            .map_err(|e| anyhow!("with_intra_threads: {e}"))?
            .with_inter_threads(1)
            .map_err(|e| anyhow!("with_inter_threads: {e}"))?
            .commit_from_file(model_path)
            .map_err(|e| anyhow!("failed to load {}: {e}", model_path.display()))?;

        let silence_limit_frames = ((silence_ms / frame_ms.max(1)).max(12)) as usize;
        Ok(Self {
            session,
            state: vec![0.0f32; 2 * 1 * 128],
            context: vec![0.0f32; 64],
            in_speech: false,
            speech_streak: 0,
            silence_frames: 0,
            silence_limit_frames,
            threshold: 0.72,
            noise_floor: 0.0018,
        })
    }

    pub fn noise_floor(&self) -> f32 {
        self.noise_floor
    }

    pub fn reset(&mut self) {
        self.state.fill(0.0);
        self.context.fill(0.0);
        self.in_speech = false;
        self.speech_streak = 0;
        self.silence_frames = 0;
    }

    pub fn reset_utterance(&mut self) {
        self.in_speech = false;
        self.speech_streak = 0;
        self.silence_frames = 0;
    }

    pub fn silence_limit_frames(&self) -> usize {
        self.silence_limit_frames
    }

    /// Runs Silero VAD on a 512-sample 16 kHz mono frame.
    /// Returns `(is_voiced_now, rms, speech_prob, utterance_ended)`.
    pub fn process(&mut self, frame: &[f32]) -> Result<(bool, f32, f32, bool)> {
        if frame.len() != 512 {
            return Err(anyhow!("SileroVad expects 512-sample frames, got {}", frame.len()));
        }
        let sum_sq: f32 = frame.iter().map(|s| s * s).sum();
        let rms = (sum_sq / frame.len() as f32).sqrt();

        let mut block = Vec::with_capacity(64 + 512);
        block.extend_from_slice(&self.context);
        block.extend_from_slice(frame);

        let input_tensor = Tensor::from_array(([1usize, 576usize], block))?;
        let state_tensor = Tensor::from_array(([2usize, 1usize, 128usize], self.state.clone()))?;
        let sr_tensor = Tensor::from_array((Vec::<usize>::new(), vec![16000_i64]))?;

        let outputs = self.session.run(ort::inputs![
            "input" => input_tensor,
            "state" => state_tensor,
            "sr" => sr_tensor,
        ])?;

        let (_, prob_slice) = outputs[0].try_extract_tensor::<f32>()?;
        let prob = prob_slice.first().copied().unwrap_or(0.0);

        let (_, next_state) = outputs[1].try_extract_tensor::<f32>()?;
        if next_state.len() == self.state.len() {
            self.state.copy_from_slice(next_state);
        }

        self.context.copy_from_slice(&frame[512 - 64..]);

        self.noise_floor = update_noise_floor(self.noise_floor, rms, self.in_speech, prob);
        let min_rms = if self.in_speech {
            dynamic_continue_rms(self.noise_floor)
        } else {
            dynamic_onset_rms(self.noise_floor)
        };
        let voiced = prob >= self.threshold && rms >= min_rms;
        if voiced {
            self.silence_frames = 0;
            if self.in_speech {
                return Ok((true, rms, prob, false));
            }
            self.speech_streak += 1;
            if self.speech_streak >= ONSET_FRAMES {
                self.in_speech = true;
                return Ok((true, rms, prob, false));
            }
            Ok((false, rms, prob, false))
        } else {
            self.speech_streak = 0;
            if self.in_speech {
                self.silence_frames += 1;
                if self.silence_frames >= self.silence_limit_frames {
                    self.in_speech = false;
                    self.silence_frames = 0;
                    return Ok((false, rms, prob, true));
                }
            }
            Ok((false, rms, prob, false))
        }
    }
}

/// Unified VAD that uses neural `SileroVad` whenever `silero_vad.onnx` + `onnxruntime.dll` are
/// available, and falls back to `SimpleVad` otherwise.
pub enum VadEngine {
    Silero(SileroVad),
    Fallback(SimpleVad),
}

impl VadEngine {
    pub fn load_or_fallback(vad_model_path: &Path, silence_ms: u64, frame_ms: u64) -> Self {
        match SileroVad::load(vad_model_path, silence_ms, frame_ms) {
            Ok(s) => {
                tracing::info!("Neural Silero VAD ready ({})", vad_model_path.display());
                Self::Silero(s)
            }
            Err(e) => {
                tracing::warn!("Silero VAD unavailable, using fallback RMS VAD: {e:#}");
                Self::Fallback(SimpleVad::new(silence_ms, frame_ms))
            }
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Silero(_) => "Silero Neural VAD",
            Self::Fallback(_) => "Adaptive RMS VAD",
        }
    }

    pub fn reset(&mut self) {
        match self {
            Self::Silero(s) => s.reset(),
            Self::Fallback(f) => f.reset(),
        }
    }

    pub fn reset_utterance(&mut self) {
        match self {
            Self::Silero(s) => s.reset_utterance(),
            Self::Fallback(f) => f.reset_utterance(),
        }
    }

    pub fn silence_limit_frames(&self) -> usize {
        match self {
            Self::Silero(s) => s.silence_limit_frames(),
            Self::Fallback(f) => f.silence_limit_frames(),
        }
    }

    pub fn noise_floor(&self) -> f32 {
        match self {
            Self::Silero(s) => s.noise_floor(),
            Self::Fallback(f) => f.noise_floor(),
        }
    }

    /// Returns `(is_voiced_now, rms, speech_prob, utterance_ended)`
    pub fn process(&mut self, frame: &[f32]) -> (bool, f32, f32, bool) {
        match self {
            Self::Silero(s) => match s.process(frame) {
                Ok(v) => v,
                Err(e) => {
                    tracing::warn!("SileroVad frame error: {e:#}");
                    (false, 0.0, 0.0, false)
                }
            },
            Self::Fallback(f) => {
                let (v, rms, ended) = f.process(frame);
                (v, rms, if v { 1.0 } else { 0.0 }, ended)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adaptive_snr_gate_separates_background_noise_from_commands() {
        let mut floor = 0.0020;
        // Steady fan/AC hum raises floor gently without jumping over real speech.
        for _ in 0..80 {
            floor = update_noise_floor(floor, 0.0040, false, 0.05);
        }
        assert!(floor > 0.0020 && floor < 0.0050, "floor={floor}");
        // Voiced speech must not poison the ambient noise floor.
        let before = floor;
        for _ in 0..20 {
            floor = update_noise_floor(floor, 0.05, false, 0.90);
        }
        assert_eq!(floor, before);

        // Short click (<150ms) and quiet distant murmur are rejected as background audio.
        let click = vec![0.02f32; 1_024];
        assert!(is_background_audio(&click, 0.003));
        let distant = vec![0.004f32; 16_000];
        assert!(is_background_audio(&distant, 0.003));
        // Clear nearby command passes cleanly.
        let command = vec![0.025f32; 16_000];
        assert!(!is_background_audio(&command, 0.003));
    }
}
