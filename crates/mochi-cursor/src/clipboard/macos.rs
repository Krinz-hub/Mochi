use super::{clipboard, ClipboardSnapshot, MAX_CLIPBOARD_SNAPSHOT_IMAGE_BYTES};
use anyhow::{Context, Result};
use objc2_app_kit::NSPasteboard;
use std::path::PathBuf;

pub(super) fn write_files(paths: &[PathBuf]) -> Result<()> {
    arboard::Clipboard::new()
        .context("failed to open the clipboard")?
        .set()
        .file_list(paths)
        .context("failed to copy files to the clipboard")
}

pub(super) fn change_count() -> Option<isize> {
    Some(NSPasteboard::generalPasteboard().changeCount())
}

pub(super) fn capture_snapshot() -> ClipboardSnapshot {
    let pb = NSPasteboard::generalPasteboard();
    let Some(types) = pb.types() else {
        return ClipboardSnapshot::Empty;
    };
    if types.is_empty() {
        return ClipboardSnapshot::Empty;
    }
    let names: Vec<String> = types.iter().map(|t| t.to_string()).collect();
    // Skip concealed/transient items (e.g. password managers), file references, and rich formats
    // whose styling would be silently lost if restored as plain UTF-8 text.
    if names.iter().any(|t| {
        matches!(
            t.as_str(),
            "org.nspasteboard.ConcealedType"
                | "org.nspasteboard.TransientType"
                | "public.file-url"
                | "NSFilenamesPboardType"
                | "com.apple.pasteboard.promised-file-url"
                | "com.apple.pasteboard.promised-file-content-type"
                | "public.rtf"
                | "public.rtfd"
                | "com.apple.rtfd"
                | "public.html"
                | "Apple Web Archive pasteboard type"
        )
    }) {
        return ClipboardSnapshot::Unrestorable {
            reason: "clipboard contains protected, transient, file, or rich-text items".into(),
        };
    }
    let has_text = names.iter().any(|t| {
        matches!(
            t.as_str(),
            "public.utf8-plain-text" | "public.plain-text" | "NSStringPboardType"
        )
    });
    let has_image = names.iter().any(|t| {
        matches!(
            t.as_str(),
            "public.png" | "public.tiff" | "public.jpeg" | "NSTIFFPboardType"
        )
    });
    let Ok(mut cb) = clipboard() else {
        return ClipboardSnapshot::Unrestorable {
            reason: "could not open clipboard".into(),
        };
    };
    if has_text && has_image {
        return ClipboardSnapshot::Unrestorable {
            reason: "clipboard contains both text and image representations".into(),
        };
    }
    if has_text {
        return match cb.get_text() {
            Ok(text) => ClipboardSnapshot::Text(text),
            Err(_) => ClipboardSnapshot::Unrestorable {
                reason: "failed to read clipboard text".into(),
            },
        };
    }
    if has_image {
        return match cb.get_image() {
            Ok(img) if img.bytes.len() <= MAX_CLIPBOARD_SNAPSHOT_IMAGE_BYTES => {
                ClipboardSnapshot::Image {
                    width: img.width,
                    height: img.height,
                    rgba: img.bytes.into_owned(),
                }
            }
            Ok(img) => ClipboardSnapshot::Unrestorable {
                reason: format!("clipboard image too large to snapshot ({} bytes)", img.bytes.len()),
            },
            Err(_) => ClipboardSnapshot::Unrestorable {
                reason: "failed to read clipboard image".into(),
            },
        };
    }
    ClipboardSnapshot::Unrestorable {
        reason: "clipboard contains non-text/non-image format".into(),
    }
}
