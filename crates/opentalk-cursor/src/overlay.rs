use crate::annotate::Ink;
use crate::panel::{escape_down, pump_messages, Panel};
use anyhow::Result;
use opentalk_core::{CursorStyle, PaletteColors, SteeringHub, ThemePalette};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};
const TIP: i32 = 40;
const FRAME_W: f32 = 224.0;
const FRAME_H: f32 = 82.0;

#[derive(Debug, Clone)]
pub struct CursorState {
    pub x: i32,
    pub y: i32,
    pub label: String,
    pub visible: bool,
}

enum CursorCmd {
    GlideTo {
        x: i32,
        y: i32,
        duration_ms: u64,
        label: String,
        ripple: bool,
    },
    Follow(i32, i32),
    Trace(Vec<Ink>),
    Hold(bool),
    SetStyle {
        style: CursorStyle,
        accent: (u8, u8, u8),
        accent_alt: (u8, u8, u8),
        ink: (u8, u8, u8),
    },
    Hide,
    Shutdown,
}

/// Click-through agent pointer. Status text belongs in the notch.
#[derive(Clone)]
pub struct CursorAnimator {
    tx: mpsc::Sender<CursorCmd>,
    hub: SteeringHub,
}

impl CursorAnimator {
    pub fn start(hub: SteeringHub, human_override: bool) -> Result<Self> {
        let (tx, rx) = mpsc::channel::<CursorCmd>();

        let worker = hub.clone();
        std::thread::Builder::new()
            .name("opentalk-cursor-overlay".into())
            .spawn(move || {
                if let Err(e) = run_overlay_loop(rx, worker, human_override) {
                    tracing::warn!("Cursor overlay thread ended: {e:#}");
                }
            })?;

        Ok(Self { tx, hub })
    }

    /// Presentation runs independently. Never put animation on the input path.
    pub fn glide_to(
        &self,
        x: i32,
        y: i32,
        duration_ms: u64,
        label: impl Into<String>,
        ripple: bool,
    ) -> bool {
        if self.hub.is_cancelled() || is_escape_pressed() {
            self.hub.request_cancel();
            return false;
        }
        let _ = self.tx.send(CursorCmd::GlideTo {
            x,
            y,
            duration_ms,
            label: label.into(),
            ripple,
        });
        true
    }

    /// Track submitted gesture samples. The renderer coalesces them at frame rate.
    pub fn follow(&self, x: i32, y: i32) {
        let _ = self.tx.send(CursorCmd::Follow(x, y));
    }

    pub(crate) fn trace(&self, ink: Vec<Ink>) {
        let _ = self.tx.send(CursorCmd::Trace(ink));
    }

    /// Keeps the AI cursor visibly pulsing throughout an active task instead of auto-fading.
    pub fn set_busy(&self, busy: bool) {
        let _ = self.tx.send(CursorCmd::Hold(busy));
    }

    /// Updates the live AI cursor shape and color scheme without restarting the overlay.
    pub fn set_style(&self, style: CursorStyle, palette: ThemePalette) {
        let colors = palette.colors();
        let _ = self.tx.send(CursorCmd::SetStyle {
            style,
            accent: PaletteColors::rgb(colors.accent),
            accent_alt: PaletteColors::rgb(colors.accent_alt),
            ink: PaletteColors::rgb(colors.contrast_ink),
        });
    }

    pub fn hide(&self) {
        let _ = self.tx.send(CursorCmd::Hide);
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(CursorCmd::Shutdown);
    }
}

type Point = (f32, f32);

struct Motion {
    start: Instant,
    from: Point,
    to: Point,
    velocity: Point,
    duration: f32,
    ripple: bool,
    tracking: bool,
    initial_alpha: f32,
}

struct Sample {
    pos: Point,
    velocity: Point,
    pulse: f32,
    alpha: f32,
}

impl Motion {
    fn sample(&self, now: Instant) -> Sample {
        let ms = now.saturating_duration_since(self.start).as_secs_f32() * 1000.;
        let t = (ms / self.duration).min(1.);
        let (dx, dy) = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        // Cubic Hermite interpolation carries momentum through a change of target.
        // The perpendicular offset and its slope both vanish at each end.
        let u = t * t * (3. - 2. * t);
        let du = 6. * t * (1. - t) / self.duration;
        let carry = t * (1. - t).powi(2) * self.duration;
        let dc = (1. - t) * (1. - 3. * t);
        let arc = if self.tracking {
            0.
        } else {
            16. * 0.07f32.min(42. / dx.hypot(dy).max(1.))
        };
        let bend = arc * t * t * (1. - t).powi(2);
        let db = 2. * arc * t * (1. - t) * (1. - 2. * t) / self.duration;
        let (vx, vy) = self.velocity;
        let arrival = ms - self.duration;
        let fade_in = self.initial_alpha + (1. - self.initial_alpha) * (ms / 65.).min(1.);
        Sample {
            pos: (
                self.from.0 + dx * u + vx * carry - dy * bend,
                self.from.1 + dy * u + vy * carry + dx * bend,
            ),
            velocity: (dx * du + vx * dc - dy * db, dy * du + vy * dc + dx * db),
            pulse: if self.ripple {
                (arrival / 310.).clamp(0., 1.)
            } else {
                0.
            },
            alpha: fade_in * ((630. - arrival) / 175.).clamp(0., 1.),
        }
    }
}

/// Time-based presentation used by the live overlay and deterministic captures.
pub struct PointerMotion {
    motion: Option<Motion>,
    last: Option<(Point, Instant)>,
    ink: Vec<Ink>,
    hold: bool,
    label: String,
    style: CursorStyle,
    accent: (u8, u8, u8),
    accent_alt: (u8, u8, u8),
    badge_ink: (u8, u8, u8),
}

impl Default for PointerMotion {
    fn default() -> Self {
        let colors = ThemePalette::default().colors();
        Self {
            motion: None,
            last: None,
            ink: Vec::new(),
            hold: false,
            label: String::new(),
            style: CursorStyle::default(),
            accent: PaletteColors::rgb(colors.accent),
            accent_alt: PaletteColors::rgb(colors.accent_alt),
            badge_ink: PaletteColors::rgb(colors.contrast_ink),
        }
    }
}

impl PointerMotion {
    pub fn set_hold(&mut self, hold: bool) {
        self.hold = hold;
    }

    pub fn set_style(
        &mut self,
        style: CursorStyle,
        accent: (u8, u8, u8),
        accent_alt: (u8, u8, u8),
        badge_ink: (u8, u8, u8),
    ) {
        self.style = style;
        self.accent = accent;
        self.accent_alt = accent_alt;
        self.badge_ink = badge_ink;
    }

    pub fn set_label(&mut self, label: impl Into<String>) {
        self.label = label.into();
    }

    pub fn target(&mut self, now: Instant, x: i32, y: i32, ms: u64, ripple: bool) {
        self.retarget(now, (x as f32, y as f32), ms, ripple, false);
    }

    fn retarget(&mut self, now: Instant, to: Point, ms: u64, ripple: bool, tracking: bool) {
        let current = self.sample(now);
        self.ink.clear();
        let previous = self
            .last
            .filter(|(_, at)| now.saturating_duration_since(*at) < Duration::from_secs(5));
        let from = current
            .as_ref()
            .filter(|s| s.alpha > 0.)
            .map(|s| s.pos)
            .or_else(|| previous.map(|(pt, _)| pt))
            .unwrap_or(to);
        let distance = (to.0 - from.0).hypot(to.1 - from.1);
        let duration = if distance < 1. {
            1.
        } else if tracking {
            29.
        } else {
            let base = ms.clamp(75, 340) as f32;
            (base * (0.54 + distance.sqrt() / 47.).min(1.32)).clamp(62., 360.)
        };
        let (vx, vy) = current.as_ref().map_or((0., 0.), |s| s.velocity);
        // Limit overshoot when an abrupt reversal is very close to the old target.
        let gain = (distance * 1.6 / (duration * vx.hypot(vy)).max(0.001)).min(1.);
        self.motion = Some(Motion {
            start: now,
            from,
            to,
            duration,
            ripple,
            tracking,
            velocity: (vx * gain, vy * gain),
            initial_alpha: current.map_or(0., |s| s.alpha),
        });
    }

    pub fn trace(&mut self, strokes: Vec<Ink>) {
        let Some(ink) = strokes.first() else { return };
        let (x, y) = ink.sample(0.).1;
        self.target(ink.start, x, y, ink.approach.as_millis() as u64, false);
        if let Some(m) = &mut self.motion {
            m.duration = (ink.approach.as_secs_f32() * 1000.).max(1.);
        }
        self.ink = strokes;
    }

    fn sample(&self, now: Instant) -> Option<Sample> {
        let m = self.motion.as_ref()?;
        let count = self.ink.partition_point(|s| now >= s.start);
        if count == 0 {
            let mut s = m.sample(now);
            if self.hold {
                let ms = now.saturating_duration_since(m.start).as_secs_f32() * 1000.;
                let fade_in = m.initial_alpha + (1. - m.initial_alpha) * (ms / 65.).min(1.);
                s.alpha = s.alpha.max(fade_in.min(0.94));
            }
            return Some(s);
        }
        let ink = &self.ink[count - 1];
        if now < ink.start + ink.approach {
            if count == 1 {
                return Some(m.sample(now));
            }
            let (x, y) = self.ink[count - 2].sample(1.).1;
            let (tx, ty) = ink.sample(0.).1;
            let transition = Motion {
                start: ink.start,
                from: (x as f32, y as f32),
                to: (tx as f32, ty as f32),
                duration: ink.approach.as_secs_f32() * 1000.,
                velocity: (0., 0.),
                ripple: false,
                tracking: false,
                initial_alpha: 1.,
            };
            return Some(transition.sample(now));
        }
        let (x, y) = ink.sample(ink.progress(now)).1;
        let elapsed = now.saturating_duration_since(ink.end()).as_secs_f32();
        let alpha = ((0.43 - elapsed) / 0.18).clamp(0., 1.);
        Some(Sample {
            pos: (x as f32, y as f32),
            velocity: (0., 0.),
            pulse: 0.,
            alpha: if self.hold { alpha.max(0.94) } else { alpha },
        })
    }

    pub fn hide(&mut self) {
        self.motion = None;
        self.ink.clear();
    }

    pub fn frame(&mut self, now: Instant) -> Option<(i32, i32, Pixmap, f32)> {
        let m = self.motion.as_ref()?;
        let sample = self.sample(now)?;
        if sample.alpha == 0. && now > m.start {
            self.hide();
            return None;
        }
        self.last = Some((sample.pos, now));
        let breathe = if self.hold && sample.pulse == 0. {
            (now.saturating_duration_since(m.start).as_secs_f32() * 4.2).sin()
        } else {
            0.
        };
        let frame = pointer_frame(
            sample.pulse,
            sample.velocity,
            breathe,
            Some(&self.label),
            self.style,
            self.accent,
            self.accent_alt,
            self.badge_ink,
        )?;
        Some((
            sample.pos.0.round() as i32 - TIP,
            sample.pos.1.round() as i32 - TIP,
            frame,
            sample.alpha,
        ))
    }
}

fn run_overlay_loop(
    rx: mpsc::Receiver<CursorCmd>,
    hub: SteeringHub,
    _human_override: bool,
) -> Result<()> {
    let panel = Panel::new("OpentalkCursorOverlayClass", "Mochi Cursor")?;
    let mut pointer = PointerMotion::default();
    let mut visible = false;
    let mut next_frame = Instant::now();
    let mut pending = None;
    'worker: loop {
        pump_messages();
        let timeout = if pointer.motion.is_some() || pending.is_some() {
            next_frame.saturating_duration_since(Instant::now())
        } else {
            Duration::from_millis(100)
        };
        match rx.recv_timeout(timeout) {
            Err(mpsc::RecvTimeoutError::Disconnected) | Ok(CursorCmd::Shutdown) => break,
            Ok(first) => {
                for cmd in std::iter::once(first).chain(rx.try_iter().take(256)) {
                    match cmd {
                        CursorCmd::Shutdown => break 'worker,
                        CursorCmd::Hide => {
                            pointer.hide();
                            pending = None;
                        }
                        CursorCmd::GlideTo {
                            x,
                            y,
                            duration_ms,
                            label,
                            ripple,
                        } => {
                            pointer.set_label(label);
                            pointer.target(Instant::now(), x, y, duration_ms, ripple);
                            pending = None;
                        }
                        CursorCmd::Trace(ink) => {
                            pointer.trace(ink);
                            pending = None;
                        }
                        CursorCmd::Hold(busy) => pointer.set_hold(busy),
                        CursorCmd::SetStyle {
                            style,
                            accent,
                            accent_alt,
                            ink,
                        } => pointer.set_style(style, accent, accent_alt, ink),
                        CursorCmd::Follow(x, y) => pending = Some((x as f32, y as f32)),
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if visible && is_escape_pressed() {
            hub.request_cancel();
        }
        let now = Instant::now();
        if hub.is_cancelled() {
            pointer = PointerMotion::default();
            pending = None;
        }
        if pointer.motion.is_some() || pending.is_some() {
            if now < next_frame {
                continue;
            }
            if let Some(target) = pending.take() {
                pointer.retarget(now, target, 0, false, true);
            }
            if let Some((x, y, frame, alpha)) = pointer.frame(now) {
                #[cfg(target_os = "macos")]
                panel.present_scaled(x, y, &frame, CURSOR_SCALE, alpha);
                #[cfg(not(target_os = "macos"))]
                panel.present(x, y, &frame, alpha);
                if !visible {
                    panel.set_visible(true);
                    visible = true;
                }
                next_frame = now + Duration::from_micros(13_889);
            }
        }
        if visible && pointer.motion.is_none() {
            panel.set_visible(false);
            visible = false;
        }
    }
    Ok(())
}

#[test]
fn glide_reaches_target_before_pulse_and_fades_even_without_hide() {
    let start = Instant::now();
    let m = Motion {
        start,
        from: (10., 20.),
        to: (-600., 90.),
        duration: 180.,
        ripple: true,
        tracking: false,
        velocity: (0., 0.),
        initial_alpha: 1.,
    };
    assert_eq!(m.sample(start).pos, m.from);
    assert_eq!(m.sample(start + Duration::from_millis(180)).pos, m.to);
    assert!(m.sample(start + Duration::from_millis(250)).pulse > 0.);
    assert_eq!(m.sample(start + Duration::from_millis(1100)).alpha, 0.);
}

const CURSOR_SCALE: f32 = if cfg!(target_os = "macos") { 2.0 } else { 1.0 };

/// The hot spot stays at `(TIP, TIP)` even during a press or a turn, with a sleek live pill badge.
#[allow(clippy::too_many_arguments)]
fn pointer_frame(
    pulse: f32,
    velocity: (f32, f32),
    breathe: f32,
    raw_label: Option<&str>,
    style: CursorStyle,
    accent: (u8, u8, u8),
    accent_alt: (u8, u8, u8),
    badge_ink: (u8, u8, u8),
) -> Option<Pixmap> {
    let pw = (FRAME_W * CURSOR_SCALE).round() as u32;
    let ph = (FRAME_H * CURSOR_SCALE).round() as u32;
    let mut frame = Pixmap::new(pw, ph)?;
    let (x, y) = (TIP as f32, TIP as f32);
    let base_scale = Transform::from_scale(CURSOR_SCALE, CURSOR_SCALE);
    let mut paint = Paint::default();
    paint.anti_alias = true;

    if style != CursorStyle::Mochi {
        // Luminous themed halo ring around the click-through AI cursor.
        let outer_r = if style == CursorStyle::Ring { 18. + 2.0 * breathe } else { 22. + 2.2 * breathe };
        let outer_fill_a = (56. + 18. * breathe).clamp(24., 96.) as u8;
        if let Some(outer) = PathBuilder::from_circle(x, y, outer_r) {
            paint.set_color_rgba8(accent.0, accent.1, accent.2, outer_fill_a);
            frame.fill_path(&outer, &paint, FillRule::Winding, base_scale, None);
            paint.set_color_rgba8(accent_alt.0, accent_alt.1, accent_alt.2, 225);
            frame.stroke_path(
                &outer,
                &paint,
                &Stroke { width: if style == CursorStyle::Ring { 2.4 } else { 2.0 }, ..Default::default() },
                base_scale,
                None,
            );
        }
        if let Some(inner) = PathBuilder::from_circle(x, y, 10.5) {
            paint.set_color_rgba8(accent.0, accent.1, accent.2, 104);
            frame.fill_path(&inner, &paint, FillRule::Winding, base_scale, None);
        }

    }

    // Themed click ripple animation.
    if raw_label.is_some() && pulse > 0. && pulse < 1. {
        let radius = 8. + 26. * (1. - (1. - pulse).powi(2));
        let circle = PathBuilder::from_circle(x, y, radius)?;
        let fade = (1. - pulse).powi(2);
        paint.set_color_rgba8(accent.0, accent.1, accent.2, (88. * fade) as u8);
        frame.fill_path(&circle, &paint, FillRule::Winding, base_scale, None);
        for (width, color) in [(3.4, (accent.0, accent.1, accent.2, 150.)), (1.6, (accent_alt.0, accent_alt.1, accent_alt.2, 255.))] {
            paint.set_color_rgba8(color.0, color.1, color.2, (color.3 * fade) as u8);
            frame.stroke_path(
                &circle,
                &paint,
                &Stroke { width, ..Default::default() },
                base_scale,
                None,
            );
        }
    }

    let press = (pulse * 2.6).min(1.) * std::f32::consts::PI;
    let scale = 1. - 0.12 * press.sin();
    let angle = (velocity.0 * 0.03).clamp(-0.14, 0.14);
    let (s, c) = angle.sin_cos();
    let pose = Transform::from_row(scale * c, scale * s, -scale * s, scale * c, x, y)
        .post_scale(CURSOR_SCALE, CURSOR_SCALE);
    let round_stroke = Stroke {
        width: 2.4,
        line_cap: tiny_skia::LineCap::Round,
        line_join: tiny_skia::LineJoin::Round,
        ..Default::default()
    };

    match style {
        CursorStyle::Mochi => {
            draw_mochi(&mut frame, pose, accent, press.sin() > 0.48)?;
        }
        CursorStyle::Rounded => {
            let path = rounded_polygon_path(&[
                ((0.0, 0.0), 1.6),
                ((1.5, 21.5), 2.4),
                ((6.8, 16.0), 2.0),
                ((14.5, 16.0), 2.4),
            ])?;
            paint.set_color_rgba8(8, 8, 13, 225);
            frame.stroke_path(&path, &paint, &round_stroke, pose, None);
            paint.set_color_rgba8(245, 245, 247, 255);
            frame.fill_path(&path, &paint, FillRule::Winding, pose, None);
        }
        CursorStyle::Classic => {
            let mut pb = PathBuilder::new();
            pb.move_to(0.0, 0.0);
            pb.line_to(1.0, 21.0);
            pb.line_to(6.2, 15.8);
            pb.line_to(14.0, 15.4);
            pb.close();
            let path = pb.finish()?;
            paint.set_color_rgba8(8, 8, 13, 235);
            frame.stroke_path(
                &path,
                &paint,
                &Stroke { width: 2.2, line_join: tiny_skia::LineJoin::Miter, ..Default::default() },
                pose,
                None,
            );
            paint.set_color_rgba8(250, 250, 252, 255);
            frame.fill_path(&path, &paint, FillRule::Winding, pose, None);
        }
        CursorStyle::Ring => {
            if let Some(ring) = PathBuilder::from_circle(x, y, 7.5 * scale) {
                paint.set_color_rgba8(8, 8, 13, 210);
                frame.stroke_path(&ring, &paint, &Stroke { width: 4.0, ..Default::default() }, base_scale, None);
                paint.set_color_rgba8(248, 246, 242, 255);
                frame.stroke_path(&ring, &paint, &Stroke { width: 2.2, ..Default::default() }, base_scale, None);
            }
            if let Some(dot) = PathBuilder::from_circle(x, y, 2.8 * scale) {
                paint.set_color_rgba8(accent_alt.0, accent_alt.1, accent_alt.2, 255);
                frame.fill_path(&dot, &paint, FillRule::Winding, base_scale, None);
            }
        }
        CursorStyle::Diamond => {
            let path = rounded_polygon_path(&[
                ((0.0, 0.0), 1.4),
                ((3.8, 15.5), 1.8),
                ((10.5, 10.5), 2.0),
                ((15.5, 3.8), 1.8),
            ])?;
            paint.set_color_rgba8(8, 8, 13, 225);
            frame.stroke_path(&path, &paint, &round_stroke, pose, None);
            paint.set_color_rgba8(248, 246, 242, 255);
            frame.fill_path(&path, &paint, FillRule::Winding, pose, None);
        }
    }

    let Some(raw_label) = raw_label else { return Some(frame); };
    // Sleek themed "Mochi" / live-action pill badge below-right of the cursor tail.
    let font = crate::typography::inter(true);
    let fallback_label = opentalk_core::branding::APP_NAME;
    let badge_text = if raw_label.trim().is_empty() {
        fallback_label.to_string()
    } else {
        raw_label.trim().to_string()
    };
    let bx = if style == CursorStyle::Mochi { 70.0_f32 } else { 54.0_f32 };
    let by = 54.0_f32;
    let bh = 20.0_f32;
    let font_px = 10.2 * CURSOR_SCALE;
    let max_text_px = (FRAME_W - bx - 18.0) * CURSOR_SCALE;
    let shown = crate::typography::fit(&badge_text, font_px, font, max_text_px);
    let text_w = crate::typography::measure_text(&shown, font_px, font) / CURSOR_SCALE;
    let bw = (text_w + 14.0).clamp(48.0, FRAME_W - bx - 4.0);
    if let Some(pill) = rounded_pill_path(bx, by, bw, bh, 9.0) {
        paint.set_color_rgba8(accent.0, accent.1, accent.2, 238);
        frame.fill_path(&pill, &paint, FillRule::Winding, base_scale, None);
        paint.set_color_rgba8(accent_alt.0, accent_alt.1, accent_alt.2, 215);
        frame.stroke_path(&pill, &paint, &Stroke { width: 1.0, ..Default::default() }, base_scale, None);
    }
    if let Some(f) = font {
        crate::typography::draw_text(
            &mut frame,
            f,
            &shown,
            font_px,
            ((bx + 7.0) * CURSOR_SCALE).round() as i32,
            ((by + 13.6) * CURSOR_SCALE).round() as i32,
            badge_ink,
        );
    }
    Some(frame)
}

// One silhouette for the picker, moving overlay and press feedback. The
// left ear begins at local (0,0), the pivot used by the live pointer.
fn draw_mochi(frame: &mut Pixmap, pose: Transform, accent: (u8,u8,u8), blink: bool) -> Option<()> {
    let mut pen = Paint::default();
    pen.anti_alias = true;
    let ink = (34, 30, 48);
    let cream = (255, 249, 233);
    let rose = (255, 151, 157);
    let mut draw = |path: tiny_skia::Path, color: (u8,u8,u8), width: f32| {
        pen.set_color_rgba8(color.0,color.1,color.2,255);
        if width > 0. {
            let stroke = Stroke { width, line_cap: tiny_skia::LineCap::Round,
                line_join: tiny_skia::LineJoin::Round, ..Default::default() };
            frame.stroke_path(&path,&pen,&stroke,pose,None);
        } else {
            frame.fill_path(&path,&pen,FillRule::Winding,pose,None);
        }
    };
    let mut head = PathBuilder::new();
    head.move_to(0.,0.);
    head.line_to(9.,4.9);
    head.quad_to(12.,4.1,15.2,5.1);
    head.line_to(22.5,1.6);
    head.quad_to(23.5,1.3,23.4,2.6);
    head.line_to(22.9,10.);
    head.cubic_to(28.,18.4,21.,23.,12.,23.);
    head.cubic_to(2.,23.,-3.,17.8,1.2,10.);
    head.close();
    let path = head.finish()?;
    draw(path.clone(),cream,3.8);
    draw(path.clone(),ink,2.4);
    draw(path,cream,0.);
    for (x,sign) in [(1.5,1.),(22.,-1.)] {
        let mut ear = PathBuilder::new();
        ear.move_to(x, if sign>0. {2.4} else {3.6});
        ear.line_to(x+4.7*sign,6.);
        ear.line_to(x+0.8*sign,9.);
        ear.close();
        draw(ear.finish()?,rose,0.);
    }
    for x in [7.,17.] {
        if blink {
            let mut lid=PathBuilder::new();
            lid.move_to(x-1.65,13.8);
            lid.quad_to(x,11.3,x+1.65,13.8);
            draw(lid.finish()?,ink,1.45);
        } else {
            draw(PathBuilder::from_circle(x,13.,1.65)?,ink,0.);
            draw(PathBuilder::from_circle(x-0.4,12.4,0.52)?,cream,0.);
        }
        let cheek = if x<12. {4.7} else {19.3};
        let mut blush=PathBuilder::new();
        blush.move_to(cheek-0.9,16.); blush.line_to(cheek+0.9,16.);
        draw(blush.finish()?,rose,1.9);
    }
    let mut mouth=PathBuilder::new();
    mouth.move_to(9.6,15.6);
    mouth.quad_to(10.6,17.4,12.,15.4);
    mouth.quad_to(13.4,17.4,14.4,15.6);
    draw(mouth.finish()?,ink,1.15);
    // A theme-colored bell, separated by a dark rim on light fur.
    draw(PathBuilder::from_circle(12.,22.5,2.8)?,ink,0.);
    draw(PathBuilder::from_circle(12.,22.5,1.95)?,accent,0.);
    draw(PathBuilder::from_circle(11.6,21.9,0.55)?,cream,0.);
    Some(())
}

/// Rasterize the real pointer with no activity label for settings thumbnails.
pub fn cursor_sample(style: CursorStyle, theme: ThemePalette, pressed: bool) -> Option<Pixmap> {
    let colors = theme.colors();
    let img = pointer_frame(if pressed {0.19} else {0.}, (0.,0.),0., None,style,
        PaletteColors::rgb(colors.accent),PaletteColors::rgb(colors.accent_alt),
        PaletteColors::rgb(colors.contrast_ink))?;
    let (left,side) = if style == CursorStyle::Mochi {(36.,33.)} else {(15.,50.)};
    let origin = (left*CURSOR_SCALE) as i32;
    let edge = (side*CURSOR_SCALE) as u32;
    img.clone_rect(tiny_skia::IntRect::from_xywh(origin,origin,edge,edge)?)
}

#[test]
fn mochi_keeps_the_hotspot_and_blinks_across_palettes() {
    for theme in ThemePalette::ALL {
        let open=cursor_sample(CursorStyle::Mochi,theme,false).unwrap();
        let closed=cursor_sample(CursorStyle::Mochi,theme,true).unwrap();
        let tip=(4.*CURSOR_SCALE) as u32;
        for pic in [&open,&closed] {
            assert!(pic.pixel(tip,tip).unwrap().alpha()>200);
            assert_eq!(pic.pixel(0,0).unwrap().alpha(),0);
        }
        assert_ne!(open.data(),closed.data());
    }
    for style in CursorStyle::ALL {
        assert_eq!(CursorStyle::from_index(style.to_index()),style);
    }
}

fn rounded_polygon_path(verts: &[((f32, f32), f32)]) -> Option<tiny_skia::Path> {
    let n = verts.len();
    if n < 3 {
        return None;
    }
    let mut pb = PathBuilder::new();
    for i in 0..n {
        let (prev, _) = verts[(i + n - 1) % n];
        let (cur, radius) = verts[i];
        let (next, _) = verts[(i + 1) % n];
        let (v1x, v1y) = (prev.0 - cur.0, prev.1 - cur.1);
        let (v2x, v2y) = (next.0 - cur.0, next.1 - cur.1);
        let l1 = v1x.hypot(v1y).max(0.001);
        let l2 = v2x.hypot(v2y).max(0.001);
        let r = radius.min(l1 * 0.4).min(l2 * 0.4);
        let p_in = (cur.0 + v1x / l1 * r, cur.1 + v1y / l1 * r);
        let p_out = (cur.0 + v2x / l2 * r, cur.1 + v2y / l2 * r);
        if i == 0 {
            pb.move_to(p_in.0, p_in.1);
        } else {
            pb.line_to(p_in.0, p_in.1);
        }
        pb.quad_to(cur.0, cur.1, p_out.0, p_out.1);
    }
    pb.close();
    pb.finish()
}

fn rounded_pill_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.552_284_8;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

fn is_escape_pressed() -> bool {
    !crate::input::is_synthetic_escape_active() && escape_down()
}

#[test]
fn pointer_preserves_position_and_momentum_when_redirected() {
    let mut p = PointerMotion::default();
    let start = Instant::now();
    p.target(start, 50, 80, 180, true);
    assert_eq!(p.motion.as_ref().unwrap().from, (50., 80.));
    let at = |ms| start + Duration::from_millis(ms);
    p.target(at(100), 320, 200, 180, false);
    let before = p.motion.as_ref().unwrap().sample(at(155));
    p.target(at(155), -730, 400, 180, true);
    let after = p.motion.as_ref().unwrap().sample(at(155));
    assert_eq!(before.pos, after.pos);
    assert_eq!(before.velocity, after.velocity);
    assert!(p.frame(at(540)).is_some());
    assert!(p.frame(at(1500)).is_none());
    p.target(at(1700), 240, 200, 100, false);
    assert_eq!(p.motion.as_ref().unwrap().from, (-730., 400.));
    p.hide();
    assert!(p.frame(at(1800)).is_none());
    p.target(at(9000), 80, 40, 0, false);
    assert_eq!(p.motion.as_ref().unwrap().from, (80., 40.));
}

#[test]
fn pen_lifts_between_marks_without_drawing_a_connector() {
    use crate::annotate::{annotation_frame, AnnotationItem};
    let line = |x| AnnotationItem::Line {
        points: vec![(x, 50), (x + 100, 50)],
        color: None,
        width: None,
    };
    let items = [line(0), line(500)];
    let start = Instant::now();
    let strokes = Ink::sequence(&items, start, 150);
    let mut pointer = PointerMotion::default();
    pointer.trace(strokes.clone());
    let between = strokes[1].start + strokes[1].approach / 2;
    let position = pointer.sample(between).unwrap().pos;
    assert!(position.0 > 100. && position.0 < 500.);
    let (x, _, pm) = annotation_frame(&items, &strokes, between).unwrap();
    assert!(x + (pm.width() as i32) < 500);
    assert_eq!(pointer.sample(strokes[1].end()).unwrap().pos, (600., 50.));
    pointer.hide();
    assert!(pointer.frame(between).is_none());
}

#[test]
fn busy_hold_keeps_cursor_visible_until_released() {
    let mut p = PointerMotion::default();
    let start = Instant::now();
    p.set_hold(true);
    p.target(start, 300, 400, 120, false);
    assert!(p.frame(start + Duration::from_millis(2500)).is_some());
    p.set_hold(false);
    assert!(p.frame(start + Duration::from_millis(2500)).is_none());
}
