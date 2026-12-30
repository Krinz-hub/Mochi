//! Centralized brand configuration for the desktop assistant.
//!
//! Update these constants to rebrand the application across windows, tray menus,
//! overlays, CLI help text, onboarding, and About screens from a single place.

/// Human-facing application name displayed across all windows and overlays.
pub const APP_NAME: &str = "Opentalk";

/// Short tagline used on the welcome hero and About screen.
pub const APP_TAGLINE: &str = "An open-source desktop AI agent for computer use.";

/// Maintainer / developer credit.
pub const DEVELOPER: &str = "dev";

/// Reverse-DNS bundle identifier (macOS TCC / Info.plist).
pub const BUNDLE_ID: &str = "com.opentalk.app";

/// Spoken wake phrase (optional standby mode).
pub const WAKE_PHRASE: &str = "Hey Opentalk";

/// Per-user config and data folder name.
pub const DATA_DIR_NAME: &str = "Opentalk";

/// License label displayed in About and documentation.
pub const LICENSE_NAME: &str = "MIT License";

/// Source repository label (not affiliated with OpenAI).
pub const REPO_URL: &str = "https://github.com/Krinz-hub/open-agent";
