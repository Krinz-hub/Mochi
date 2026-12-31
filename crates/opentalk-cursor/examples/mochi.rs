//! Export the actual settings artwork for all palettes, including the pressed state.
use opentalk_core::{CursorStyle,ThemePalette};
use opentalk_cursor::overlay::cursor_sample;
use std::path::PathBuf;
fn main() -> anyhow::Result<()> {
    let folder=PathBuf::from(std::env::args_os().nth(1).expect("Pass an output directory"));
    std::fs::create_dir_all(&folder)?;
    for theme in ThemePalette::ALL {
        for blink in [false,true] {
            let sample=cursor_sample(CursorStyle::Mochi,theme,blink).expect("cursor preview");
            sample.save_png(folder.join(format!("{}-{}.png",theme.to_u8(),if blink {"press"} else {"open"})))?;
        }
    }
    Ok(())
}
