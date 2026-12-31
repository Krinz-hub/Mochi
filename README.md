<div align="center">

<img src="assets/brand/mochi-app.png" width="88" alt="Mochi app icon" />

# Mochi

<p align="center">
  <a href="https://github.com/Krinz-hub/Mochi/actions/workflows/ci.yml?query=branch%3Amain+event%3Apush"><img src="https://github.com/Krinz-hub/Mochi/actions/workflows/ci.yml/badge.svg?branch=main&amp;event=push" alt="CI on main"></a>
  <a href="https://github.com/Krinz-hub/Mochi/releases/latest"><img src="https://img.shields.io/github/v/release/Krinz-hub/Mochi?label=release" alt="Latest release"></a>
  <a href="https://github.com/Krinz-hub/Mochi/releases"><img src="https://img.shields.io/github/downloads/Krinz-hub/Mochi/total?label=downloads" alt="Downloads of all releases"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Krinz-hub/Mochi" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/macOS-14%2B%20Apple%20Silicon-black?logo=apple" alt="macOS 14 or later on Apple Silicon">
  <img src="https://img.shields.io/badge/Windows-x64-0078D4" alt="Windows x64">
  <img src="https://img.shields.io/badge/Linux-x86__64%20%2F%20ARM64-555555" alt="Linux x86-64 and ARM64">
</p>

**Talk or type to get things done on your computer.**

[Quickstart](#quickstart) · [Downloads](#downloads) · [How It Works](#how-it-works) · [Latest Improvements](#latest-improvements) · [Advanced Features](#advanced-features) · [Screenshots](#screenshots) · [MCP](#use-it-from-other-agents-mcp) · [Privacy & Safety](#appearance-voice-and-privacy) · [Status & Limits](#status-and-limitations) · [Changelog](CHANGELOG.md)

</div>

<p align="center">
  <img src="assets/screenshots/home.png" width="760" alt="Mochi home screen in the Azuki · Rose palette (sample preview data)" />
</p>
<p align="center"><sub>Mochi home screen in the default <strong>Azuki · Rose</strong> palette (sample preview data via <code>mochi snap</code>). <em>Formerly Opentalk · MIT License · Not affiliated with OpenAI.</em></sub></p>

Mochi is an open-source desktop assistant for macOS, Windows, and Linux, built in Rust. Ask a question, open an app, or hand off a multi-step task from the floating command bar. Bring your own AI account or API key, and optionally transcribe speech on-device.

> **Official links:** Code and downloads live only at [github.com/Krinz-hub/Mochi](https://github.com/Krinz-hub/Mochi) and its [Releases page](https://github.com/Krinz-hub/Mochi/releases). Verify downloaded installers against the release's `SHA256SUMS` file below.

---

## Quickstart

1. **Install.** Download the [Windows installer](#downloads) or [build from source](#build-and-run-from-source) on macOS, Windows, or Linux.
2. **Set it up.** Follow onboarding to grant OS permissions (on macOS: Screen Recording, Accessibility, and optionally Microphone), optionally download a local speech pack, and connect a signed-in AI CLI or API key.
3. **Use it.** Click the floating notch or press the microphone hotkey (default preview: `Alt + Shift + Space`) and speak or type. Say **“Hey Mochi”** when wake mode is enabled. Click **Stop** on the notch or companion at any time (on Wayland, bind `mochi control stop`).

---

## Downloads

[Mochi 5.1.2](https://github.com/Krinz-hub/Mochi/releases/tag/v5.1.2) separates chat from desktop actions, checkpoints long runs, filters voice interruptions, skips redundant browser CV polling, and sends lossless DOM deltas on warm persistent sessions. See the [changelog](CHANGELOG.md) and [before/after benchmarks](docs/before-after-improvements.md).

<p>
  <a href="https://github.com/Krinz-hub/Mochi/releases/download/v5.1.2/Mochi-Setup.exe"><img src="https://img.shields.io/badge/Download-Mochi%20for%20Windows-0078D4?style=for-the-badge&logo=windows" alt="Download Mochi for Windows"></a>
</p>

| Platform | 5.1.2 downloads | Availability |
| --- | --- | --- |
| Windows | [Mochi-Setup.exe](https://github.com/Krinz-hub/Mochi/releases/download/v5.1.2/Mochi-Setup.exe) · [SHA256SUMS-Windows.txt](https://github.com/Krinz-hub/Mochi/releases/download/v5.1.2/SHA256SUMS-Windows.txt) | Per-user installer. See the [Devanagari font note](#known-limitations-and-release-gaps). |
| macOS 14+ (Apple Silicon) | [Build from source](#build-and-run-from-source) | Signed installer pending Developer ID configuration. |
| Linux (x86-64 / ARM64) | [GitHub Actions artifacts](https://github.com/Krinz-hub/Mochi/actions/runs/52995374959) · [Build from source](#build-and-run-from-source) | Build checks passed. Artifacts require GitHub sign-in and expire. |

### Check a download

Download `SHA256SUMS-Windows.txt` from the same release, then verify the hash in PowerShell:

```powershell
(Get-FileHash Mochi-Setup.exe -Algorithm SHA256).Hash
Select-String -Path SHA256SUMS-Windows.txt -Pattern Mochi-Setup.exe -SimpleMatch
```

If the hashes do not match, delete the file. (Detached Ed25519 signature status is noted under [Known Limitations](#known-limitations-and-release-gaps).)

---

## How It Works

```mermaid
flowchart LR
    In["Voice (optional local STT)<br/>or Typed Text"] --> H["Agent Harness"]
    H -->|"standalone question"| Chat["AI Model → Reply<br/>(no screen scan, no tools)"]
    H -->|"local shortcut /<br/>opt-in Reflex"| G["Execution Gate, Consent<br/>& Target Verification"]
    H -->|"desktop task"| S["UIA / AX / AT-SPI<br/>(+ CV / screenshot if needed)"]
    S -->|"full DOM or<br/>harness DOM delta"| P["AI Model<br/>(CLI or API key)"]
    P -->|"actions (streamed<br/>when enabled)"| G
    G --> E["Executor & AI Cursor"]
    E --> OS["Your Desktop"]
    OS -->|"fresh state"| S
    Confirm["You: Approve / Deny"] -.-> G
    Stop["You: Stop"] -.->|"cancels scan, model & input"| H
```

- **Standalone questions** (`chat_only`) skip the initial screen scan and block any tool calls so chat replies stay pure text.
- **Instant local commands** (`stop`, status, local shortcuts in `controller.rs`) and optional **Local Reflex** (`Dive-Reflex-0.6B` when installed) bypass the cloud model.
- **Desktop tasks** inspect native accessibility trees first, compute lossless DOM deltas inside `harness.rs` on warm persistent sessions, and fall back to CV/screenshots only where needed (raw `(x, y)` clicks, canvases, sparse/GPU windows, navigation).
- **Stop** aborts UIA scans, in-flight provider calls, and active executor actions via `SteeringHub`, releasing held inputs. **Confirmations** gate risky actions right before execution.

---

## Latest Improvements

Real changes shipped in `5.1.1`, `5.1.2`, and current `main` (measurements from Apple M2 MacBook Air in [docs/before-after-improvements.md](docs/before-after-improvements.md)):

- **Faster post-click browser clicks (`5.1.2`):** Targeted `click` / `select` / `toggle` on accessible browser controls (`btn`, `link`, `tab`, `menu`, `chk`, `rad`, `item`, `>= 12` interactive nodes) skips redundant CV capture/polling (`224.8 ms` → `24.0 ms` settle warm std; **`~200.8 ms/click` saved**, `~192.1 ms/click` realtime).
- **Lossless DOM deltas (`5.1.2`):** Warm persistent sessions (`Antigravity` / `Codex`) send only added/changed/removed nodes instead of resending 90 nodes (`11,153` → `2,391 tok`, **`78.6%` saved** over a 5-turn Chrome workflow), falling back to the full DOM on window/tab/ID shifts or `>= 45%` diff.
- **Chat vs. desktop task separation (`5.1.2`):** Standalone questions skip the initial screen scan, shorten direct API prompts, and reject speculative desktop actions.
- **Multi-step reliability & checkpoints (`5.1.2`):** Tracks recent attempts during long runs, recognizes numbered lists/repeated commands, and rejects premature “what next?” `done` replies on unfinished multi-step tasks (capped at 2 retries).
- **Stronger voice noise & interruption filtering (`5.1.2`):** Added a `~140 Hz` high-pass energy gate, stricter SNR/onset thresholds (`ONSET_FRAMES = 3`), removed the 2-word background bypass, and required final speech for unaddressed interruptions and spoken confirmations (emergency stop stays immediate).
- **Live token usage & calmer UI (`5.1.1` → `5.1.2`):** Exact usage parsing across OpenAI, Anthropic, Gemini, Claude stream-json, Codex app-server, and ACP inside **Settings → Model**, simplified into a minimal hairline row (`Rate / Used / Remaining / Saved`, `-79` net lines).
- **Auth & voice shutdown fixes (`5.1.1`):** Skips cold `agy acp` background warm-up when signed out, waits up to `1 s` for the mic thread to drop the stream on quit, and uses non-blocking retry backoff (`recv_timeout(2s)`).
- **Devanagari font fallback (`main`, after `v5.1.2`):** Bundles Noto Sans Devanagari Regular/SemiBold (`assets/fonts/`) for overlays when system fonts lack Hindi, Marathi, or Nepali glyphs.

---

## Advanced Features

- **Bring your own AI account or key:** 8 CLI subscriptions (**OpenCode**, **ChatGPT / Codex**, **Antigravity**, **Claude Code**, **Cursor**, **Grok**, **Kiro**, **Pi**) and 4 API/SDK providers (**OpenAI**, **Anthropic**, **Gemini**, **Freebuff / Codebuff SDK**). Historical latency notes: [MODELS.md](MODELS.md).
- **Optional on-device speech recognition:** Downloaded local packs (`Cohere Transcribe 2 Nano` recommended, `GigaAM v4`, `Qwen3-ASR`, `Whisper Small (Urdu)`, `Parakeet Ultra`, legacy `Moonshine Medium`) with **“Hey Mochi”** (and legacy **“Hey Opentalk”**) wake mode.
- **Local fast-path & opt-in CPU reflex:** Deterministic local controller for common commands plus optional `Dive-Reflex-0.6B` support (not bundled; install separately to enable).
- **Safety & target verification:** Live re-checks detect stale or morphed targets (`ProtectedField` / `StaleTarget`), risky actions ask for confirmation before running, and password managers are excluded from reads/captures by default.
- **Cross-platform accessibility & visual fallback:** macOS Accessibility / Screen Recording, Windows UI Automation, and Linux AT-SPI with Wayland/X11 helpers and Hyprland shortcuts ([docs/linux.md](docs/linux.md), [docs/hyprland-shortcuts.md](docs/hyprland-shortcuts.md)).
- **Floating Dynamic Notch, themes & custom AI cursors:** Compact/Detailed notch (optional bottom placement), 11 color palettes (default **Azuki · Rose**), and 5 cursor styles (default **Mochi** cat cursor; OS pointer stays untouched), built in Rune with Plus Jakarta Sans.
- **Visual selection & external agent control:** Active lens selection prompts (`lens_flow.rs`) and built-in MCP server (`mochi mcp` + `mochi connect`).
- **Live observability & optional adaptation:** `mochi run --trace-out`, `mochi uia-dump`, `mochi arena`, `mochi test-mic`, `mochi test-stt`, `mochi net-check`, `mochi snap`, and toggleable adaptive response guidance (`Settings → Appearance & controls → Self-improvement`).

---

## Screenshots

| Washi · White | Aizome · Indigo |
| :---: | :---: |
| ![Mochi home screen in Washi · White palette](assets/screenshots/home-white.png) | ![Mochi home screen in Aizome · Indigo palette](assets/screenshots/home-dark.png) |

<p align="center">
  <img src="assets/screenshots/notch.png" width="560" alt="Mochi floating notch in Detailed view (sample preview data)" />
</p>
<p align="center"><sub>Floating notch in Detailed view (sample preview data via <code>mochi snap</code>). Click the notch to toggle Compact / Detailed mode.</sub></p>

<p align="center">
  <img src="assets/screenshots/controls.png" width="760" alt="Appearance & controls settings showing 5 cursor styles and 11 color palettes" />
</p>

<details>
<summary><strong>First-time setup flow (macOS, 4 steps · 3 steps on Windows/Linux)</strong></summary>

| 1 · Meet Mochi | 2 · macOS Permissions |
| :---: | :---: |
| ![Welcome screen](assets/screenshots/setup-1-welcome.png) | ![macOS permissions screen](assets/screenshots/setup-2-permissions.png) |
| **3 · Optional Local Voice Setup** | **4 · Connect AI Account & Finish** |
| ![Voice setup screen](assets/screenshots/setup-3-voice.png) | ![Finish setup screen](assets/screenshots/setup-4-connect.png) |

</details>

<details>
<summary><strong>Brand assets & design reference</strong></summary>

| Rest | Listening | Mark | Mono |
| :---: | :---: | :---: | :---: |
| <img src="assets/brand/mochi-rest.png" width="84" alt="Mochi resting mascot" /> | <img src="assets/brand/mochi-listen.png" width="84" alt="Mochi listening mascot" /> | <img src="assets/brand/mochi-mark.png" width="60" alt="Mochi logo mark" /> | <img src="assets/brand/mochi-mono.png" width="60" alt="Mochi monochrome mark" /> |

Vector SVGs, PNGs, and favicons live in [`assets/brand/`](assets/brand). Export cursor previews across every palette with:

```sh
cargo run --locked -p mochi-cursor --example mochi -- ./samples
```

[`assets/screenshots/showcase.png`](assets/screenshots/showcase.png) is a **development-only visual reference** for the design system (not a live runtime screen).

</details>

---

## Build and Run from Source

### Requirements

- **Rust** pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (`1.99.1`), plus network access on first build (pulls the pinned [Rune](https://github.com/anomalyco/rune) UI framework).
- **AI provider:** A signed-in CLI (`agy`, `codex`, `claude`, `cursor-agent`, `opencode`, `grok`, `kiro-cli`, or `pi`) or an API key (OpenAI, Anthropic, Gemini, or Freebuff / Codebuff SDK).
- **macOS:** Apple Silicon, macOS 14.0+ ([`scripts/Info.plist`](scripts/Info.plist)), Xcode Command Line Tools.
- **Windows:** Rust MSVC toolchain (`scripts/package.ps1` builds `Mochi-Setup.exe` with `+crt-static`).
- **Linux:** GTK 3, AT-SPI 2, ALSA, X11/Wayland packages, and PyGObject — see [docs/linux.md](docs/linux.md) (Hyprland shortcuts: [docs/hyprland-shortcuts.md](docs/hyprland-shortcuts.md)).
- **Voice (optional):** Microphone + downloaded speech pack (Linux downloads target glibc `x86_64` and `aarch64`).

### Run

```sh
cargo build --locked -p mochi-app
target/debug/mochi gui --show-window
```

On Windows, run `target\debug\mochi.exe gui --show-window`. On Linux, install the release binary and desktop entry with `./scripts/install-linux.sh`. Replay onboarding anytime from **Settings → Voice → Review setup**.

### Headless Preview Snapshots

```sh
target/debug/mochi snap --tab home --out home.png
target/debug/mochi snap --tab controls:white --out controls.png
target/debug/mochi snap --tab notch:dark --out notch.png
```

---

## Use It from Other Agents (MCP)

Mochi includes a built-in MCP server (`stdio` by default, or Streamable HTTP bound to loopback with `MOCHI_MCP_TOKEN`):

```sh
mochi mcp                              # stdio
mochi mcp --http 127.0.0.1:8787        # HTTP (requires MOCHI_MCP_TOKEN; non-loopback refused unless MOCHI_MCP_ALLOW_NON_LOOPBACK=1)
mochi connect all --dry-run            # preview config changes for Claude Code, Codex, Antigravity, Cursor, OpenCode
```

Exposed tools: `desktop_observe`, `desktop_act`, `desktop_lens`, `desktop_status`, and `desktop_stop`.

---

## Appearance, Voice and Privacy

Fresh profiles use **Azuki · Rose** and the **Mochi** cursor; existing selections are preserved. Choose palettes and cursor styles in **Settings → Appearance & controls** (called **Controls** on narrow windows). Your system pointer stays unchanged.

- **What stays local:** Local speech transcription runs on-device once a speech pack is downloaded. Local shortcuts do not call a model solely for tone adjustment.
- **What goes to your model:** Model-backed tasks send instructions, accessibility context, and (when needed) screenshots to your chosen provider. Password managers (`1password`, `bitwarden`, `keepass`, `keepassxc`, `lastpass`, `dashlane`, `protonpass`) are excluded from UIA reads and screenshots by default.
- **Adaptive guidance:** Controlled by **Settings → Appearance & controls → Self-improvement → Learn & adapt automatically**. Explicit preferences (e.g., “Always explain in detail”) persist; one-turn wording cues (English, Hindi, Hinglish) store no mood history.
- **API keys & local data:** API keys live in the local per-user config file (not an OS keychain). Keep that file private:

| OS | Settings & API keys | Local data (speech models, updates) |
| --- | --- | --- |
| **macOS** | `~/Library/Application Support/Mochi` (legacy `Opentalk` auto-detected) | `~/Library/Application Support/Mochi` (legacy `Opentalk` auto-detected) |
| **Windows** | `%APPDATA%\Mochi` (legacy `Opentalk` auto-detected) | `%LOCALAPPDATA%\Mochi` (legacy `Opentalk` auto-detected) |
| **Linux** | `$XDG_CONFIG_HOME/Mochi` (`~/.config/Mochi`, legacy `Opentalk` auto-detected) | `$XDG_DATA_HOME/Mochi` (`~/.local/share/Mochi`, legacy `Opentalk` auto-detected) |

---

## Status and Limitations

### Known Limitations and Release Gaps

- **Windows Devanagari font rendering (5.1.2):** Can miss Hindi, Marathi, or Nepali glyphs when no compatible system font is present. `main` bundles [Noto Sans Devanagari 2.007](https://github.com/notofonts/devanagari/releases/tag/NotoSansDevanagari-v2.007) ([OFL](assets/fonts/NotoSansDevanagari-OFL.txt)); the published `v5.1.2` installer predates that fix.
- **Auto-updater signing:** Ed25519 verification is wired in [`crates/mochi-app/src/updates.rs`](crates/mochi-app/src/updates.rs), but `PINNED_RELEASE_PUBKEY_HEX` is currently empty. Until built with `MOCHI_RELEASE_PUBKEY`, updates verify HTTPS, byte size, and GitHub's SHA-256 asset digest only.
- **macOS signing & Gatekeeper:** `scripts/package-mac.sh` requires a Developer ID Application certificate. Ad-hoc local builds can trigger Gatekeeper warnings and one-time permission re-prompts.
- **Plain local config for API keys:** Stored in the per-user config file rather than an OS keychain.
- **Wayland & speech pack limits:** Some Wayland desktops restrict global pointer position, absolute window geometry, and global `Esc` stop ([docs/linux.md](docs/linux.md)). Built-in Linux speech downloads target glibc `x86_64` and `aarch64`.
- **Legacy upgrade compatibility:** Mochi accepts legacy `Opentalk` data dirs, `OPENTALK_*` env vars, `Opentalk.app`/`Opentalk-Setup.exe` updater layouts, and `"Hey Opentalk"`. Moving from `com.opentalk.app` to `com.mochi.app` on macOS requires a one-time permission grant.
- **Historical model benchmarks:** Numbers in [MODELS.md](MODELS.md) were measured on **v3.0.0 / Windows 11** and have not been re-run on `v5.1.x` or macOS/Linux.
- **Sample preview images:** Screenshots in this README come from `mochi snap` sample data; a live recorded demo GIF/video is deferred.

### Planned / Not Yet Shipped

- Signed, notarized macOS release assets and Linux binaries attached directly to GitHub Releases.
- Pinned Ed25519 release signature verification enabled in release CI and optional OS keychain storage for API keys.
- Live demo recording of real end-to-end tasks.
- Drag-and-drop image attachments in the command bar.

---

## Updating an Existing Installation

- **macOS:** Build with `scripts/package-mac.sh` using `SIGN_IDENTITY="Developer ID Application: …"` and `NOTARY_PROFILE`. Keep the same team/bundle identity so macOS preserves permissions across updates.
- **Windows:** Run `Mochi-Setup.exe` to install to `%LOCALAPPDATA%\Programs\Mochi\mochi.exe` and refresh the Start menu shortcut.
- **Linux:** In-place updates apply only to `~/.local/bin/mochi` when maintainers attach the matching binary to a GitHub release.

---

## Architecture

| Crate | Responsibility |
| --- | --- |
| `mochi-app` | Rune GPU-rendered companion app, Dynamic Notch, settings views, `theme.rs`, MCP server |
| `mochi-core` | Core types, shared state, config/privacy exclusions, and `branding.rs` |
| `mochi-uia` | Native UI automation / accessibility tree inspection & lossless DOM deltas |
| `mochi-cursor` | Transparent AI cursor overlay, halo ring, click ripple, and CV watcher |
| `mochi-providers` | AI model provider integrations and live token tracking |
| `mochi-voice` | Real-time voice input, near-field VAD gating, and steering |
| `mochi-agent` | Computer-use agent loop, chat/task routing, and orchestration |

---

## Development

```sh
cargo test --locked --workspace
python3 -B scripts/test_hyprland.py
```

For the isolated Linux GTK/AT-SPI suite, see [docs/linux.md](docs/linux.md#data-and-verification). The [macOS release workflow](.github/workflows/macos-release.yml) requires `MACOS_CERTIFICATE_P12`, `MACOS_CERTIFICATE_PASSWORD`, `MACOS_SIGN_IDENTITY` (and optionally `APPLE_ID`, `APPLE_APP_SPECIFIC_PASSWORD`, `APPLE_TEAM_ID` for notarization).

---

## License

[MIT License](LICENSE) — Copyright (c) 2026 **dev**. UI framework: [Rune](https://github.com/anomalyco/rune) (pinned in [`Cargo.toml`](Cargo.toml)). Typography: Plus Jakarta Sans ([SIL OFL 1.1](assets/fonts/Jakarta-OFL.txt)), Inter ([SIL OFL 1.1](assets/fonts/Inter-LICENSE.txt)), and Noto Sans Devanagari ([SIL OFL 1.1](assets/fonts/NotoSansDevanagari-OFL.txt)). *Formerly Opentalk. Not affiliated with OpenAI.*
