//! `Mochi.app`. The release asset is a zip of the bundle.
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub const ASSET: &str = "Mochi-macOS-arm64.zip";
const BUNDLE: &str = "Mochi.app";
// Accept legacy Opentalk.app layout when unpacking older updater archives.
const LEGACY_BUNDLE: &str = "Opentalk.app";

/// The running bundle, or an error for a bare `mochi` binary.
pub fn installed_path() -> Result<PathBuf> {
    let exe = std::env::current_exe()?;
    exe.ancestors()
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        .map(Path::to_owned)
        .context("Move Mochi to Applications to install updates")
}

pub fn updates_dir() -> Result<PathBuf> {
    Ok(mochi_core::paths::local_app_data_dir()
        .context("Missing home folder")?
        .join("Updates"))
}

/// Unpacks next to `target`, so the swap is two renames on one volume.
pub fn replace_bundle(target: &Path, archive: &Path) -> Result<()> {
    let folder = target.parent().context("Missing installation folder")?;
    let stage = folder.join(format!(".mochi-update-{}", std::process::id()));
    fs::create_dir(&stage).context("Mochi cannot write to its folder. Move it to Applications.")?;
    let result = swap(target, archive, &stage);
    if target.exists() || !stage.join("previous.app").exists() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}

// TCC grants belong to the signed app identity. New builds use `com.mochi.app`;
// allow `com.opentalk.app` on the previously installed bundle during continuity checks.
fn designated_requirement(bundle: &Path, allow_legacy_id: bool) -> Result<String> {
    let requirement = if allow_legacy_id {
        r#"-R=(identifier "com.mochi.app" or identifier "com.opentalk.app") and anchor apple generic and certificate leaf[field.1.2.840.113635.100.6.1.13] exists"#
    } else {
        r#"-R=identifier "com.mochi.app" and anchor apple generic and certificate leaf[field.1.2.840.113635.100.6.1.13] exists"#
    };
    let status = Command::new("/usr/bin/codesign")
        .args(["--verify", "--strict", "--deep", requirement])
        .arg(bundle).status()?;
    ensure!(status.success(), "Mochi needs a valid Developer ID signature. Install the signed release once before using automatic updates.");
    let output = Command::new("/usr/bin/codesign").args(["-d", "-r-"]).arg(bundle).output()?;
    ensure!(output.status.success(), "Could not read the app signing requirement");
    let raw = String::from_utf8(output.stdout)?;
    let req = raw.lines().find_map(|line| line.strip_prefix("designated => "))
        .filter(|line| !line.is_empty()).context("Missing signing requirement")?;
    Ok(req.to_owned())
}

fn verify_continuity(current: &Path, next: &Path) -> Result<()> {
    let old = designated_requirement(current, true)?;
    let new = designated_requirement(next, false)?;
    for (bundle, requirement) in [(next, old), (current, new)] {
        let status = Command::new("/usr/bin/codesign").args(["--verify", "--strict"])
            .arg(format!("-R={requirement}")).arg(bundle).status()?;
        ensure!(status.success(), "Update stopped because the app signing identity changed. Your installed app is unchanged.");
    }
    Ok(())
}

fn swap(target: &Path, archive: &Path, stage: &Path) -> Result<()> {
    let status = Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(archive).arg(stage).status()?;
    let next = if stage.join(BUNDLE).is_dir() {
        stage.join(BUNDLE)
    } else {
        stage.join(LEGACY_BUNDLE)
    };
    ensure!(status.success() && next.is_dir(), "The update could not be unpacked");
    verify_continuity(target, &next)?;
    replace_verified(target, &next, stage)
}

fn replace_verified(target: &Path, next: &Path, stage: &Path) -> Result<()> {
    let previous = stage.join("previous.app");
    fs::rename(target, &previous)?;
    if let Err(err) = fs::rename(&next, target) {
        fs::rename(&previous, target)?;
        return Err(err.into());
    }
    Ok(())
}

pub fn launch(bundle: &Path) -> Result<()> {
    let status = Command::new("/usr/bin/open").arg("-n").arg(bundle).status()?;
    ensure!(status.success(), "Mochi was updated. Open it again.");
    Ok(())
}

pub fn report_error(error: &anyhow::Error) {
    tracing::error!("{error:#}");
    let _ = Command::new("/usr/bin/osascript")
        .args(["-e", "on run argv", "-e", "display alert \"Mochi\" message (item 1 of argv)", "-e", "end run"])
        .arg(format!("{error:#}"))
        .status();
}

#[test]
fn update_swaps_the_bundle_and_keeps_it_when_the_archive_is_bad() -> Result<()> {
    let root = std::env::temp_dir().join(format!("bua-bundle-{}", std::process::id()));
    let (installed, built) = (root.join("Applications").join(BUNDLE), root.join("build").join(BUNDLE));
    for (bundle, data) in [(&installed, "old"), (&built, "new")] {
        fs::create_dir_all(bundle)?;
        fs::write(bundle.join("app"), data)?;
    }
    let zip = root.join(ASSET);
    fs::write(&zip, "broken")?;
    assert!(replace_bundle(&installed, &zip).is_err());
    assert_eq!(fs::read_to_string(installed.join("app"))?, "old");

    let status = Command::new("/usr/bin/ditto").args(["-c", "-k", "--keepParent"]).arg(&built).arg(&zip).status()?;
    ensure!(status.success(), "ditto failed");
    // A well-formed but unsigned archive must never replace the app.
    assert!(replace_bundle(&installed, &zip).is_err());
    assert_eq!(fs::read_to_string(installed.join("app"))?, "old");
    replace_verified(&installed, &built, &root)?;
    assert_eq!(fs::read_to_string(installed.join("app"))?, "new");
    assert_eq!(fs::read_dir(root.join("Applications"))?.count(), 1);
    fs::remove_dir_all(root)?;
    Ok(())
}
