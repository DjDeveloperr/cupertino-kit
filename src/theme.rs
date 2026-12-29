//! Visual design tokens: Apple-grade dark & light surfaces, WCAG-AA OKLCH accents,
//! Liquid Glass material parameters, typography scale, and Core Animation spring motion.

use rune::tok::{Family, TextStyle};
use rune::{Anim, AnimExt, Color, Curve, Easing, Spring, oklch};
use serde::{Deserialize, Serialize};

const RGB_MASK: u32 = 0x00FF_FFFF;
const WCAG_AA_TEXT: f32 = 4.5;
const WCAG_AA_TARGET: f32 = 4.55;

/// Default Apple-inspired sans-serif fallback stack for Linux.
pub const DEFAULT_SANS: &str = "SF Pro Text, SF Pro Display, Inter, Adwaita Sans, sans-serif";
/// Default tabular monospace fallback stack for passwords and verification codes.
pub const DEFAULT_MONO: &str = "SF Mono, GeistMono Nerd Font, Adwaita Mono, monospace";

/// User-selectable color scheme preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Appearance {
    #[default]
    System,
    Dark,
    Light,
}

impl Appearance {
    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Dark => true,
            Self::Light => false,
        }
    }

    pub fn to_color_scheme(self) -> rune::ColorScheme {
        match self {
            Self::System => rune::ColorScheme::System,
            Self::Dark => rune::ColorScheme::Dark,
            Self::Light => rune::ColorScheme::Light,
        }
    }
}

/// System accent color, with WCAG-AA contrast clamping in OKLCH for custom hex colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Accent {
    #[default]
    Blue,
    Indigo,
    Purple,
    Pink,
    Red,
    Orange,
    Green,
    Teal,
    Custom(u32),
}

impl Accent {
    pub const PRESETS: [(Self, &'static str); 8] = [
        (Self::Blue, "Blue"),
        (Self::Indigo, "Indigo"),
        (Self::Purple, "Purple"),
        (Self::Pink, "Pink"),
        (Self::Red, "Red"),
        (Self::Orange, "Orange"),
        (Self::Green, "Green"),
        (Self::Teal, "Teal"),
    ];

    pub const fn custom(rgb: u32) -> Self {
        Self::Custom(rgb & RGB_MASK)
    }

    /// Returns `(solid_fill, readable_text_accent)` guaranteed legible on dark or light surfaces.
    pub fn colors(self, dark: bool) -> (Color, Color) {
        let (bg, surface) = if dark {
            (Color::srgb(0x000000), Color::srgb(0x141416))
        } else {
            (Color::srgb(0xFFFFFF), Color::srgb(0xF5F5F7))
        };
        self.colors_on(dark, bg, surface)
    }

    pub fn colors_on(self, dark: bool, bg: Color, surface: Color) -> (Color, Color) {
        match self {
            Self::Custom(rgb) => derive_custom_accent(rgb & RGB_MASK, dark, bg, surface),
            preset => {
                let (fill, light_text, dark_text) = match preset {
                    Self::Blue => (if dark { 0x0A84FF } else { 0x007AFF }, 0x005EC4, 0x5AC8FA),
                    Self::Indigo => (if dark { 0x5E5CE6 } else { 0x5856D6 }, 0x4240B8, 0x8F8DF5),
                    Self::Purple => (if dark { 0xBF5AF2 } else { 0xAF52DE }, 0x8934B8, 0xDA8FFF),
                    Self::Pink => (if dark { 0xFF375F } else { 0xFF2D55 }, 0xC4163D, 0xFF7A96),
                    Self::Red => (if dark { 0xFF453A } else { 0xFF3B30 }, 0xC91F16, 0xFF7B73),
                    Self::Orange => (if dark { 0xFF9F0A } else { 0xFF9500 }, 0xAD5A00, 0xFFB340),
                    Self::Green => (if dark { 0x30D158 } else { 0x28CD41 }, 0x187D2E, 0x5DE27E),
                    Self::Teal => (if dark { 0x40C8E0 } else { 0x00A3C4 }, 0x00758F, 0x70D7FF),
                    Self::Custom(_) => unreachable!(),
                };
                let fill = Color::srgb(fill);
                let raw_text = Color::srgb(if dark { dark_text } else { light_text });
                let accent_text = if min_contrast(raw_text, bg, surface) >= WCAG_AA_TEXT {
                    raw_text
                } else {
                    let [l0, c0, h0] = to_oklch(raw_text);
                    clamp_accent_text_oklch(l0, c0, h0, dark, bg, surface)
                };
                (fill, accent_text)
            }
        }
    }
}

/// Resolved Liquid Glass chrome tokens.
#[derive(Clone, Copy, Debug)]
pub struct Glass {
    pub solid: bool,
    /// Translucent tint for docked sidebars & large panels.
    pub panel: Color,
    /// Heavier tint for floating bars, sheets, and toasts.
    pub bar: Color,
    /// Floating circular/pill glass buttons.
    pub button: Color,
    /// Opaque fallback under Reduce Transparency.
    pub opaque: Color,
    /// Specular rim gradient (top -> bottom).
    pub rim_top: Color,
    pub rim_bottom: Color,
    /// Subtle inset top highlight.
    pub sheen: Color,
    /// Contact & ambient shadows.
    pub contact: Color,
    pub ambient: Color,
    /// Backdrop vibrancy lift.
    pub saturate: f32,
    pub brighten: f32,
    /// Selection & hover fills inside glass panes.
    pub sel: Color,
    pub hover: Color,
}

/// Complete surface, border, typography-color, semantic, and glass token set.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub dark: bool,
    pub hair: f32,
    /// Primary content canvas (`#000000` OLED dark / `#FFFFFF` light).
    pub bg: Color,
    /// Elevated inset-grouped card / list surface (`#141416` dark / `#F5F5F7` light).
    pub surface: Color,
    /// Recessed input / secondary pane surface (`#0C0C0E` dark / `#EBEBF0` light).
    pub surface_alt: Color,
    /// Secondary card surface for elevated items inside a card.
    pub surface_elevated: Color,
    /// Neutral selection fill inside sidebars and lists.
    pub sidebar_sel: Color,
    /// Subtle alternating row tint.
    pub row_alt: Color,
    pub hover: Color,
    pub press: Color,
    /// Primary 1-physical-px hairline divider.
    pub sep: Color,
    /// Lighter divider inside inset cards.
    pub sep_subtle: Color,
    /// Primary, secondary, and tertiary text inks.
    pub text: Color,
    pub text2: Color,
    pub text3: Color,
    /// Neutral control background (secondary buttons, off switches).
    pub control: Color,
    /// Active segmented control pill fill.
    pub seg_active: Color,
    /// Unfilled progress / ring track.
    pub track: Color,
    /// Primary accent fill & high-legibility accent text.
    pub accent: Color,
    pub accent_text: Color,
    pub shadow: Color,
    pub shadow_soft: Color,
    /// Semantic Apple HIG system colors.
    pub blue: Color,
    pub indigo: Color,
    pub purple: Color,
    pub teal: Color,
    pub green: Color,
    pub amber: Color,
    pub orange: Color,
    pub red: Color,
    pub glass: Glass,
    pub reduced_motion: bool,
}

impl Theme {
    /// Fine artwork edge, visible against both cover art and the canvas.
    pub fn art_border(self) -> Color {
        if self.dark {
            Color::WHITE.alpha(0.14)
        } else {
            Color::BLACK.alpha(0.09)
        }
    }

    pub fn badge_border(self) -> Color {
        if self.dark {
            Color::WHITE.alpha(0.16)
        } else {
            Color::BLACK.alpha(0.10)
        }
    }

    /// Crisp Apple HIG foreground for filled accent buttons (white on standard
    /// macOS accents like Apple Blue/Red/Green; black on very bright custom fills).
    pub fn on_accent(self) -> Color {
        if self.accent.luminance() > 0.42 {
            Color::BLACK
        } else {
            Color::WHITE
        }
    }

    pub fn surface_card(self) -> Color {
        if self.dark {
            self.surface_elevated
        } else {
            self.surface
        }
    }

    /// Disable translucency for Reduce Transparency or when compositor glass is unavailable.
    pub fn solid_chrome(mut self) -> Self {
        self.glass.solid = true;
        self
    }

    /// Resolves a theme and automatically falls back to solid opaque chrome when
    /// `compositor_glass_active` is false (e.g., headless snapshots or non-libglass desktops).
    pub fn resolve_with_glass(
        dark: bool,
        scale: f32,
        accent: Accent,
        compositor_glass_active: bool,
    ) -> Self {
        let t = Self::resolve(dark, scale, accent);
        if compositor_glass_active {
            t
        } else {
            t.solid_chrome()
        }
    }

    pub fn resolve(dark: bool, scale: f32, accent: Accent) -> Self {
        let (accent_fill, accent_text) = accent.colors(dark);
        let hair = (1.0 / scale.max(1.0)).min(1.0);
        let ink = if dark { Color::WHITE } else { Color::BLACK };
        macro_rules! pick {
            ($d:expr, $l:expr) => {
                if dark { $d } else { $l }
            };
        }
        Self {
            dark,
            hair,
            bg: Color::srgb(pick!(0x000000, 0xFFFFFF)),
            surface: Color::srgb(pick!(0x141416, 0xF5F5F7)),
            surface_alt: Color::srgb(pick!(0x0C0C0E, 0xEBEBF0)),
            surface_elevated: Color::srgb(pick!(0x1C1C1F, 0xFFFFFF)),
            sidebar_sel: ink.alpha(pick!(0.12, 0.085)),
            row_alt: ink.alpha(pick!(0.028, 0.022)),
            hover: ink.alpha(pick!(0.065, 0.045)),
            press: ink.alpha(pick!(0.11, 0.08)),
            sep: ink.alpha(pick!(0.11, 0.095)),
            sep_subtle: ink.alpha(pick!(0.075, 0.065)),
            text: Color::srgb(pick!(0xF5F5F7, 0x1D1D1F)),
            text2: ink.alpha(pick!(0.64, 0.66)),
            text3: ink.alpha(pick!(0.46, 0.48)),
            control: ink.alpha(pick!(0.11, 0.075)),
            seg_active: Color::srgb(pick!(0x262629, 0xFFFFFF)),
            track: ink.alpha(pick!(0.18, 0.14)),
            accent: accent_fill,
            accent_text,
            shadow: Color::BLACK.alpha(pick!(0.44, 0.16)),
            shadow_soft: Color::BLACK.alpha(pick!(0.22, 0.08)),
            blue: Color::srgb(pick!(0x0A84FF, 0x007AFF)),
            indigo: Color::srgb(pick!(0x5E5CE6, 0x5856D6)),
            purple: Color::srgb(pick!(0xBF5AF2, 0xAF52DE)),
            teal: Color::srgb(pick!(0x40C8E0, 0x00A3C4)),
            green: Color::srgb(pick!(0x30D158, 0x248A3D)),
            amber: Color::srgb(pick!(0xFFD60A, 0xB25000)),
            orange: Color::srgb(pick!(0xFF9F0A, 0xD96B00)),
            red: Color::srgb(pick!(0xFF453A, 0xD70015)),
            glass: Glass {
                solid: false,
                panel: Color::srgba(pick!(0x0C0C_0E38, 0xF7F7_F976)),
                bar: Color::srgba(pick!(0x1414_16DC, 0xF9F9_FBE4)),
                button: Color::srgba(pick!(0x1C1C_1E7A, 0xFFFF_FF9C)),
                opaque: Color::srgb(pick!(0x111113, 0xF2F2F7)),
                rim_top: Color::WHITE.alpha(pick!(0.20, 0.94)),
                rim_bottom: ink.alpha(pick!(0.05, 0.10)),
                sheen: Color::WHITE.alpha(pick!(0.09, 0.72)),
                contact: Color::BLACK.alpha(pick!(0.34, 0.12)),
                ambient: Color::BLACK.alpha(pick!(0.36, 0.15)),
                saturate: pick!(1.7, 1.8),
                brighten: pick!(1.06, 1.04),
                sel: ink.alpha(pick!(0.13, 0.08)),
                hover: ink.alpha(pick!(0.075, 0.045)),
            },
            reduced_motion: false,
        }
    }
}

// ── Shell dimensions (logical points) ──────────────────────────────────────

pub const SIDEBAR_MIN_W: f32 = 166.0;
pub const SIDEBAR_MAX_W: f32 = 228.0;
pub const SIDEBAR_OVERLAY_BP: f32 = 740.0;
pub const INSPECTOR_MIN_W: f32 = 240.0;
pub const INSPECTOR_MAX_W: f32 = 320.0;
pub const FLOATING_BAR_H: f32 = 66.0;
pub const FLOATING_BAR_R: f32 = 22.0;

// ── Typography scale (Apple macOS HIG) ───────────────────────────────────────

pub const NAV_ITEM: TextStyle = TextStyle::new(13.5, 510.0).lh(18.0);
pub const CARD_TITLE: TextStyle = TextStyle::new(14.0, 610.0).lh(19.0).tracking(-0.1);
pub const CARD_SUBTITLE: TextStyle = TextStyle::new(12.5, 440.0).lh(17.0);
pub const HERO_TITLE: TextStyle = TextStyle::new(32.0, 730.0).lh(38.0).tracking(-0.6);

pub const LARGE_TITLE: TextStyle = TextStyle::new(26.0, 700.0).lh(32.0).tracking(-0.4);
pub const PAGE_TITLE: TextStyle = TextStyle::new(22.0, 700.0).lh(28.0).tracking(-0.3);
pub const TITLE2: TextStyle = TextStyle::new(18.0, 650.0).lh(24.0).tracking(-0.2);
pub const HEADLINE: TextStyle = TextStyle::new(15.0, 620.0).lh(20.0).tracking(-0.15);
pub const BODY: TextStyle = TextStyle::new(13.5, 420.0).lh(19.0);
pub const BODY_STRONG: TextStyle = TextStyle::new(13.5, 580.0).lh(19.0);
pub const SUBHEAD: TextStyle = TextStyle::new(12.5, 450.0).lh(17.0);
pub const SMALL: TextStyle = TextStyle::new(12.0, 440.0).lh(16.0);
pub const SMALL_STRONG: TextStyle = TextStyle::new(12.0, 600.0).lh(16.0);
pub const CAPTION: TextStyle = TextStyle::new(11.0, 500.0).lh(14.5);
pub const SECTION_LABEL: TextStyle = TextStyle::new(11.0, 640.0).lh(14.0).tracking(0.35);

pub const NUM: TextStyle = TextStyle::new(12.5, 500.0).lh(17.0).features("tnum");
pub const TILE_COUNT: TextStyle = TextStyle::new(21.0, 720.0)
    .lh(24.0)
    .features("tnum")
    .tracking(-0.4);
pub const MONO: TextStyle = TextStyle::new(13.5, 450.0).family(Family::Mono).lh(19.0);
pub const MONO_SMALL: TextStyle = TextStyle::new(12.0, 500.0).family(Family::Mono).lh(16.0);
pub const MONO_CODE: TextStyle = TextStyle::new(22.0, 650.0)
    .family(Family::Mono)
    .lh(26.0)
    .features("tnum")
    .tracking(1.6);
pub const MONO_CODE_LIST: TextStyle = TextStyle::new(15.0, 650.0)
    .family(Family::Mono)
    .lh(19.0)
    .features("tnum")
    .tracking(1.0);

// ── Motion (Core Animation spring curves) ────────────────────────────────────

/// Fast tactile spring for hovers, buttons, and toggles.
pub const SNAP: Spring = Spring::new(0.22, 0.0);
/// Smooth spring for layout shifts, sidebar slides, and inspector transitions.
pub const GLIDE: Spring = Spring::new(0.34, 0.0);
/// Leaving drawers and toasts.
pub const GLIDE_EXIT: Spring = Spring::new(0.24, 0.0);
/// Segmented controls & active indicator slides.
pub const TAB_SLIDE: Spring = Spring::new(0.28, 0.0);
/// Modal sheets and onboarding cards.
pub const SHEET_IN: Spring = Spring::new(0.34, 0.0);
/// Anchored menus and popovers.
pub const POPOVER_IN: Spring = Spring::new(0.22, 0.0);
pub const POPOVER_OUT: Spring = Spring::new(0.18, 0.0);

pub fn quick_fade() -> (Anim, Anim) {
    (
        Curve::tween(0.14, Easing::EASE_OUT).into(),
        Curve::tween(0.11, Easing::EASE_OUT).into(),
    )
}

pub fn page_fade() -> (Anim, Anim) {
    (
        Curve::tween(0.18, Easing::EASE_OUT).delay(0.05),
        Curve::tween(0.10, Easing::EASE_OUT).into(),
    )
}

pub fn color_bits(c: Color) -> [u32; 4] {
    [c.r, c.g, c.b, c.a].map(f32::to_bits)
}

// ── OKLCH WCAG-AA accent helpers ─────────────────────────────────────────────

fn to_oklch(c: Color) -> [f32; 3] {
    let [l, a, b, _] = c.to_oklab();
    let chroma = (a * a + b * b).sqrt();
    let hue = b.atan2(a).to_degrees().rem_euclid(360.0);
    [l, chroma, hue]
}

fn contrast_ratio(fg: Color, bg: Color) -> f32 {
    // Rune stores linear sRGB. Applying the sRGB transfer function again skews contrast.
    let l1 = fg.luminance();
    let l2 = bg.luminance();
    let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

fn min_contrast(fg: Color, bg: Color, surface: Color) -> f32 {
    contrast_ratio(fg, bg).min(contrast_ratio(fg, surface))
}

fn derive_custom_accent(rgb: u32, dark: bool, bg: Color, surface: Color) -> (Color, Color) {
    let base = Color::srgb(rgb);
    let [l0, c0, h0] = to_oklch(base);
    let fill_start = l0.max(if dark { 0.36 } else { 0.26 });
    let candidate = oklch(fill_start, c0, h0);
    let fill = if contrast_ratio(Color::WHITE, candidate) >= WCAG_AA_TEXT {
        candidate
    } else {
        let (mut lo, mut hi) = (0.0f32, fill_start);
        for _ in 0..20 {
            let mid = 0.5 * (lo + hi);
            if contrast_ratio(Color::WHITE, oklch(mid, c0, h0)) >= WCAG_AA_TARGET {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        oklch(lo, c0, h0)
    };
    let text = clamp_accent_text_oklch(l0, c0, h0, dark, bg, surface);
    (fill, text)
}

fn clamp_accent_text_oklch(
    l0: f32,
    c0: f32,
    h0: f32,
    dark: bool,
    bg: Color,
    surface: Color,
) -> Color {
    if dark {
        let start = l0.clamp(0.62, 0.90);
        let cand = oklch(start, c0, h0);
        if min_contrast(cand, bg, surface) >= WCAG_AA_TEXT {
            return cand;
        }
        let (mut lo, mut hi) = (start, 1.0f32);
        for _ in 0..20 {
            let mid = 0.5 * (lo + hi);
            if min_contrast(oklch(mid, c0, h0), bg, surface) >= WCAG_AA_TARGET {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        oklch(hi, c0, h0)
    } else {
        let start = l0.clamp(0.24, 0.62);
        let cand = oklch(start, c0, h0);
        if min_contrast(cand, bg, surface) >= WCAG_AA_TEXT {
            return cand;
        }
        let (mut lo, mut hi) = (0.0f32, start);
        for _ in 0..20 {
            let mid = 0.5 * (lo + hi);
            if min_contrast(oklch(mid, c0, h0), bg, surface) >= WCAG_AA_TARGET {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        oklch(lo, c0, h0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_preset_accents_meet_wcag_aa() {
        for dark in [false, true] {
            let t = Theme::resolve(dark, 1.0, Accent::Blue);
            for (accent, name) in Accent::PRESETS {
                let (_fill, text) = accent.colors_on(dark, t.bg, t.surface);
                let ratio = min_contrast(text, t.bg, t.surface);
                assert!(
                    ratio >= WCAG_AA_TEXT - 0.05,
                    "preset {name} dark={dark} contrast {ratio:.2} < 4.5"
                );
            }
        }
    }

    #[test]
    fn custom_accents_clamp_to_readable_contrast() {
        for rgb in [0xFFFF00, 0x111111, 0x00FFAA, 0xFFFFFF, 0x0A84FF] {
            for dark in [false, true] {
                let t = Theme::resolve(dark, 1.0, Accent::custom(rgb));
                let ratio = min_contrast(t.accent_text, t.bg, t.surface);
                assert!(
                    ratio >= WCAG_AA_TEXT - 0.05,
                    "custom #{rgb:06x} dark={dark} contrast {ratio:.2} < 4.5"
                );
            }
        }
    }

    #[test]
    fn resolve_with_glass_sets_solid_when_unavailable() {
        let solid = Theme::resolve_with_glass(true, 1.0, Accent::Blue, false);
        let glass = Theme::resolve_with_glass(true, 1.0, Accent::Blue, true);
        assert!(solid.glass.solid);
        assert!(!glass.glass.solid);
    }

    #[test]
    fn contrast_uses_linear_rune_channels_once() {
        let ratio = contrast_ratio(Color::srgb(0x808080), Color::WHITE);
        assert!((ratio - 3.94944).abs() < 0.001);
        assert_eq!(Theme::resolve(true, 1., Accent::Blue).on_accent(), Color::WHITE);
        assert_eq!(Theme::resolve(false, 1., Accent::Blue).on_accent(), Color::WHITE);
        let mut bright = Theme::resolve(true, 1., Accent::Blue);
        bright.accent = Color::srgb(0xffff00);
        assert_eq!(bright.on_accent(), Color::BLACK);
    }

    #[test]
    fn artwork_and_accent_tokens_work_in_both_appearances() {
        for dark in [true, false] {
            for accent in Accent::PRESETS
                .map(|(a, _)| a)
                .into_iter()
                .chain([Accent::custom(0x777777), Accent::custom(0xffff00)])
            {
                let t = Theme::resolve(dark, 2., accent);
                assert!(contrast_ratio(t.on_accent(), t.accent) >= 2.5);
                assert!(contrast_ratio(t.text, t.surface_card()) >= WCAG_AA_TEXT);
                assert_eq!(t.surface_card().a, 1.);
                for c in [t.art_border(), t.badge_border()] {
                    assert!(c.a > 0. && c.a < 0.25);
                }
            }
        }
    }
}
