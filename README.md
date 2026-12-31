<img src="assets/brand/mochi-app.png" width="84" alt="Mochi app icon">

# Mochi

[Download the latest release](https://github.com/Krinz-hub/Opentalk/releases/latest) · [Release notes](CHANGELOG.md) · [Model guide](MODELS.md) · [Linux setup](docs/linux.md) · [License](LICENSE)

Mochi is a desktop assistant for tasks you describe by voice or keyboard. The interface uses Plus Jakarta Sans, a cat mascot and 11 palettes. It includes a floating command bar, a task timeline, a compact layout and settings for models, accounts, voice, appearance and permissions.

![Mochi home screen](assets/screenshots/home.png)

| Washi White | Aizome Indigo |
| --- | --- |
| ![White workspace](assets/screenshots/home-white.png) | ![Indigo workspace](assets/screenshots/home-dark.png) |

<details>
<summary>Floating notch, setup and appearance</summary>

![Floating notch](assets/screenshots/notch.png)

| Meet Mochi | macOS permissions |
| --- | --- |
| ![Welcome](assets/screenshots/setup-1-welcome.png) | ![Access](assets/screenshots/setup-2-permissions.png) |
| ![Voice setup](assets/screenshots/setup-3-voice.png) | ![Finish setup](assets/screenshots/setup-4-connect.png) |

![Appearance controls](assets/screenshots/controls.png)

</details>

## Run from source

Use Rust with the toolchain in rust-toolchain.toml. Cargo needs network access for the first dependency download, including the pinned Rune UI framework. On macOS, install Xcode Command Line Tools first.

```sh
cargo build --locked -p opentalk-app
target/debug/opentalk gui --show-window
```

Use the following command for a screenshot with sample data. It runs without starting the live assistant, microphone or menu bar.

```sh
target/debug/opentalk snap --tab home --out home.png
target/debug/opentalk snap --tab controls:white --out controls.png
target/debug/opentalk snap --tab notch:dark --out notch.png
```

## Appearance and speech

Fresh profiles use Azuki and the Mochi agent cursor. Existing selections retain their saved values. Open Settings → Appearance & controls to choose Azuki · Rose, Washi · White, Aizome · Indigo or any other palette. Narrow windows call this page Controls. The palette applies to the notch and to the agent pointer. The left ear marks the click point. The cursor changes expression when pressed. The Mac system pointer stays unchanged.

Enable wake mode under Voice to use “Hey Mochi”. “Hey Opentalk” also works for existing users. The hotkey shown on Home toggles the microphone. Local transcription needs an installed speech pack. Model-backed tasks can send instructions and screen context to the selected provider.

Settings → Appearance & controls → Self-improvement → Learn & adapt automatically controls the existing profile and new guidance. With learning enabled, explicit permanent requests such as “Always explain in detail” set a preference. “Keep it short” alone applies to that turn. A repeated request in the same session prompts an explanation of progress. Short English, Hindi and Hinglish phrases suggesting frustration, confusion, urgency or appreciation can adjust the wording of model-generated responses. The cue matcher creates no stored mood history. Existing conversation logs and profile storage still apply. Provider-backed tasks send the model guidance. Local shortcuts do not call a model solely for tone adjustment.

API keys are stored in the local user configuration. Keep that file private. You can review setup from Settings → Voice.

## Updating an existing installation

The product name, app icon and macOS disk image use Mochi. The executable, Cargo package identifiers, repository, data directories, bundle ID com.opentalk.app and updater archive names retain their earlier identifiers for compatibility. The updater ZIP uses Opentalk.app internally so an older updater can extract it. The disk image contains Mochi.app.

Build the distribution on Apple Silicon with scripts/package-mac.sh. Set SIGN_IDENTITY to the full Developer ID Application certificate name and NOTARY_PROFILE to your notarytool profile. The update code checks the old and new signing requirements before replacing the existing bundle. Keep the same team and app identity. Moving from an ad hoc build to a signed one may cause macOS to request permissions once. A terminal debug build has its own permission context.

To verify permission continuity, install one signed version, grant the required access and update in place to a second signed version. Test screen access, Accessibility and microphone input.

## Architecture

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

## Development

Run the workspace tests with `cargo test --locked --workspace`. The network fixtures need local loopback sockets. Run the Hyprland shortcut tests with `python3 -B scripts/test_hyprland.py`.

The [design system](assets/screenshots/showcase.png) uses [Plus Jakarta Sans](assets/fonts/Jakarta-OFL.txt). Find the mascot and app icons in [assets/brand](assets/brand). Run `cargo run --locked -p opentalk-cursor --example mochi -- ./samples` to export cursor images for each palette.

The [macOS release workflow](.github/workflows/macos-release.yml) requires MACOS_CERTIFICATE_P12, MACOS_CERTIFICATE_PASSWORD and MACOS_SIGN_IDENTITY in repository secrets. Provide APPLE_ID, APPLE_APP_SPECIFIC_PASSWORD and APPLE_TEAM_ID for notarization.
