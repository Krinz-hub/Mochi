use super::*;
pub(super) fn write_files(paths: &[PathBuf]) -> Result<()> {
    clipboard()?.set().file_list(paths)?;
    Ok(())
}

pub(super) fn change_count() -> Option<isize> {
    None
}

pub(super) fn capture_snapshot() -> ClipboardSnapshot {
    capture_snapshot_via_arboard()
}
