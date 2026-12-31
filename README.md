<div align="center">

<img src="assets/brand/mochi-app.png" width="88" alt="Mochi app icon" />

# Mochi

**Talk or type to get things done on your computer.**

An open-source native desktop assistant built in Rust — combining a floating command bar and notch, accessibility inspection, screen context, optional local voice transcription, and your existing AI subscriptions or API keys.

*Formerly Opentalk · MIT License · Not affiliated with OpenAI*

[Downloads](#downloads) · [Screenshots](#screenshots) · [First Run](#first-run) · [Privacy](#appearance-voice-and-privacy) · [Status & Limits](#status-and-limitations) · [Architecture](#architecture) · [Release Notes](CHANGELOG.md) · [Model Guide](MODELS.md) · [Linux Setup](docs/linux.md)

</div>

<p align="center">
  <img src="assets/screenshots/home.png" width="760" alt="Mochi home screen in the Azuki · Rose palette (sample preview data)" />
</p>
<p align="center"><sub>Mochi home screen in the default <strong>Azuki · Rose</strong> palette (rendered from sample preview data via <code>mochi snap</code>).</sub></p>

| Washi · White | Aizome · Indigo |
| :---: | :---: |
| ![Mochi home screen in Washi · White palette](assets/screenshots/home-white.png) | ![Mochi home screen in Aizome · Indigo palette](assets/screenshots/home-dark.png) |

---

## Downloads

The repository is now **[`Krinz-hub/Mochi`](https://github.com/Krinz-hub/Mochi)** (formerly `Krinz-hub/Opentalk`, which redirects here). See [CHANGELOG.md](CHANGELOG.md) for what changed in **5.1.0**.

| Platform | Available on `v5.1.0` | Notes |
| --- | --- | --- |
| **Windows** | [Opentalk-Setup.exe](https://github.com/Krinz-hub/Mochi/releases/download/v5.1.0/Opentalk-Setup.exe) · [SHA256SUMS-Windows.txt](https://github.com/Krinz-hub/Mochi/releases/download/v5.1.0/SHA256SUMS-Windows.txt) | Published on [`v5.1.0`](https://github.com/Krinz-hub/Mochi/releases/tag/v5.1.0). Installs per-user to `%LOCALAPPDATA%\Programs\Opentalk\opentalk.exe` with a `Mochi` Start menu shortcut. |
| **macOS (Apple Silicon, macOS 14+)** | Not published yet — [build from source](#build-and-run-from-source) | The `v5.1.0` macOS workflow failed at Developer ID certificate import. The previous [`v5.0.0`](https://github.com/Krinz-hub/Mochi/releases/tag/v5.0.0) release still carries legacy Opentalk binaries (`Opentalk-macOS-arm64.dmg` · `SHA256SUMS-macOS.txt`). |
| **Linux (`x86_64` / `aarch64`)** | Not attached to Releases — [build from source](#build-and-run-from-source) | [`linux-release.yml`](.github/workflows/linux-release.yml) builds artifacts on `v*` tags but does not upload them to GitHub Releases. Follow [docs/linux.md](docs/linux.md) and install with `./scripts/install-linux.sh`. |

---

## What Mochi Includes

- **Voice or keyboard control** — A floating command bar, compact task timeline, and floating Dynamic Notch (Compact or Detailed view, optional bottom placement) built with the Rune GPU UI framework and Plus Jakarta Sans.
- **Bring your own AI account or key** — Supports CLI subscriptions (**OpenCode**, **ChatGPT / Codex**, **Antigravity**, **Claude Code**, **Cursor**, **Grok**, **Kiro**, **Pi**) and direct API keys (**OpenAI**, **Anthropic**, **Gemini**, and **Freebuff / Codebuff SDK**). See [MODELS.md](MODELS.md) for historical latency notes.
- **Optional local speech recognition** — Transcribe commands on-device after downloading a speech pack (`Cohere Transcribe 2 Nano` recommended, plus `GigaAM v4`, `Qwen3-ASR`, `Whisper Small (Urdu)`, `Parakeet Ultra`, and retired legacy `Moonshine Medium`). Enable wake mode for **“Hey Mochi”** (legacy **“Hey Opentalk”** also works).
- **11 palettes & 5 AI cursor styles** — Fresh profiles default to **Azuki · Rose** and the **Mochi** cat cursor (its left ear marks the click point and its eyes blink on press) without modifying your OS system pointer.
- **Native UI inspection with visual fallback** — Uses macOS Accessibility / Screen Recording, Windows UI Automation, and Linux AT-SPI alongside Wayland/X11 integrations ([docs/linux.md](docs/linux.md)).
- **Optional adaptive response guidance** — Controlled under **Settings → Appearance & controls → Self-improvement → Learn & adapt automatically** (see [Privacy](#appearance-voice-and-privacy)).

---

## Screenshots

### Floating Notch & Appearance Controls

<p align="center">
  <img src="assets/screenshots/notch.png" width="560" alt="Mochi floating notch in Detailed view (sample preview data)" />
</p>
<p align="center"><sub>Floating notch in Detailed view (sample preview data via <code>mochi snap</code>). Click the notch to switch between Compact and Detailed modes.</sub></p>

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
<summary><strong>Brand assets & development design reference</strong></summary>

| Rest | Listening | Mark | Mono |
| :---: | :---: | :---: | :---: |
| <img src="assets/brand/mochi-rest.png" width="84" alt="Mochi resting mascot" /> | <img src="assets/brand/mochi-listen.png" width="84" alt="Mochi listening mascot" /> | <img src="assets/brand/mochi-mark.png" width="60" alt="Mochi logo mark" /> | <img src="assets/brand/mochi-mono.png" width="60" alt="Mochi monochrome mark" /> |

Vector SVGs, PNGs, and favicons live in [`assets/brand/`](assets/brand). Export Mochi cursor previews across every palette (including the pressed/blinking state) with:

```sh
cargo run --locked -p mochi-cursor --example mochi -- ./samples
```

[`assets/screenshots/showcase.png`](assets/screenshots/showcase.png) is a **development-only visual reference** for the design system and components (not a live runtime screen).

</details>

---

## First Run

### Requirements

- **Rust toolchain** pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (`1.99.1`), plus network access on the first Cargo build to download crates (including the pinned [Rune](https://github.com/anomalyco/rune) UI framework).
- **An AI provider** — either a signed-in CLI (`agy`, `codex`, `claude`, `cursor-agent`, `opencode`, `grok`, `kiro-cli`, or `pi`) or an API key for OpenAI, Anthropic, Gemini, or Freebuff / Codebuff SDK.
- **OS prerequisites:**
  - **macOS:** Apple Silicon / macOS 14.0+ (`LSMinimumSystemVersion` in [`scripts/Info.plist`](scripts/Info.plist)) and Xcode Command Line Tools.
  - **Windows:** Rust MSVC toolchain (`scripts/package.ps1` builds `Mochi-Setup.exe` with `+crt-static`).
  - **Linux:** GTK 3, AT-SPI 2, ALSA, X11/Wayland packages, and system PyGObject modules — see [docs/linux.md](docs/linux.md) for Debian/Ubuntu, Fedora, and Arch commands.
- **Voice input (optional):** A microphone and a downloaded local speech pack. Built-in Linux speech downloads target glibc `x86_64` and `aarch64`.

### Build and Run from Source

```sh
cargo build --locked -p mochi-app
target/debug/mochi gui --show-window
```

On Windows, run `target\debug\mochi.exe gui --show-window`. On Linux, install the release binary and desktop entry with `./scripts/install-linux.sh` (details in [docs/linux.md](docs/linux.md); Hyprland Lua shortcut setup in [docs/hyprland-shortcuts.md](docs/hyprland-shortcuts.md)).

**Onboarding flow:**

1. **Permissions (macOS):** Grant **Screen Recording** and **Accessibility** (required to see and control apps), plus **Microphone** if you plan to use voice. Restart Mochi once after enabling Screen Recording.
2. **Voice (optional):** Download a local speech model, or choose **Continue with text**.
3. **AI account:** Connect a detected CLI subscription or enter an API key in Settings.
4. **Controls & stop:** The hotkey shown on Home toggles the microphone (default preview: `Alt + Shift + Space`). Use **Stop** on the notch or companion to end a task. After setup, launching without `--show-window` opens directly to the floating notch / tray; on Wayland, bind a global stop shortcut via `mochi control stop` before running tasks.

Replay onboarding anytime from **Settings → Voice → Review setup**.

### Headless Preview Snapshots

Render screenshots with sample data without starting the live assistant, microphone, or menu bar:

```sh
target/debug/mochi snap --tab home --out home.png
target/debug/mochi snap --tab controls:white --out controls.png
target/debug/mochi snap --tab notch:dark --out notch.png
```

---

## Appearance, Voice and Privacy

Fresh profiles use **Azuki · Rose** and the **Mochi** agent cursor. Existing selections retain their saved values. Open **Settings → Appearance & controls** to choose **Azuki · Rose**, **Washi · White**, **Aizome · Indigo**, or any other palette. Narrow windows call this page **Controls**. The palette applies to the notch and to the agent pointer. The left ear marks the click point, and the cursor changes expression when pressed. The Mac system pointer stays unchanged.

Enable wake mode under **Voice** to use **“Hey Mochi”** (**“Hey Opentalk”** also works for existing users). The hotkey shown on Home toggles the microphone. Local transcription needs an installed speech pack and runs on-device. Model-backed tasks can send instructions and screen context to the selected provider.

**Settings → Appearance & controls → Self-improvement → Learn & adapt automatically** controls the existing profile and new guidance. With learning enabled, explicit permanent requests such as “Always explain in detail” set a preference. “Keep it short” alone applies to that turn. A repeated request in the same session prompts an explanation of progress. Short English, Hindi and Hinglish phrases suggesting frustration, confusion, urgency or appreciation can adjust the wording of model-generated responses. The cue matcher creates no stored mood history. Existing conversation logs and profile storage still apply. Provider-backed tasks send the model guidance. Local shortcuts do not call a model solely for tone adjustment.

API keys are stored in the local per-user configuration file (not an OS keychain). Keep that file private:

| OS | Settings & API keys | Local data (speech models, updates) |
| --- | --- | --- |
| **macOS** | `~/Library/Application Support/Mochi` (legacy `Opentalk` auto-detected if present) | `~/Library/Application Support/Mochi` (legacy `Opentalk` auto-detected if present) |
| **Windows** | `%APPDATA%\Mochi` (legacy `Opentalk` auto-detected) | `%LOCALAPPDATA%\Mochi` (legacy `Opentalk` auto-detected) |
| **Linux** | `$XDG_CONFIG_HOME/Mochi` (default `~/.config/Mochi`, legacy `Opentalk` auto-detected) | `$XDG_DATA_HOME/Mochi` (default `~/.local/share/Mochi`, legacy `Opentalk` auto-detected) |

---

## Status and Limitations

### Implemented (CI status at commit `6d72162`)

- **CI on `main` (`6d72162`):** `Test macOS (Apple Silicon)` and `Test Linux (X11 and AT-SPI)` passed; **`Test Windows` failed** at `Test workspace`.
- Redesigned companion UI, Dynamic Notch (Compact/Detailed + optional bottom placement), 11 color palettes, 5 AI cursor styles, and 4-step macOS / 3-step Windows & Linux onboarding.
- Multi-provider discovery and adapters (8 subscription CLIs + 4 BYOK/SDK providers), local speech model selector, `"Hey Mochi"` / `"Hey Opentalk"` wake mode, and adaptive response guidance.
- Linux X11/AT-SPI and Wayland compositor helpers, pointer-independent mode, and Hyprland shortcut helper ([docs/linux.md](docs/linux.md), [docs/hyprland-shortcuts.md](docs/hyprland-shortcuts.md)).
- Headless snapshot renderer (`mochi snap`) and palette cursor exporter (`mochi-cursor --example mochi`).

### Known Limitations and Release Gaps

- **Incomplete `v5.1.0` binaries:** Only Windows (`Opentalk-Setup.exe`, legacy filename) is published on `v5.1.0`. The macOS release workflow failed at `Import Apple Developer ID certificate`, and the Linux workflow builds artifacts without publishing them to Releases.
- **Windows CI failure on `main`:** `Test workspace` failed on commit `6d72162` (even though `Publish Mochi for Windows` succeeded for `v5.1.0`).
- **Auto-updater signing:** Detached Ed25519 signature verification is wired in [`crates/mochi-app/src/updates.rs`](crates/mochi-app/src/updates.rs), but `PINNED_RELEASE_PUBKEY_HEX` is currently empty. Until built with `MOCHI_RELEASE_PUBKEY` (or legacy `OPENTALK_RELEASE_PUBKEY`), updates verify HTTPS, byte size, and GitHub's SHA-256 asset digest only.
- **macOS signing & Gatekeeper:** `scripts/package-mac.sh` requires a Developer ID Application certificate. Ad-hoc local builds can trigger Gatekeeper warnings and one-time permission re-prompts.
- **Plain local config for API keys:** Credentials are stored in the local per-user config file rather than an OS keychain.
- **Wayland & speech pack limits:** Some Wayland desktops restrict global pointer position, absolute window geometry, and global `Esc` stop (see [docs/linux.md](docs/linux.md)). Built-in Linux speech downloads target glibc `x86_64` and `aarch64`.
- **Legacy upgrade compatibility:** Mochi now uses `mochi-*` crates, `mochi` binary, `com.mochi.app`, `Mochi` data/install folders, `MOCHI_*` env vars, `Mochi-*` release assets, and `Krinz-hub/Mochi`. Existing `Opentalk` data dirs, `OPENTALK_*` env vars, legacy `Opentalk.app`/`Opentalk-Setup.exe` updater layouts, and `"Hey Opentalk"` wake phrase are still accepted as fallbacks. Moving from an existing `com.opentalk.app` macOS install to `com.mochi.app` requires a one-time permission grant.
- **Historical model benchmarks:** Latency numbers in [MODELS.md](MODELS.md) were measured on **v3.0.0 / Windows 11** and have not been re-run on `v5.1.0` or macOS/Linux.
- **No live demo recording yet:** Screenshots in this README come from `mochi snap` sample data; a live recorded demo GIF/video is deferred.

### Planned / Not Yet Shipped

- Signed, notarized macOS `v5.1.0+` release assets, Linux binaries attached directly to GitHub Releases, and green Windows CI.
- Pinned Ed25519 release signature verification enabled in release CI and optional OS keychain storage for API keys.
- Live demo recording of real end-to-end tasks.
- Aligning internal repository URL constants and GitHub repository metadata with the Mochi brand.
- Drag-and-drop image attachments in the command bar.

---

## Updating an Existing Installation

All identifiers, crates (`mochi-*`), executable (`mochi`), bundle ID (`com.mochi.app`), data folders (`Mochi`), and release assets (`Mochi-*`) use **Mochi**. Existing `Opentalk` data folders, `OPENTALK_*` env vars, and `"Hey Opentalk"` wake phrase remain supported as automatic fallbacks.

- **macOS:** Build the distribution on Apple Silicon with `scripts/package-mac.sh`. Set `SIGN_IDENTITY` to the full `Developer ID Application: …` certificate name and `NOTARY_PROFILE` to your `notarytool` profile. The updater checks both old and new signing requirements before replacing the existing bundle. Keep the same team and app identity. Moving from an ad-hoc build to a signed one may cause macOS to request permissions once, and a terminal debug build has its own permission context. To verify permission continuity, install one signed version, grant access, update in place to a second signed version, and re-test Screen Recording, Accessibility, and Microphone input.
- **Windows:** Running `Mochi-Setup.exe` installs to `%LOCALAPPDATA%\Programs\Mochi\mochi.exe` and refreshes the `Mochi` Start menu shortcut.
- **Linux:** Only the binary installed at `~/.local/bin/mochi` participates in in-place updates, and maintainers must attach the matching binary (and any required signature) to a GitHub release.

---

## Architecture

| Crate | Responsibility |
| --- | --- |
| `mochi-app` | Rune GPU-rendered companion app, Dynamic Notch, settings views, and `theme.rs` tokens |
| `mochi-core` | Core types, shared state, and centralized `branding.rs` |
| `mochi-uia` | Native UI automation / accessibility tree inspection |
| `mochi-cursor` | Transparent AI cursor overlay, halo ring, and click ripple rendering |
| `mochi-providers` | AI model provider integrations |
| `mochi-voice` | Real-time voice input and steering |
| `mochi-agent` | Computer-use agent loop and orchestration |

---

## Development

Run the workspace tests (network fixtures need local loopback sockets) and Hyprland shortcut tests:

```sh
cargo test --locked --workspace
python3 -B scripts/test_hyprland.py
```

For the isolated Linux GTK/AT-SPI suite, see [docs/linux.md](docs/linux.md#data-and-verification).

The [macOS release workflow](.github/workflows/macos-release.yml) requires `MACOS_CERTIFICATE_P12`, `MACOS_CERTIFICATE_PASSWORD`, and `MACOS_SIGN_IDENTITY` in repository secrets. Provide `APPLE_ID`, `APPLE_APP_SPECIFIC_PASSWORD`, and `APPLE_TEAM_ID` for notarization.

---

## Credits and License

- **License:** [MIT License](LICENSE) — Copyright (c) 2026 **dev**.
- **UI Framework:** [Rune](https://github.com/anomalyco/rune) (pinned revision in [`Cargo.toml`](Cargo.toml)).
- **Typography:** Plus Jakarta Sans ([SIL OFL 1.1](assets/fonts/Jakarta-OFL.txt)) and Inter ([SIL OFL 1.1](assets/fonts/Inter-LICENSE.txt)).
- **Brand:** Mascot and icon assets in [`assets/brand/`](assets/brand). *Formerly Opentalk. Not affiliated with OpenAI.*
