<div align="center">

<img src="assets/brand/opentalk-icon.png" width="104" alt="Opentalk" />

# Opentalk

**An open-source native desktop AI agent for computer use — built in Rust.**

Dark-mode-only native desktop interface inspired by macOS, Linear, and Raycast. *Not affiliated with OpenAI.*

<p>
  <a href="https://github.com/Krinz-hub/Opentalk/releases/tag/v5.0.0">
    <img src="https://img.shields.io/badge/Release-v5.0.0-8B5CF6?style=for-the-badge" alt="Release v5.0.0" />
  </a>
  <img src="https://img.shields.io/badge/Built%20with-Rust-22D3EE?style=for-the-badge&logo=rust&logoColor=white" alt="Built with Rust" />
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows-1C1C26?style=for-the-badge" alt="Platform macOS | Windows" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-22C55E?style=for-the-badge" alt="MIT License" />
  </a>
</p>

[Download](#-download-v500) · [Screenshots](#-screenshots) · [Features](#-key-features) · [Architecture](#-architecture) · [Design Tokens](#-design-tokens) · [Build & Run](#-build-and-run) · [Status](#-implementation-status)

</div>

---

## 📦 Download (v5.0.0)

Grab the latest pre-built binaries from the [Opentalk v5.0.0 release page](https://github.com/Krinz-hub/Opentalk/releases/tag/v5.0.0):

| Platform | Package | Download |
| --- | --- | --- |
| **macOS (Apple Silicon / arm64)** | Disk Image (`.dmg`) | [Opentalk-macOS-arm64.dmg](https://github.com/Krinz-hub/Opentalk/releases/download/v5.0.0/Opentalk-macOS-arm64.dmg) |
| **macOS (Apple Silicon / arm64)** | Zip Archive (`.zip`) | [Opentalk-macOS-arm64.zip](https://github.com/Krinz-hub/Opentalk/releases/download/v5.0.0/Opentalk-macOS-arm64.zip) |
| **Windows** | Installer (`.exe`) | [Opentalk-Setup.exe](https://github.com/Krinz-hub/Opentalk/releases/download/v5.0.0/Opentalk-Setup.exe) |
| **Windows** | SHA-256 Checksums | [SHA256SUMS-Windows.txt](https://github.com/Krinz-hub/Opentalk/releases/download/v5.0.0/SHA256SUMS-Windows.txt) |

> **macOS Gatekeeper notice:** Pre-built releases are currently **ad-hoc signed** (not yet notarized with a paid Apple Developer ID certificate), so macOS may display *"cannot check it for malicious software"* or *"damaged / unverified"* when downloaded from GitHub. Opentalk is open-source (MIT) and you can verify downloads against `SHA256SUMS-macOS.txt`:
> 1. Drag `Opentalk.app` into **Applications**, open it once, then go to **System Settings → Privacy & Security** and click **Open Anyway**.
> 2. Or clear the download quarantine flag in Terminal:
>    ```sh
>    xattr -dr com.apple.quarantine /Applications/Opentalk.app
>    ```
>
> **Maintainers (eliminate the warning for all Mac users):** Add these GitHub Actions secrets so [`macos-release.yml`](.github/workflows/macos-release.yml) automatically Developer ID signs, notarizes, and staples every release `.app` and `.dmg`: `MACOS_CERTIFICATE_P12` (base64 `.p12`), `MACOS_CERTIFICATE_PASSWORD`, `MACOS_SIGN_IDENTITY`, `APPLE_ID`, `APPLE_APP_SPECIFIC_PASSWORD`, and `APPLE_TEAM_ID`.

---

## 📸 Screenshots

### Floating Dynamic Notch

<div align="center">
  <img src="assets/screenshots/notch.png" width="560" alt="Opentalk Floating Dynamic Notch" />
</div>

### First-Time Setup (macOS)

| 1 · Welcome & Setup Showcase | 2 · Quick macOS Permissions |
| :---: | :---: |
| <img src="assets/screenshots/setup-1-welcome.png" width="440" alt="Step 1 — Welcome and Setup Showcase" /> | <img src="assets/screenshots/setup-2-permissions.png" width="440" alt="Step 2 — Quick macOS Permissions" /> |
| **3 · On-Device Voice Setup** | **4 · Connect Provider & Finish** |
| <img src="assets/screenshots/setup-3-voice.png" width="440" alt="Step 3 — On-Device Voice Setup" /> | <img src="assets/screenshots/setup-4-connect.png" width="440" alt="Step 4 — Connect Provider and Finish" /> |

> After setup, Opentalk launches silently to the floating notch with zero desktop window flash. Replay onboarding anytime from **Settings → Voice → Review setup**.

---

## ✨ Overview

Opentalk combines a native Rust computer-use engine with a Rune GPU-rendered companion app, floating **Dynamic Notch** command bar, transparent AI cursor & screen annotation overlays, and real-time voice steering.

Centralized branding lives in [`crates/opentalk-core/src/branding.rs`](crates/opentalk-core/src/branding.rs) and centralized design tokens live in [`crates/opentalk-app/src/theme.rs`](crates/opentalk-app/src/theme.rs).

---

## 🚀 Key Features

- **Dynamic Notch Command Bar** — Floating assistant bar with purple → violet → cyan voice waveforms, live phase indicators (`Idle`, `Listening`, `Thinking`, `Acting`, `Completed`), stop/hide controls, and an expandable reply drawer.
- **AI Cursor Overlay** — Smooth white AI cursor with a permanent purple halo ring and click ripple animation (`crates/opentalk-cursor/src/overlay.rs`).
- **Native Companion App** — Dark-mode workspace featuring a sidebar, recent tasks, active model card, developer footer, confirmation/approval dialogs, system tray / menu bar integration, and guided 4-step macOS onboarding (3 steps on Windows/Linux).
- **Floating Command Bar Home** — Instant `Tell me what to do...` input with live purple waveform feedback and real-state status strip.
- **Task Execution Timeline** — Summary and details views with timestamps, durations, copy actions, and color-coded step cards.
- **Complete Settings Suite** — Dedicated views for **Model**, **Voice**, **Controls**, **Providers**, **Updates**, **Permissions** (macOS), **Shortcuts**, and **About**.
- **Unified Branding & Design System** — Centralized `branding.rs` and `theme.rs` tokens with a full SVG/PNG/ICO brand asset pack.

---

## 🧱 Architecture

| Crate | Responsibility |
| --- | --- |
| `opentalk-app` | Rune GPU-rendered companion app, Dynamic Notch, settings views, and `theme.rs` tokens |
| `opentalk-core` | Core types, shared state, and centralized `branding.rs` |
| `opentalk-uia` | Native UI automation / accessibility tree inspection |
| `opentalk-cursor` | Transparent AI cursor overlay, halo ring, and click ripple rendering |
| `opentalk-providers` | AI model provider integrations |
| `opentalk-voice` | Real-time voice input and steering |
| `opentalk-agent` | Computer-use agent loop and orchestration |

---

## 🎨 Brand Assets

All vector and raster assets live in [`assets/brand/`](assets/brand/):

| Asset | Description |
| --- | --- |
| `opentalk-logo.svg` | Primary purple ring + white cursor vector mark |
| `opentalk-mono.svg` | Monochrome white vector mark |
| `opentalk-animated.svg` | Animated loading/processing ring (`prefers-reduced-motion` aware) |
| `opentalk-logo.png` | Transparent 512×512 PNG |
| `opentalk-icon.png` | 1024×1024 desktop app icon |
| `opentalk-tray.png` / `opentalk-tray-template.png` | System tray & macOS menu bar template icons |
| `favicon.png` / `favicon.ico` | Browser / documentation favicons |

---

## 🎯 Design Tokens

| Token | Value | Token | Value |
| --- | --- | --- | --- |
| **Background** | `#08080D` | **Border** | `#262632` |
| **Primary Surface** | `#0F0F13` | **Primary Text** | `#F5F5F7` |
| **Secondary Surface** | `#16161D` | **Secondary Text** | `#A1A1AA` |
| **Elevated Surface** | `#1C1C26` | **Muted Text** | `#71717A` |
| **Primary Purple** | `#8B5CF6` | **Success** | `#22C55E` |
| **Secondary Purple** | `#A78BFA` | **Warning** | `#F59E0B` |
| **Accent Cyan** | `#22D3EE` | **Error** | `#EF4444` |

Typography uses **Inter** (`32/40` Display · `24/32` Heading · `18/28` Section · `14/22` Body · `13/18` Label · `12/18` Caption · `11/14` Shortcut).

---

## 🛠️ Build and Run

```sh
# Build the desktop app
cargo build --locked -p opentalk-app --bin opentalk

# Run unit tests across app, core, cursor, and UIA
cargo test --locked -p opentalk-app --bin opentalk -- companion::tests notch::
cargo test --locked -p opentalk-core -p opentalk-cursor -p opentalk-uia --lib

# Launch the desktop app
./target/debug/opentalk
```

<details>
<summary><strong>📸 Development Component Showcase (click to expand)</strong></summary>

Render headless PNG previews of every view — including the development-only component library showcase:

```sh
./target/debug/opentalk snap --out showcase.png --tab showcase
./target/debug/opentalk snap --out home.png --tab home
./target/debug/opentalk snap --out listening.png --tab listening
./target/debug/opentalk snap --out timeline.png --tab timeline
./target/debug/opentalk snap --out details.png --tab details
./target/debug/opentalk snap --out models.png --tab models
./target/debug/opentalk snap --out providers.png --tab providers
./target/debug/opentalk snap --out permissions.png --tab permissions
./target/debug/opentalk snap --out shortcuts.png --tab shortcuts
./target/debug/opentalk snap --out about.png --tab about
./target/debug/opentalk snap --out welcome.png --tab welcome
./target/debug/opentalk snap --out permissions-setup.png --tab permissions-setup
./target/debug/opentalk snap --out notch.png --tab notch
```

</details>

---

## 📊 Implementation Status

### ✅ Implemented
- Centralized `branding.rs` and `theme.rs` design tokens matching the exact palette, radii, and Inter typography scale.
- Complete SVG/PNG/ICO brand asset pack (`assets/brand/`).
- Dark-mode companion app with sidebar, recent tasks, active model card, and developer footer.
- Floating command bar home view (`Tell me what to do...`), live purple waveform, and real-state indicator strip.
- Dynamic Notch floating assistant bar with purple→violet→cyan voice waveforms, phase indicators, stop/hide controls, and expandable reply drawer.
- White AI cursor overlay with permanent purple halo ring and click ripple animation.
- Task execution timeline (summary & details views with timestamps, durations, copy actions, and color-coded step cards).
- Settings pages: **Model**, **Voice**, **Controls**, **Providers**, **Updates**, **Permissions** (macOS), **Shortcuts**, and **About**.
- Confirmation/approval dialog, system tray / menu bar integration, and guided 4-step macOS onboarding (3 steps on Windows/Linux) with live permission auto-polling and zero-flash windowless startup.
- Development-only component showcase (`--tab showcase`).

### 🚧 Platform-dependent / not yet built
- **Image attachment & OS keychain storage:** API keys remain stored in the local per-user config file; drag-and-drop image attachments in the command bar are not wired yet.
- **Standalone Electron/React shell:** Kept on the existing native pure-Rust + Rune stack to preserve all working desktop automation, UIA, voice, and overlay engines without rewriting working backends.
- **Windows/Linux runtime verification:** Built and unit-tested on macOS arm64; Windows/Linux native tray and window hooks compile conditionally and should be verified on target OSes.
- **Automated release signing/notarization:** Ad-hoc local signing only unless `SIGN_IDENTITY` / `NOTARY_PROFILE` are configured.

---

## 📄 License

MIT License — Copyright (c) 2026 **dev**. See [LICENSE](LICENSE).
