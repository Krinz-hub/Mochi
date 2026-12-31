//! Centralized brand configuration for the desktop assistant.
//!
//! Update these constants to rebrand the application across windows, tray menus,
//! overlays, CLI help text, onboarding, and About screens from a single place.

/// Human-facing application name displayed across all windows and overlays.
pub const APP_NAME: &str = "Mochi";

/// Short tagline used on the welcome hero and About screen.
pub const APP_TAGLINE: &str = "Talk or type to get things done on your computer.";

/// Maintainer / developer credit.
pub const DEVELOPER: &str = "dev";

/// Reverse-DNS bundle identifier (macOS TCC / Info.plist).
pub const BUNDLE_ID: &str = "com.mochi.app";

/// Legacy bundle identifier kept for upgrade continuity checks.
pub const LEGACY_BUNDLE_ID: &str = "com.opentalk.app";

/// Spoken wake phrase (optional standby mode).
pub const WAKE_PHRASE: &str = "Hey Mochi";

/// Per-user config and data folder name.
pub const DATA_DIR_NAME: &str = "Mochi";

/// Legacy per-user config and data folder name (auto-fallback when `Mochi` does not yet exist).
pub const LEGACY_DATA_DIR_NAME: &str = "Opentalk";

/// License label displayed in About and documentation.
pub const LICENSE_NAME: &str = "MIT License";

/// Source repository label (not affiliated with OpenAI).
pub const REPO_URL: &str = "https://github.com/Krinz-hub/Mochi";
