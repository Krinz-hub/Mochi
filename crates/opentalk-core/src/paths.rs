//! Per-user folders. Windows uses its environment variables, macOS uses `~/Library`.
use std::ffi::OsStr;
use std::path::PathBuf;

/// Explicit opt-in override for Mochi's own config, logs, memory, profiles, and data folder.
/// Leaves `HOME` untouched so external CLI providers resolve normally without copying credentials.
pub const DATA_DIR_ENV: &str = "OPENTALK_DATA_DIR";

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

fn parse_data_dir_override(val: Option<&OsStr>) -> Result<Option<PathBuf>, String> {
    let Some(raw) = val else {
        return Ok(None);
    };
    if raw.is_empty() || raw.to_string_lossy().trim().is_empty() {
        return Err(format!(
            "{DATA_DIR_ENV} is set but empty; pass an absolute path or unset it."
        ));
    }
    let path = PathBuf::from(raw);
    if !path.is_absolute() {
        return Err(format!(
            "{DATA_DIR_ENV} must be an absolute path (got '{}').",
            path.display()
        ));
    }
    Ok(Some(path))
}

/// Validates `OPENTALK_DATA_DIR` so misconfigured empty or relative values fail closed
/// instead of silently falling back to the user's real Mochi/Opentalk data directory.
pub fn validate_data_dir_override() -> Result<Option<PathBuf>, String> {
    parse_data_dir_override(std::env::var_os(DATA_DIR_ENV).as_deref())
}

fn app_data_dir_with_override(val: Option<&OsStr>) -> PathBuf {
    match parse_data_dir_override(val) {
        Ok(Some(dir)) => dir,
        _ => config_root().join(crate::branding::DATA_DIR_NAME),
    }
}

fn local_app_data_dir_with_override(val: Option<&OsStr>) -> Option<PathBuf> {
    match parse_data_dir_override(val) {
        Ok(Some(dir)) => Some(dir),
        _ => local_data_root().map(|r| r.join(crate::branding::DATA_DIR_NAME)),
    }
}

/// App-owned config/state folder (`$OPENTALK_DATA_DIR` when set, otherwise `<config_root>/Opentalk`).
pub fn app_data_dir() -> PathBuf {
    app_data_dir_with_override(std::env::var_os(DATA_DIR_ENV).as_deref())
}

/// App-owned local data folder (`$OPENTALK_DATA_DIR` when set, otherwise `<local_data_root>/Opentalk`).
pub fn local_app_data_dir() -> Option<PathBuf> {
    local_app_data_dir_with_override(std::env::var_os(DATA_DIR_ENV).as_deref())
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn settings_live_in_application_support_not_temp() {
    let home = home_dir().expect("HOME");
    let path = crate::AppConfig::config_path();
    assert!(path.starts_with(home.join("Library/Application Support/Opentalk")));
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
        assert_eq!(parse_data_dir_override(None), Ok(None));
        assert_eq!(
            app_data_dir_with_override(None),
            config_root().join(crate::branding::DATA_DIR_NAME)
        );
        assert_eq!(
            local_app_data_dir_with_override(None),
            local_data_root().map(|r| r.join(crate::branding::DATA_DIR_NAME))
        );

        assert!(parse_data_dir_override(Some(OsStr::new(""))).is_err());
        assert!(parse_data_dir_override(Some(OsStr::new("   "))).is_err());
        assert!(parse_data_dir_override(Some(OsStr::new("relative/mochi"))).is_err());

        let abs = std::env::temp_dir().join("opentalk-override-unit");
        assert_eq!(parse_data_dir_override(Some(abs.as_os_str())), Ok(Some(abs.clone())));
        assert_eq!(app_data_dir_with_override(Some(abs.as_os_str())), abs);
        assert_eq!(local_app_data_dir_with_override(Some(abs.as_os_str())), Some(abs));
    }

    #[test]
    fn env_override_routes_app_owned_core_paths_without_touching_home() {
        let dir = std::env::temp_dir().join(format!("opentalk-data-dir-test-{}", crate::Uuid::new_v4()));
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "paths::tests::verify_env_override_child", "--ignored"])
            .env(DATA_DIR_ENV, &dir)
            .status()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(status.success(), "child process failed to verify {DATA_DIR_ENV}");
    }

    #[test]
    #[ignore = "Invoked by env_override_routes_app_owned_core_paths_without_touching_home"]
    fn verify_env_override_child() {
        let expected = PathBuf::from(std::env::var_os(DATA_DIR_ENV).expect(DATA_DIR_ENV));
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
