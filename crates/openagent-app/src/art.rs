//! Original, cached Open Agent Rune artwork. Only the reveal and layout animate.
use rune::{El, Pixels, el};
use std::sync::OnceLock;
use tiny_skia::{
    Color, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, SpreadMode, Stroke,
    Transform,
};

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

/// Transparent Open Agent ring + white cursor mark.
pub fn sidebar_mark(height: f32) -> El {
    static MARK: OnceLock<(Pixels, f32)> = OnceLock::new();
    let (mark, aspect) = MARK.get_or_init(|| {
        let image = Pixmap::decode_png(include_bytes!("../../../assets/cursor.png"))
            .expect("bundled Open Agent mark");
        let aspect = image.width() as f32 / image.height() as f32;
        (pixels(image), aspect)
    });
    el().size(height * aspect, height).pixels(mark)
}

/// Monochrome Open Agent ring + cursor mark for brand showcase.
pub fn mono_mark(height: f32) -> El {
    static MONO: OnceLock<(Pixels, f32)> = OnceLock::new();
    let (mark, aspect) = MONO.get_or_init(|| {
        let image = Pixmap::decode_png(include_bytes!(
            "../../../assets/brand/open-agent-tray-template.png"
        ))
        .expect("bundled monochrome Open Agent mark");
        let aspect = image.width() as f32 / image.height() as f32;
        (pixels(image), aspect)
    });
    el().size(height * aspect, height).pixels(mark)
}

/// Subtle purple-to-cyan intelligence wave flanking the centered Open Agent mark.
pub fn light(width: f32, reveal: f32) -> El {
    static LIGHT: OnceLock<Pixels> = OnceLock::new();
    let picture = LIGHT.get_or_init(|| {
        let mut frame = Pixmap::new(1400, 400).unwrap();
        let mut pen = Paint::default();
        pen.anti_alias = true;
        for i in 0..44 {
            let u = i as f32 / 43.;
            let phase = (u - 0.5) * 2.0;
            let amp = 112. * (1. - 0.35 * phase.abs());
            let mut path = PathBuilder::new();
            path.move_to(0., 200.);
            path.cubic_to(
                320.,
                200. - amp * phase.sin(),
                500.,
                200. + amp * (phase * 1.7).cos() * 0.85,
                700.,
                200. + 28. * phase,
            );
            path.cubic_to(
                920.,
                200. - amp * (phase * 1.5).cos() * 0.8,
                1100.,
                200. + amp * phase.sin() * 0.9,
                1400.,
                200.,
            );
            let alpha = (20. + 92. * (u * std::f32::consts::PI).sin().powi(2)) as u8;
            let stops = [
                (0.00, 139, 92, 246, 0),
                (0.22, 139, 92, 246, alpha),
                (0.45, 167, 139, 250, alpha),
                (0.62, 139, 92, 246, alpha),
                (0.80, 34, 211, 238, alpha / 2),
                (1.00, 34, 211, 238, 0),
            ];
            pen.shader = LinearGradient::new(
                Point::from_xy(0., 0.),
                Point::from_xy(1400., 0.),
                stops
                    .map(|(t, r, g, b, a)| GradientStop::new(t, Color::from_rgba8(r, g, b, a)))
                    .to_vec(),
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap();
            let path = path.finish().unwrap();
            frame.stroke_path(
                &path,
                &pen,
                &Stroke {
                    width: 1.25,
                    ..Stroke::default()
                },
                Transform::identity(),
                None,
            );
        }
        // Subtle dark core + restrained violet halo framing the mark.
        pen.shader = tiny_skia::Shader::SolidColor(Color::from_rgba8(8, 8, 13, 24));
        for radius in (48..156).rev().step_by(4) {
            frame.fill_path(
                &PathBuilder::from_circle(700., 200., radius as f32).unwrap(),
                &pen,
                tiny_skia::FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
        pen.set_color(Color::from_rgba8(139, 92, 246, 12));
        for radius in (54..116).rev().step_by(8) {
            frame.fill_path(
                &PathBuilder::from_circle(700., 200., radius as f32).unwrap(),
                &pen,
                tiny_skia::FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
        let mark = Pixmap::decode_png(include_bytes!("../../../assets/cursor.png")).unwrap();
        let draw_size = 136.0_f32;
        let s = draw_size / mark.width() as f32;
        frame.draw_pixmap(
            0,
            0,
            mark.as_ref(),
            &tiny_skia::PixmapPaint {
                quality: tiny_skia::FilterQuality::Bicubic,
                ..Default::default()
            },
            Transform::from_row(s, 0., 0., s, 700. - draw_size * 0.5, 200. - draw_size * 0.5),
            None,
        );
        pixels(frame)
    });
    el().size(width * (0.64 + 0.36 * reveal), width / 3.5)
        .pixels(picture)
        .opacity(reveal)
}

pub fn signature(t: f32) -> El {
    static LETTERS: OnceLock<Pixels> = OnceLock::new();
    let letters = LETTERS.get_or_init(|| {
        let font = openagent_cursor::typography::inter(false);
        let mut canvas = Pixmap::new(960, 192).unwrap();
        if let Some(font) = font {
            let word = "Welcome to";
            let size = 104.;
            let width: f32 = openagent_cursor::typography::measure_text(word, size, Some(font));
            openagent_cursor::typography::draw_text(
                &mut canvas,
                font,
                word,
                size,
                ((960. - width) / 2.) as i32,
                128,
                (161, 161, 170),
            );
        }
        pixels(canvas)
    });
    el().size(320., 64.).child(
        el().size(320. * t, 64.)
            .clip_rounded(0.1)
            .child(el().size(320., 64.).min_w(320.).pixels(letters)),
    )
}
