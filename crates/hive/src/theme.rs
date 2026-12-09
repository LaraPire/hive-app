//! Hive's colour system: a warm "honey" accent on a calm neutral scale, in dark and light.

use rune::{Color, oklch, oklcha};

/// Every colour the UI uses, resolved for one appearance.
#[derive(Clone, Copy)]
pub struct Pal {
    pub dark: bool,
    pub bg: Color,
    pub sidebar: Color,
    pub surface: Color,
    pub surface_hi: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_soft: Color,
    pub on_accent: Color,
    pub ok: Color,
    pub ok_soft: Color,
    pub warn: Color,
    pub warn_soft: Color,
    pub danger: Color,
    pub danger_soft: Color,
    pub info: Color,
    pub info_soft: Color,
    pub hover: Color,
    pub scrim: Color,
    pub log_bg: Color,
}

pub fn pal(dark: bool) -> Pal {
    if dark {
        Pal {
            dark,
            bg: oklch(0.175, 0.006, 70.0),
            sidebar: oklch(0.205, 0.007, 70.0),
            surface: oklch(0.235, 0.008, 70.0),
            surface_hi: oklch(0.275, 0.009, 70.0),
            border: oklcha(1.0, 0.0, 0.0, 0.075),
            text: oklch(0.955, 0.006, 80.0),
            muted: oklch(0.74, 0.01, 80.0),
            faint: oklch(0.58, 0.01, 80.0),
            accent: oklch(0.80, 0.155, 80.0),
            accent_hover: oklch(0.85, 0.15, 82.0),
            accent_soft: oklcha(0.80, 0.155, 80.0, 0.14),
            on_accent: oklch(0.2, 0.03, 70.0),
            ok: oklch(0.78, 0.15, 150.0),
            ok_soft: oklcha(0.78, 0.15, 150.0, 0.15),
            warn: oklch(0.82, 0.14, 70.0),
            warn_soft: oklcha(0.82, 0.14, 70.0, 0.15),
            danger: oklch(0.70, 0.19, 25.0),
            danger_soft: oklcha(0.70, 0.19, 25.0, 0.16),
            info: oklch(0.75, 0.12, 235.0),
            info_soft: oklcha(0.75, 0.12, 235.0, 0.15),
            hover: oklcha(1.0, 0.0, 0.0, 0.05),
            scrim: oklcha(0.0, 0.0, 0.0, 0.55),
            log_bg: oklch(0.145, 0.006, 70.0),
        }
    } else {
        Pal {
            dark,
            bg: oklch(0.972, 0.006, 85.0),
            sidebar: oklch(0.955, 0.008, 85.0),
            surface: oklch(1.0, 0.0, 0.0),
            surface_hi: oklch(0.96, 0.008, 85.0),
            border: oklcha(0.0, 0.0, 0.0, 0.1),
            text: oklch(0.24, 0.015, 70.0),
            muted: oklch(0.46, 0.015, 70.0),
            faint: oklch(0.6, 0.012, 70.0),
            accent: oklch(0.72, 0.16, 70.0),
            accent_hover: oklch(0.68, 0.16, 68.0),
            accent_soft: oklcha(0.72, 0.16, 70.0, 0.16),
            on_accent: oklch(0.2, 0.03, 70.0),
            ok: oklch(0.55, 0.15, 150.0),
            ok_soft: oklcha(0.55, 0.15, 150.0, 0.13),
            warn: oklch(0.62, 0.14, 65.0),
            warn_soft: oklcha(0.62, 0.14, 65.0, 0.14),
            danger: oklch(0.55, 0.2, 25.0),
            danger_soft: oklcha(0.55, 0.2, 25.0, 0.12),
            info: oklch(0.52, 0.13, 240.0),
            info_soft: oklcha(0.52, 0.13, 240.0, 0.12),
            hover: oklcha(0.0, 0.0, 0.0, 0.05),
            scrim: oklcha(0.0, 0.0, 0.0, 0.4),
            log_bg: oklch(0.22, 0.01, 70.0),
        }
    }
}
