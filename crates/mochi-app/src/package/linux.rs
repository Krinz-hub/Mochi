use anyhow::{Context, Result, ensure};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};
#[cfg(target_arch = "x86_64")]
pub const ASSET: &str = "Mochi-Linux-x86_64";
#[cfg(target_arch = "aarch64")]
pub const ASSET: &str = "Mochi-Linux-aarch64";
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
pub const ASSET: &str = "Mochi-Linux-source-only";

pub fn installed_path() -> Result<PathBuf> {
    let home = mochi_core::paths::home_dir().context("Missing HOME")?;
    let target = home.join(".local/bin/mochi");
    let legacy = home.join(".local/bin/opentalk");
    let current = std::env::current_exe()?;
    if current == target {
        return Ok(target);
    }
    if current == legacy {
        return Ok(legacy);
    }
    ensure!(
        false,
        "Update this build using its package manager or rebuild from source"
    );
    Ok(target)
}
pub fn updates_dir() -> Result<PathBuf> {
    Ok(mochi_core::paths::local_app_data_dir()
        .context("Missing data home")?
        .join("Updates"))
}
pub fn replace_bundle(target: &Path, image: &Path) -> Result<()> {
    let stage = target.with_file_name(format!(".mochi-{}", std::process::id()));
    let mut out = fs::File::create_new(&stage)?;
    let result = (|| {
        std::io::copy(&mut fs::File::open(image)?, &mut out)?;
        out.set_permissions(fs::Permissions::from_mode(0o755))?;
        out.sync_all()?;
        fs::rename(&stage, target)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(stage);
    }
    result
}
pub fn launch(target: &Path) -> Result<()> {
    std::process::Command::new(target).spawn()?;
    Ok(())
}
pub fn report_error(error: &anyhow::Error) {
    tracing::error!("{error:#}");
    eprintln!("{error:#}");
}
