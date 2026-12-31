//! Per-user folders. Windows uses its environment variables, macOS uses `~/Library`.
use std::ffi::OsStr;
use std::path::PathBuf;

/// Explicit opt-in override for Mochi's own config, logs, memory, profiles, and data folder.
/// Leaves `HOME` untouched so external CLI providers resolve normally without copying credentials.
pub const DATA_DIR_ENV: &str = "MOCHI_DATA_DIR";

/// Legacy alias for `MOCHI_DATA_DIR`, honored when `MOCHI_DATA_DIR` is unset.
pub const LEGACY_DATA_DIR_ENV: &str = "OPENTALK_DATA_DIR";

/// Reads `primary` env var first, falling back to `legacy` if `primary` is unset or empty.
pub fn env_var_with_legacy(primary: &str, legacy: &str) -> Option<String> {
    std::env::var(primary)
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var(legacy).ok().filter(|v| !v.is_empty()))
}

/// Reads `primary` OS env var first, falling back to `legacy` if `primary` is unset or empty.
pub fn env_var_os_with_legacy(primary: &str, legacy: &str) -> Option<std::ffi::OsString> {
    std::env::var_os(primary)
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os(legacy).filter(|v| !v.is_empty()))
}

/// Named in the instructions sent to models.
pub const OS: &str = if cfg!(windows) {
    "Windows"
} else if cfg!(target_os = "linux") {
    "Linux"
} else {
    "macOS"
};
pub const TRANSCRIBE_LIB: &str = if cfg!(windows) {
    "transcribe.dll"
} else if cfg!(target_os = "linux") {
    "libtranscribe.so"
} else {
    "libtranscribe.dylib"
};
pub const ONNX_LIB: &str = if cfg!(windows) {
    "onnxruntime.dll"
} else if cfg!(target_os = "linux") {
    "libonnxruntime.so"
} else {
    "libonnxruntime.dylib"
};

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

#[cfg(target_os = "macos")]
fn app_support() -> Option<PathBuf> {
    home_dir().map(|h| h.join("Library").join("Application Support"))
}

#[cfg(target_os = "linux")]
fn xdg(var: &str, fallback: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home_dir().map(|p| p.join(fallback)))
}

/// Parent of the settings folder. Settings can hold API keys, so temp is only a last resort.
pub fn config_root() -> PathBuf {
    #[cfg(windows)]
    let root = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let root = app_support();
    #[cfg(target_os = "linux")]
    let root = xdg("XDG_CONFIG_HOME", ".config");
    root.unwrap_or_else(std::env::temp_dir)
}

/// Parent of large local files such as speech models.
pub fn local_data_root() -> Option<PathBuf> {
    #[cfg(windows)]
    return std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    return app_support();
    #[cfg(target_os = "linux")]
    return xdg("XDG_DATA_HOME", ".local/share");
}

fn parse_data_dir_override(name: &str, val: Option<&OsStr>) -> Result<Option<PathBuf>, String> {
    let Some(raw) = val else {
        return Ok(None);
    };
    if raw.is_empty() || raw.to_string_lossy().trim().is_empty() {
        return Err(format!(
            "{name} is set but empty; pass an absolute path or unset it."
        ));
    }
    let path = PathBuf::from(raw);
    if !path.is_absolute() {
        return Err(format!(
            "{name} must be an absolute path (got '{}').",
            path.display()
        ));
    }
    Ok(Some(path))
}

fn active_data_dir_override_raw() -> (&'static str, Option<std::ffi::OsString>) {
    if let Some(val) = std::env::var_os(DATA_DIR_ENV) {
        (DATA_DIR_ENV, Some(val))
    } else if let Some(val) = std::env::var_os(LEGACY_DATA_DIR_ENV) {
        (LEGACY_DATA_DIR_ENV, Some(val))
    } else {
        (DATA_DIR_ENV, None)
    }
}

/// Validates `MOCHI_DATA_DIR` (or legacy `OPENTALK_DATA_DIR`) so misconfigured empty or relative
/// values fail closed instead of silently falling back to the user's real Mochi/Opentalk data directory.
pub fn validate_data_dir_override() -> Result<Option<PathBuf>, String> {
    let (name, val) = active_data_dir_override_raw();
    parse_data_dir_override(name, val.as_deref())
}

fn resolve_brand_dir(root: PathBuf) -> PathBuf {
    let current = root.join(crate::branding::DATA_DIR_NAME);
    if current.exists() {
        return current;
    }
    let legacy = root.join(crate::branding::LEGACY_DATA_DIR_NAME);
    if legacy.exists() {
        return legacy;
    }
    current
}

fn app_data_dir_with_override(name: &str, val: Option<&OsStr>) -> PathBuf {
    match parse_data_dir_override(name, val) {
        Ok(Some(dir)) => dir,
        _ => resolve_brand_dir(config_root()),
    }
}

fn local_app_data_dir_with_override(name: &str, val: Option<&OsStr>) -> Option<PathBuf> {
    match parse_data_dir_override(name, val) {
        Ok(Some(dir)) => Some(dir),
        _ => local_data_root().map(resolve_brand_dir),
    }
}

/// App-owned config/state folder (`$MOCHI_DATA_DIR` / `$OPENTALK_DATA_DIR` when set, otherwise
/// `<config_root>/Mochi`, falling back to `<config_root>/Opentalk` when only the legacy folder exists).
pub fn app_data_dir() -> PathBuf {
    let (name, val) = active_data_dir_override_raw();
    app_data_dir_with_override(name, val.as_deref())
}

/// App-owned local data folder (`$MOCHI_DATA_DIR` / `$OPENTALK_DATA_DIR` when set, otherwise
/// `<local_data_root>/Mochi`, falling back to `<local_data_root>/Opentalk` when only the legacy folder exists).
pub fn local_app_data_dir() -> Option<PathBuf> {
    let (name, val) = active_data_dir_override_raw();
    local_app_data_dir_with_override(name, val.as_deref())
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn settings_live_in_application_support_not_temp() {
    let home = home_dir().expect("HOME");
    let path = crate::AppConfig::config_path();
    assert!(
        path.starts_with(home.join("Library/Application Support/Mochi"))
            || path.starts_with(home.join("Library/Application Support/Opentalk"))
    );
    assert!(!path.starts_with(std::env::temp_dir()));
    assert_eq!(
        local_data_root(),
        Some(home.join("Library/Application Support"))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_override_defaults_when_unset_and_rejects_invalid_values() {
        assert_eq!(parse_data_dir_override(DATA_DIR_ENV, None), Ok(None));
        assert_eq!(
            app_data_dir_with_override(DATA_DIR_ENV, None),
            resolve_brand_dir(config_root())
        );
        assert_eq!(
            local_app_data_dir_with_override(DATA_DIR_ENV, None),
            local_data_root().map(resolve_brand_dir)
        );

        assert!(parse_data_dir_override(DATA_DIR_ENV, Some(OsStr::new(""))).is_err());
        assert!(parse_data_dir_override(DATA_DIR_ENV, Some(OsStr::new("   "))).is_err());
        assert!(parse_data_dir_override(DATA_DIR_ENV, Some(OsStr::new("relative/mochi"))).is_err());

        let abs = std::env::temp_dir().join("mochi-override-unit");
        assert_eq!(parse_data_dir_override(DATA_DIR_ENV, Some(abs.as_os_str())), Ok(Some(abs.clone())));
        assert_eq!(app_data_dir_with_override(DATA_DIR_ENV, Some(abs.as_os_str())), abs);
        assert_eq!(local_app_data_dir_with_override(DATA_DIR_ENV, Some(abs.as_os_str())), Some(abs));
    }

    #[test]
    fn resolve_brand_dir_falls_back_to_legacy_opentalk_only_when_mochi_absent() {
        let root = std::env::temp_dir().join(format!("mochi-brand-dir-{}", crate::Uuid::new_v4()));
        let mochi = root.join("Mochi");
        let legacy = root.join("Opentalk");
        std::fs::create_dir_all(&root).unwrap();
        assert_eq!(resolve_brand_dir(root.clone()), mochi);
        std::fs::create_dir_all(&legacy).unwrap();
        assert_eq!(resolve_brand_dir(root.clone()), legacy);
        std::fs::create_dir_all(&mochi).unwrap();
        assert_eq!(resolve_brand_dir(root.clone()), mochi);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn env_override_routes_app_owned_core_paths_without_touching_home() {
        let dir = std::env::temp_dir().join(format!("mochi-data-dir-test-{}", crate::Uuid::new_v4()));
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "paths::tests::verify_env_override_child", "--ignored"])
            .env(DATA_DIR_ENV, &dir)
            .env_remove(LEGACY_DATA_DIR_ENV)
            .status()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(status.success(), "child process failed to verify {DATA_DIR_ENV}");

        let legacy_dir = std::env::temp_dir().join(format!("mochi-legacy-data-dir-test-{}", crate::Uuid::new_v4()));
        let legacy_status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "paths::tests::verify_env_override_child", "--ignored"])
            .env_remove(DATA_DIR_ENV)
            .env(LEGACY_DATA_DIR_ENV, &legacy_dir)
            .status()
            .unwrap();
        let _ = std::fs::remove_dir_all(&legacy_dir);
        assert!(legacy_status.success(), "child process failed to verify {LEGACY_DATA_DIR_ENV}");
    }

    #[test]
    #[ignore = "Invoked by env_override_routes_app_owned_core_paths_without_touching_home"]
    fn verify_env_override_child() {
        let expected = PathBuf::from(
            env_var_os_with_legacy(DATA_DIR_ENV, LEGACY_DATA_DIR_ENV).expect(DATA_DIR_ENV),
        );
        assert_eq!(validate_data_dir_override(), Ok(Some(expected.clone())));
        assert_eq!(app_data_dir(), expected);
        assert_eq!(local_app_data_dir(), Some(expected.clone()));
        assert_eq!(crate::AppConfig::config_path(), expected.join("config.json"));
        assert_eq!(crate::UserEvolutionStore::default_path(), expected.join("user-profile.json"));
        assert_eq!(crate::AppNotesStore::default_path(), expected.join("app-notes.json"));
        assert_eq!(crate::MemoryStore::new_default().root(), expected.join("memory"));
        assert!(expected.join("memory").is_dir());
    }
}
