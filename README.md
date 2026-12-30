<div align="center">

<img src="assets/brand/open-agent-icon.png" width="96" alt="Open Agent">

# Open Agent

**An open-source desktop AI agent for computer use — built in Rust.**

Dark-mode-only native desktop interface inspired by macOS, Linear, and Raycast. Not affiliated with OpenAI.

[Design Tokens](#design-tokens) · [Brand Assets](#brand-assets) · [Build & Run](#build-and-run) · [Component Showcase](#development-component-showcase) · [Status](#implementation-status)

</div>

## Overview

Open Agent combines a native Rust computer-use engine (`openagent-core`, `openagent-uia`, `openagent-cursor`, `openagent-providers`, `openagent-voice`, `openagent-agent`) with a Rune GPU-rendered companion app, floating Dynamic Notch command bar, transparent AI cursor & screen annotation overlays, and real-time voice steering.

Centralized branding lives in [`crates/openagent-core/src/branding.rs`](crates/openagent-core/src/branding.rs) and centralized design tokens live in [`crates/openagent-app/src/theme.rs`](crates/openagent-app/src/theme.rs).

## Brand Assets

All vector and raster assets live in [`assets/brand/`](assets/brand/):

- `open-agent-logo.svg` — Primary purple ring + white cursor vector mark
- `open-agent-mono.svg` — Monochrome white vector mark
- `open-agent-animated.svg` — Animated loading/processing ring (`prefers-reduced-motion` aware)
- `open-agent-logo.png` — Transparent 512×512 PNG
- `open-agent-icon.png` — 1024×1024 desktop app icon
- `open-agent-tray.png` / `open-agent-tray-template.png` — System tray & macOS menu bar template icons
- `favicon.png` / `favicon.ico` — Browser/documentation favicons

## Design Tokens

| Token | Value |
| --- | --- |
| Background | `#08080D` |
| Primary Surface | `#0F0F13` |
| Secondary Surface | `#16161D` |
| Elevated Surface | `#1C1C26` |
| Primary Purple | `#8B5CF6` |
| Secondary Purple | `#A78BFA` |
| Accent Cyan | `#22D3EE` |
| Border | `#262632` |
| Primary Text | `#F5F5F7` |
| Secondary Text | `#A1A1AA` |
| Muted Text | `#71717A` |
| Success / Warning / Error | `#22C55E` / `#F59E0B` / `#EF4444` |

Typography uses **Inter** (`32/40` Display, `24/32` Heading, `18/28` Section, `14/22` Body, `13/18` Label, `12/18` Caption, `11/14` Shortcut).

## Build and Run

```sh
# Build the desktop app
cargo build --locked -p openagent-app --bin openagent

# Run unit tests across core, cursor, UIA, and app
cargo test --locked -p openagent-app --bin openagent -- companion::tests notch::
cargo test --locked -p openagent-core -p openagent-cursor -p openagent-uia --lib

# Launch the desktop app
./target/debug/openagent
```

## Development Component Showcase

Render headless PNG previews of every view — including the development-only component library showcase:

```sh
./target/debug/openagent snap --out showcase.png --tab showcase
./target/debug/openagent snap --out home.png --tab home
./target/debug/openagent snap --out listening.png --tab listening
./target/debug/openagent snap --out timeline.png --tab timeline
./target/debug/openagent snap --out details.png --tab details
./target/debug/openagent snap --out models.png --tab models
./target/debug/openagent snap --out providers.png --tab providers
./target/debug/openagent snap --out permissions.png --tab permissions
./target/debug/openagent snap --out shortcuts.png --tab shortcuts
./target/debug/openagent snap --out about.png --tab about
./target/debug/openagent snap --out welcome.png --tab welcome
```

## Implementation Status

### Implemented
- Centralized `branding.rs` and `theme.rs` design tokens matching the exact palette, radii, and Inter typography scale.
- Complete SVG/PNG/ICO brand asset pack (`assets/brand/`).
- Dark-mode companion app with sidebar, recent tasks, active model card, and developer footer.
- Floating command bar home view (`Tell me what to do...`), live purple waveform, and real-state indicator strip (`Idle`, `Listening`, `Thinking`, `Acting`, `Completed`).
- Dynamic Notch floating assistant bar with purple→violet→cyan voice waveforms, phase indicators, stop/hide controls, and expandable reply drawer.
- White AI cursor overlay with permanent purple halo ring and click ripple animation (`crates/openagent-cursor/src/overlay.rs`).
- Task execution timeline (summary & details views with timestamps, durations, copy actions, and color-coded step cards).
- Settings pages: **Model**, **Voice**, **Controls**, **Providers**, **Updates**, **Permissions** (macOS), **Shortcuts**, and **About**.
- Confirmation/approval dialog, system tray/menu bar integration, and 3-step onboarding.
- Development-only component showcase (`--tab showcase`).

### Platform-dependent / not yet built
- **Image attachment & OS keychain storage**: API keys remain stored in the local per-user config file; drag-and-drop image attachments in the command bar are not wired yet.
- **Standalone Electron/React shell**: Kept on the existing native pure-Rust + Rune stack to preserve all working desktop automation, UIA, voice, and overlay engines without rewriting working backends.
- **Windows/Linux runtime verification**: Built and unit-tested on macOS arm64; Windows/Linux native tray and window hooks compile conditionally and should be verified on target OSes.
- **Automated release signing/notarization**: Ad-hoc local signing only unless `SIGN_IDENTITY` / `NOTARY_PROFILE` are configured.

## License

MIT License — Copyright (c) 2026 **dev**. See [LICENSE](LICENSE).
