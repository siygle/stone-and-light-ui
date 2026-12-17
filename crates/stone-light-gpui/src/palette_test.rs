use gpui::Hsla;

use crate::{StoneLightTheme, ThemeMode};

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= 1.5 / 255.0
}

fn assert_color(color: Hsla, r: u8, g: u8, b: u8, a: f32) {
    let rgba = color.to_rgb();
    assert!(
        near(rgba.r, r as f32 / 255.0)
            && near(rgba.g, g as f32 / 255.0)
            && near(rgba.b, b as f32 / 255.0),
        "expected #{r:02X}{g:02X}{b:02X} got rgba({}, {}, {}, {})",
        rgba.r,
        rgba.g,
        rgba.b,
        rgba.a
    );
    assert!((rgba.a - a).abs() <= 0.011, "alpha {} expected {a}", rgba.a);
}

#[test]
fn daylight_tokens_round_trip_to_hex() {
    let theme = StoneLightTheme::daylight();
    assert_eq!(theme.mode, ThemeMode::Daylight);
    assert_color(theme.bg_canvas, 0xF4, 0xF0, 0xE8, 1.0);
    assert_color(theme.bg_surface, 0xFC, 0xFB, 0xF8, 1.0);
    assert_color(theme.bg_elevated, 0xFF, 0xFF, 0xFF, 1.0);
    assert_color(theme.bg_subtle, 0xEA, 0xE4, 0xD8, 1.0);
    assert_color(theme.border_default, 0xD8, 0xD0, 0xC3, 1.0);
    assert_color(theme.border_strong, 0xB7, 0xAE, 0xA0, 1.0);
    assert_color(theme.text_primary, 0x1F, 0x23, 0x28, 1.0);
    assert_color(theme.text_secondary, 0x52, 0x58, 0x60, 1.0);
    assert_color(theme.text_muted, 0x7C, 0x81, 0x89, 1.0);
    assert_color(theme.accent_primary, 0x0F, 0x5C, 0x73, 1.0);
    assert_color(theme.accent_primary_hover, 0x0B, 0x49, 0x5C, 1.0);
    assert_color(theme.accent_on_primary, 0xFA, 0xF8, 0xF5, 1.0);
    assert_color(theme.accent_secondary, 0x9B, 0x3B, 0x48, 1.0);
    assert_color(theme.accent_gold, 0xB5, 0x89, 0x32, 1.0);
    assert_color(theme.focus_glow, 0x0F, 0x5C, 0x73, 0.22);
    assert_color(theme.status_success_bg, 0xE3, 0xF1, 0xF4, 1.0);
    assert_color(theme.status_success_text, 0x0E, 0x52, 0x66, 1.0);
    assert_color(theme.status_warn_bg, 0xF7, 0xEE, 0xDB, 1.0);
    assert_color(theme.status_warn_text, 0x8A, 0x62, 0x16, 1.0);
    assert_color(theme.status_danger_bg, 0xF6, 0xE4, 0xE7, 1.0);
    assert_color(theme.status_danger_text, 0x8B, 0x2D, 0x3A, 1.0);
}

#[test]
fn nocturne_tokens_round_trip_to_hex() {
    let theme = StoneLightTheme::nocturne();
    assert_eq!(theme.mode, ThemeMode::Nocturne);
    assert_eq!(
        StoneLightTheme::for_mode(ThemeMode::Nocturne).mode,
        theme.mode
    );
    assert_color(theme.bg_canvas, 0x12, 0x10, 0x0E, 1.0);
    assert_color(theme.bg_surface, 0x1B, 0x17, 0x14, 1.0);
    assert_color(theme.bg_elevated, 0x24, 0x1F, 0x1A, 1.0);
    assert_color(theme.bg_subtle, 0x2C, 0x25, 0x1F, 1.0);
    assert_color(theme.border_default, 0x38, 0x2F, 0x27, 1.0);
    assert_color(theme.border_strong, 0x54, 0x46, 0x39, 1.0);
    assert_color(theme.text_primary, 0xF5, 0xEF, 0xE6, 1.0);
    assert_color(theme.text_secondary, 0xC5, 0xB9, 0xAA, 1.0);
    assert_color(theme.text_muted, 0x8F, 0x83, 0x75, 1.0);
    assert_color(theme.accent_primary, 0xE0, 0x95, 0x37, 1.0);
    assert_color(theme.accent_primary_hover, 0xEC, 0xA6, 0x4D, 1.0);
    assert_color(theme.accent_on_primary, 0x17, 0x12, 0x0D, 1.0);
    assert_color(theme.accent_secondary, 0xC9, 0x5B, 0x67, 1.0);
    assert_color(theme.accent_gold, 0xF5, 0xC9, 0x78, 1.0);
    assert_color(theme.focus_glow, 0xF5, 0xC9, 0x78, 0.28);
    assert_color(theme.status_success_bg, 0x17, 0x2E, 0x35, 1.0);
    assert_color(theme.status_success_text, 0x6B, 0xC4, 0xDB, 1.0);
    assert_color(theme.status_warn_bg, 0x33, 0x26, 0x15, 1.0);
    assert_color(theme.status_warn_text, 0xF5, 0xC9, 0x78, 1.0);
    assert_color(theme.status_danger_bg, 0x36, 0x1C, 0x20, 1.0);
    assert_color(theme.status_danger_text, 0xE8, 0x8B, 0x95, 1.0);
}

#[test]
fn geometry_matches_the_token_scale() {
    use crate::{
        FONT_SIZE_MD, MOTIF_CRENELLATION_SEGMENTS, MOTIF_FOCUS_RING, MOTIF_STEP_LIGHT,
        RADIUS_ARCH_BL, RADIUS_ARCH_BR, RADIUS_ARCH_TL, RADIUS_ARCH_TR, RADIUS_LG, RADIUS_MD,
        RADIUS_SM, SPACE_0, SPACE_12, SPACE_16, SPACE_24, SPACE_32, SPACE_4, SPACE_48, SPACE_8,
    };

    assert_eq!(RADIUS_SM, 3.0);
    assert_eq!(RADIUS_MD, 6.0);
    assert_eq!(RADIUS_LG, 10.0);
    assert_eq!(
        (
            RADIUS_ARCH_TL,
            RADIUS_ARCH_TR,
            RADIUS_ARCH_BR,
            RADIUS_ARCH_BL
        ),
        (12.0, 12.0, 4.0, 4.0)
    );
    assert_eq!(
        [SPACE_0, SPACE_4, SPACE_8, SPACE_12, SPACE_16, SPACE_24, SPACE_32, SPACE_48],
        [0.0, 4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0]
    );
    assert_eq!(MOTIF_STEP_LIGHT, 7.0);
    assert_eq!(MOTIF_CRENELLATION_SEGMENTS, 6.0);
    assert_eq!(MOTIF_FOCUS_RING, 3.0);
    assert_eq!(FONT_SIZE_MD, 15.0);
}
