//! Centralized Mochi design tokens.
//!
//! Every surface, text, border, accent, radius, spacing, and typography value in
//! the companion app, settings window, onboarding, and dev component showcase
//! reads from this single module.

use opentalk_core::ThemePalette;
use rune::{Color, TextStyle};
use std::sync::atomic::{AtomicU8, Ordering};

static ACTIVE_PALETTE: AtomicU8 = AtomicU8::new(10);

pub fn set_palette(palette: ThemePalette) {
    ACTIVE_PALETTE.store(palette.to_u8(), Ordering::Relaxed);
}

pub fn palette() -> ThemePalette {
    ThemePalette::from_u8(ACTIVE_PALETTE.load(Ordering::Relaxed))
}

// ── Default Color Palette Constants (Midnight Violet) ─────────────────────────
#[allow(dead_code)] pub const BG: u32 = 0x08080D;
#[allow(dead_code)] pub const SURFACE_1: u32 = 0x0F0F13;
#[allow(dead_code)] pub const SURFACE_2: u32 = 0x16161D;
#[allow(dead_code)] pub const SURFACE_ELEVATED: u32 = 0x1C1C26;
#[allow(dead_code)] pub const HOVER: u32 = 0x22222E;
#[allow(dead_code)] pub const BORDER: u32 = 0x262632;
#[allow(dead_code)] pub const BORDER_STRONG: u32 = 0x363648;

#[allow(dead_code)] pub const PURPLE: u32 = 0x8B5CF6;
#[allow(dead_code)] pub const PURPLE_ALT: u32 = 0xA78BFA;
#[allow(dead_code)] pub const CYAN: u32 = 0x22D3EE;

#[allow(dead_code)] pub const TEXT_PRIMARY: u32 = 0xF5F5F7;
#[allow(dead_code)] pub const TEXT_SECONDARY: u32 = 0xA1A1AA;
#[allow(dead_code)] pub const TEXT_MUTED: u32 = 0x71717A;

pub const SUCCESS: u32 = 0x22C55E; // Success
pub const WARNING: u32 = 0xF59E0B; // Warning
pub const ERROR: u32 = 0xEF4444; // Error

pub fn bg() -> Color { Color::srgb(palette().colors().bg) }
pub fn surface() -> Color { Color::srgb(palette().colors().surface_1) }
pub fn surface_2() -> Color { Color::srgb(palette().colors().surface_2) }
pub fn elevated() -> Color { Color::srgb(palette().colors().elevated) }
pub fn hover() -> Color { Color::srgb(palette().colors().hover) }
pub fn border() -> Color { Color::srgb(palette().colors().border) }
pub fn border_strong() -> Color { Color::srgb(palette().colors().border_strong) }

pub fn purple() -> Color { Color::srgb(palette().colors().accent) }
pub fn purple_alt() -> Color { Color::srgb(palette().colors().accent_alt) }
pub fn cyan() -> Color { Color::srgb(palette().colors().highlight) }

pub fn text_primary() -> Color { Color::srgb(palette().colors().text_primary) }
pub fn text_secondary() -> Color { Color::srgb(palette().colors().text_secondary) }
pub fn text_muted() -> Color { Color::srgb(palette().colors().text_muted) }

pub fn success() -> Color { Color::srgb(if light() { 0x137349 } else { SUCCESS }) }
pub fn warning() -> Color { Color::srgb(if light() { 0x8D5200 } else { WARNING }) }
pub fn error() -> Color { Color::srgb(if light() { 0xB42934 } else { ERROR }) }

pub fn contrast_ink() -> Color { Color::srgb(palette().colors().contrast_ink) }

// ── Radius & Spacing Tokens ───────────────────────────────────────────────────
pub const R_SM: f32 = 6.0;
pub const R_MD: f32 = 8.0;
pub const R_PANEL: f32 = 12.0;
pub const R_OVERLAY: f32 = 16.0;

#[allow(dead_code)]
pub const SPACE: [f32; 7] = [4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 32.0];

// ── Typography Scale (Inter) ──────────────────────────────────────────────────
pub fn inter(size: f32, weight: f32) -> TextStyle {
    let tracking = if size >= 24.0 { -0.025 * size } else { -0.01 * size };
    TextStyle::new(size, weight).tracking(tracking)
}

#[allow(dead_code)]
pub fn display() -> TextStyle { inter(32.0, 600.0).lh(40.0) }
#[allow(dead_code)]
pub fn heading() -> TextStyle { inter(24.0, 600.0).lh(32.0) }
#[allow(dead_code)]
pub fn section() -> TextStyle { inter(18.0, 500.0).lh(28.0) }
#[allow(dead_code)]
pub fn body() -> TextStyle { inter(14.0, 400.0).lh(22.0) }
#[allow(dead_code)]
pub fn label() -> TextStyle { inter(13.0, 500.0).lh(18.0) }
#[allow(dead_code)]
pub fn caption() -> TextStyle { inter(12.0, 400.0).lh(18.0) }
#[allow(dead_code)]
pub fn shortcut() -> TextStyle { inter(11.0, 500.0).lh(14.0) }

pub fn light() -> bool { matches!(palette(), ThemePalette::Washi | ThemePalette::Azuki) }

pub fn rgb(hex: u32) -> (u8,u8,u8) { opentalk_core::PaletteColors::rgb(hex) }
pub fn paint(hex: u32, alpha: u8) -> tiny_skia::Color {
    let (r,g,b) = rgb(hex);
    tiny_skia::Color::from_rgba8(r,g,b,alpha)
}
pub fn spectrum(t: f32) -> (u8,u8,u8) {
    let c = palette().colors();
    let (r,g,b) = rgb(c.accent);
    let (x,y,z) = rgb(c.highlight);
    let mix = |a:u8,b:u8| (a as f32 + (b as f32-a as f32)*t) as u8;
    (mix(r,x),mix(g,y),mix(b,z))
}
