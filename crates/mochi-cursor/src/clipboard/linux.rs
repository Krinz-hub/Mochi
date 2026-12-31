use super::*;
pub(super) fn write_files(paths: &[PathBuf]) -> Result<()> {
    clipboard()?.set().file_list(paths)?;
    Ok(())
}

pub(super) fn change_count() -> Option<isize> {
    None
}

pub(super) fn capture_snapshot() -> ClipboardSnapshot {
    // Without OS change-count tracking or format inspection, restoring could overwrite
    // concurrent user copies or wipe non-text/concealed clipboard items.
    ClipboardSnapshot::Unrestorable {
        reason: "clipboard restore unavailable without revision and format inspection on Linux".into(),
    }
}
