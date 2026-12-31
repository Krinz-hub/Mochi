//! Original, cached Mochi Rune artwork. Only the reveal and layout animate.
use rune::{El, Pixels, el};
use std::sync::OnceLock;
use tiny_skia::Pixmap;

fn pixels(canvas: Pixmap) -> Pixels {
    let rgba = canvas
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    Pixels::from_rgba(canvas.width(), canvas.height(), rgba)
}

/// Use the same palette-aware mark on onboarding, the sidebar and notch.
pub fn themed_mark() -> &'static Pixmap {
    static IMAGES: [OnceLock<Pixmap>; opentalk_core::ThemePalette::ALL.len()] = [const { OnceLock::new() }; opentalk_core::ThemePalette::ALL.len()];
    let theme = crate::theme::palette();
    IMAGES[theme.to_u8() as usize].get_or_init(|| {
        let mut mark = Pixmap::decode_png(include_bytes!("../../../assets/brand/mochi-mark.png")).expect("bundled mark");
        tint(&mut mark, theme);
        mark
    })
}

// Recolour the collar, glints and ear details. Keep the face legible on any surface.
fn tint(mark: &mut Pixmap, theme: opentalk_core::ThemePalette) {
    let (r,g,b) = crate::theme::rgb(theme.colors().accent);
    for px in mark.pixels_mut() {
        let src = px.demultiply();
        if src.red() == 179 && src.green() == 55 && src.blue() == 80 {
            *px = tiny_skia::ColorU8::from_rgba(r,g,b,src.alpha()).premultiply();
        } else if (src.red(),src.green(),src.blue()) == (255,152,142) {
            let blend = |x:u8| (x as u16 * 2 / 5 + 150) as u8;
            *px = tiny_skia::ColorU8::from_rgba(blend(r),blend(g),blend(b),src.alpha()).premultiply();
        }
    }
}

pub fn portrait(height: f32, listening: bool) -> El {
    static ART: [OnceLock<Pixels>; 2 * opentalk_core::ThemePalette::ALL.len()] =
        [const { OnceLock::new() }; 2 * opentalk_core::ThemePalette::ALL.len()];
    let theme = crate::theme::palette();
    let pic = ART[theme.to_u8() as usize * 2 + listening as usize].get_or_init(|| {
        let data: &[u8] = if listening { include_bytes!("../../../assets/brand/mochi-listen.png") }
                          else { include_bytes!("../../../assets/brand/mochi-rest.png") };
        let mut mark = Pixmap::decode_png(data).expect("Mochi portrait");
        tint(&mut mark, theme);
        pixels(mark)
    });
    el().size(height * 1.7,height).pixels(pic)
}

pub fn app_icon(height: f32) -> El {
    static ICON: OnceLock<Pixels> = OnceLock::new();
    let icon = ICON.get_or_init(|| pixels(Pixmap::decode_png(
        include_bytes!("../../../assets/cursor.png")).expect("Mochi icon")));
    el().size(height,height).pixels(icon)
}

pub fn sidebar_mark(height: f32) -> El {
    static MARK: [OnceLock<(Pixels, f32)>; opentalk_core::ThemePalette::ALL.len()] = [const { OnceLock::new() }; opentalk_core::ThemePalette::ALL.len()];
    let (mark, aspect) = MARK[crate::theme::palette().to_u8() as usize].get_or_init(|| {
        let image = themed_mark();
        (pixels(image.clone()), image.width() as f32 / image.height() as f32)
    });
    el().size(height * aspect, height).pixels(mark)
}

/// Monochrome Mochi cat mark for brand showcase.
pub fn mono_mark(height: f32) -> El {
    static MONO: OnceLock<(Pixels, f32)> = OnceLock::new();
    let (mark, aspect) = MONO.get_or_init(|| {
        let image = Pixmap::decode_png(include_bytes!(
            "../../../assets/brand/mochi-mono.png"
        ))
        .expect("bundled monochrome Mochi mark");
        let aspect = image.width() as f32 / image.height() as f32;
        (pixels(image), aspect)
    });
    el().size(height * aspect, height).pixels(mark)
}

/// Cache cursor thumbnails per style and palette, independently of the overlay.
pub fn cursor_thumbnail(style: opentalk_core::CursorStyle, theme: opentalk_core::ThemePalette) -> El {
    const COUNT: usize = opentalk_core::CursorStyle::ALL.len();
    static CACHE: [OnceLock<Option<Pixels>>; COUNT * opentalk_core::ThemePalette::ALL.len()] =
        [const { OnceLock::new() }; COUNT * opentalk_core::ThemePalette::ALL.len()];
    let idx = theme.to_u8() as usize * COUNT + style.to_index();
    let sample = CACHE[idx].get_or_init(|| {
        opentalk_cursor::overlay::cursor_sample(style, theme, false).map(pixels)
    });
    match sample {
        Some(pic) => el().size(35.,35.).pixels(pic),
        None => el().size(35.,35.),
    }
}
