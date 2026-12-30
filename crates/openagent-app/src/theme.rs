//! Centralized Open Agent design tokens.
//!
//! Every surface, text, border, accent, radius, spacing, and typography value in
//! the companion app, settings window, onboarding, and dev component showcase
//! reads from this single module.

use rune::{Color, TextStyle};

// ── Color Palette Tokens ───────────────────────────────────────────────────────
pub const BG: u32 = 0x08080D; // Background
pub const SURFACE_1: u32 = 0x0F0F13; // Primary surface
pub const SURFACE_2: u32 = 0x16161D; // Secondary surface
pub const SURFACE_ELEVATED: u32 = 0x1C1C26; // Elevated surface
pub const HOVER: u32 = 0x22222E; // Subtle interactive hover
pub const BORDER: u32 = 0x262632; // Thin low-contrast border
pub const BORDER_STRONG: u32 = 0x363648; // Focus / emphasized border

pub const PURPLE: u32 = 0x8B5CF6; // Primary purple
pub const PURPLE_ALT: u32 = 0xA78BFA; // Secondary purple
pub const CYAN: u32 = 0x22D3EE; // Accent cyan

pub const TEXT_PRIMARY: u32 = 0xF5F5F7; // Primary text
pub const TEXT_SECONDARY: u32 = 0xA1A1AA; // Secondary text
pub const TEXT_MUTED: u32 = 0x71717A; // Muted text

pub const SUCCESS: u32 = 0x22C55E; // Success
pub const WARNING: u32 = 0xF59E0B; // Warning
pub const ERROR: u32 = 0xEF4444; // Error

pub fn bg() -> Color { Color::srgb(BG) }
pub fn surface() -> Color { Color::srgb(SURFACE_1) }
pub fn surface_2() -> Color { Color::srgb(SURFACE_2) }
pub fn elevated() -> Color { Color::srgb(SURFACE_ELEVATED) }
pub fn hover() -> Color { Color::srgb(HOVER) }
pub fn border() -> Color { Color::srgb(BORDER) }
pub fn border_strong() -> Color { Color::srgb(BORDER_STRONG) }

pub fn purple() -> Color { Color::srgb(PURPLE) }
pub fn purple_alt() -> Color { Color::srgb(PURPLE_ALT) }
pub fn cyan() -> Color { Color::srgb(CYAN) }

pub fn text_primary() -> Color { Color::srgb(TEXT_PRIMARY) }
pub fn text_secondary() -> Color { Color::srgb(TEXT_SECONDARY) }
pub fn text_muted() -> Color { Color::srgb(TEXT_MUTED) }

pub fn success() -> Color { Color::srgb(SUCCESS) }
pub fn warning() -> Color { Color::srgb(WARNING) }
pub fn error() -> Color { Color::srgb(ERROR) }

pub fn contrast_ink() -> Color { Color::srgb(0xFFFFFF) }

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
