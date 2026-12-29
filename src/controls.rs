//! Reusable Apple-native controls for Rune: inset grouped cards, sidebar category tiles,
//! live vector 2FA countdown rings, search & secret fields, sliding switches, monogram avatars,
//! buttons, badges, floating glass toasts, modal sheets, and empty states.

use std::{f32::consts::TAU, sync::LazyLock};

use rune::edit::SecretInput;
use rune::tok::TextStyle;
use rune::{
    Color, Cursor, Curve, Easing, El, Icon, IntoTextStr, LineCap, Pixels, Shadow, Shape,
    SurfaceFit, TextEdit, Transition, canvas, col, el, icon, row, secret_input, text, text_input,
};

use crate::glass::{Tint, glass};
use crate::icons;
use crate::theme::{self, Theme};

// ── Layout & Text Helpers ────────────────────────────────────────────────────

pub trait ChildOpt {
    fn child_opt(self, c: Option<El>) -> El;
}

impl ChildOpt for El {
    fn child_opt(self, c: Option<El>) -> El {
        match c {
            Some(c) => self.child(c),
            None => self,
        }
    }
}

pub fn pin_fill(e: El) -> El {
    e.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
}

pub fn flex_col() -> El {
    col().grow(1.0).shrink().min_w(0.0)
}

pub fn flex_row() -> El {
    row().grow(1.0).shrink().min_w(0.0)
}

pub fn spacer() -> El {
    el().grow(1.0).shrink()
}

pub fn label(s: impl IntoTextStr, font: TextStyle, color: Color) -> El {
    text(s).font(font).color(color)
}

pub fn label_trunc(s: impl IntoTextStr, font: TextStyle, color: Color) -> El {
    text(s).font(font).color(color).w_full().truncate()
}

pub fn label_wrap(s: impl IntoTextStr, font: TextStyle, color: Color) -> El {
    text(s).font(font).color(color).w_full().wrap()
}

pub fn ic(i: &'static Icon, size: f32, color: Color) -> El {
    icon(i, size).color(color)
}

pub fn divider(t: Theme) -> El {
    el().w_full().h(t.hair).fill(t.sep)
}

pub fn divider_subtle(t: Theme) -> El {
    el().w_full().h(t.hair).fill(t.sep_subtle)
}

pub fn inset_divider(indent: f32, t: Theme) -> El {
    el().w_full()
        .pl(indent)
        .child(el().w_full().h(t.hair).fill(t.sep_subtle))
}

pub fn v_sep(h: f32, color: Color, t: Theme) -> El {
    el().w(t.hair).h(h).fill(color).a11y_hidden()
}

// ── Buttons & Badges ─────────────────────────────────────────────────────────

pub const TOOLBAR_H: f32 = 32.0;
pub const TOOLBAR_R: f32 = 8.0;

pub fn button_box(key: &str, w: f32, h: f32, r: f32, title: &str) -> El {
    el().key(key)
        .size(w, h)
        .radius(r)
        .continuous_corners()
        .center()
        .role("button")
        .label(title)
        .focusable(true)
        .cursor(Cursor::Pointer)
}

pub fn icon_btn(key: &str, i: &'static Icon, size: f32, color: Color, title: &str, t: Theme) -> El {
    let b = (size + 14.0).max(28.0);
    button_box(key, b, b, 7.0, title)
        .hover(t.hover)
        .press(t.press)
        .press_scale(0.94)
        .motion(theme::SNAP)
        .child(ic(i, size, color))
}

#[allow(clippy::too_many_arguments)]
fn pill_btn(
    key: &str,
    i: Option<&'static Icon>,
    title: &str,
    h: f32,
    px: f32,
    fill: Color,
    ink: Color,
    hover: Color,
    press: Color,
    border: Option<(f32, Color)>,
) -> El {
    let mut r = row()
        .key(key)
        .h(h)
        .px(px)
        .gap(7.0)
        .center_y()
        .justify_center()
        .radius(8.0)
        .continuous_corners()
        .fill(fill)
        .role("button")
        .label(title)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .hover(hover)
        .press(press)
        .press_scale(0.97)
        .motion(theme::SNAP);
    if let Some((bw, bc)) = border {
        r = r.border(bw, bc);
    }
    r.child_opt(i.map(|i| ic(i, 14.0, ink)))
        .child(label(title, theme::BODY_STRONG, ink))
}

pub fn accent_btn(key: &str, i: Option<&'static Icon>, title: &str, t: Theme) -> El {
    pill_btn(
        key,
        i,
        title,
        34.0,
        18.0,
        t.accent,
        t.on_accent(),
        Color::WHITE.alpha(0.12),
        Color::BLACK.alpha(0.12),
        None,
    )
}

pub fn secondary_btn(key: &str, i: Option<&'static Icon>, title: &str, t: Theme) -> El {
    pill_btn(
        key,
        i,
        title,
        34.0,
        15.0,
        t.control,
        t.text,
        t.hover,
        t.press,
        Some((t.hair, t.sep)),
    )
}

pub fn destructive_btn(key: &str, i: Option<&'static Icon>, title: &str, t: Theme) -> El {
    pill_btn(
        key,
        i,
        title,
        34.0,
        15.0,
        t.red.alpha(if t.dark { 0.18 } else { 0.12 }),
        t.red,
        t.red.alpha(if t.dark { 0.26 } else { 0.18 }),
        t.red.alpha(0.32),
        Some((t.hair, t.red.alpha(0.30))),
    )
}

/// Compact 32 pt macOS toolbar action button.
pub fn toolbar_btn(key: &str, i: Option<&'static Icon>, title: &str, t: Theme) -> El {
    row()
        .key(key)
        .h(TOOLBAR_H)
        .px(11.0)
        .gap(6.0)
        .center_y()
        .justify_center()
        .radius(TOOLBAR_R)
        .continuous_corners()
        .fill(t.surface)
        .border(t.hair, t.sep)
        .role("button")
        .label(title)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .hover(t.hover)
        .press(t.press)
        .press_scale(0.98)
        .motion(theme::SNAP)
        .child_opt(i.map(|i| ic(i, 13.0, t.text2)))
        .child(label(title, theme::SMALL_STRONG, t.text))
}

/// Small subtle pill badge (e.g. "Passkey", "2FA", "Hardware TPM").
pub fn pill_badge(text_str: impl IntoTextStr, tint: Color, bg_alpha: f32) -> El {
    row()
        .h(20.0)
        .px(7.5)
        .center_y()
        .radius(10.0)
        .fill(tint.alpha(bg_alpha))
        .child(label(text_str, theme::CAPTION, tint))
}

// ── Inputs & Switches ────────────────────────────────────────────────────────

/// Recessed macOS search pill with magnifying glass icon and optional clear button.
#[allow(clippy::too_many_arguments)]
pub fn search_field<S: 'static>(
    key: &str,
    input_key: &str,
    clear_key: &str,
    placeholder: &str,
    edit: &TextEdit,
    on_edit: impl Fn(&mut S) -> &mut TextEdit + 'static,
    on_clear: impl Fn(&mut S) + 'static,
    t: Theme,
) -> El {
    let has_text = !edit.text.trim().is_empty();
    let input = text_input(edit, theme::BODY)
        .key(input_key)
        .label(placeholder)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .single_line()
        .placeholder(placeholder, t.text3)
        .color(t.text)
        .on_edit(on_edit);

    let clear = has_text.then(|| {
        button_box(clear_key, 18.0, 18.0, 9.0, "Clear search")
            .fill(t.text3.alpha(0.24))
            .hover(t.text3.alpha(0.38))
            .press_scale(0.92)
            .motion(theme::SNAP)
            .on_press(on_clear)
            .child(ic(&icons::CLOSE, 9.5, t.text))
    });

    row()
        .key(key)
        .w_full()
        .h(32.0)
        .px(10.0)
        .gap(7.0)
        .center_y()
        .radius(9.0)
        .continuous_corners()
        .fill(if t.dark {
            Color::WHITE.alpha(0.08)
        } else {
            Color::BLACK.alpha(0.055)
        })
        .border(t.hair, t.sep_subtle)
        .child(ic(&icons::SEARCH, 13.5, t.text3))
        .child(input)
        .child_opt(clear)
}

/// Recessed rounded single-line Apple text field with top caption label.
#[allow(clippy::too_many_arguments)]
pub fn labeled_text_field<S: 'static>(
    key: &str,
    input_key: &str,
    field_label: &str,
    placeholder: &str,
    edit: &TextEdit,
    on_edit: impl Fn(&mut S) -> &mut TextEdit + 'static,
    on_submit: Option<impl Fn(&mut S, &mut rune::Tx) + 'static>,
    t: Theme,
) -> El {
    let mut input = text_input(edit, theme::BODY)
        .key(input_key)
        .label(field_label)
        .w_full()
        .single_line()
        .placeholder(placeholder, t.text3)
        .color(t.text)
        .on_edit(on_edit);
    if let Some(sub) = on_submit {
        input = input.on_submit(sub);
    }
    col()
        .key(key)
        .w_full()
        .gap(6.0)
        .child(label(field_label, theme::SMALL_STRONG, t.text2))
        .child(
            row()
                .w_full()
                .h(38.0)
                .px(12.0)
                .center_y()
                .radius(10.0)
                .continuous_corners()
                .fill(t.surface_alt)
                .border(t.hair, t.sep)
                .child(input),
        )
}

/// Recessed rounded single-line Apple secret/password field backed by Rune's `SecretInput`.
#[allow(clippy::too_many_arguments)]
pub fn labeled_secret_field<S: 'static>(
    key: &str,
    input_key: &str,
    field_label: &str,
    placeholder: &str,
    secret: &SecretInput,
    on_edit: impl Fn(&mut S) -> &mut SecretInput + 'static,
    on_submit: Option<impl Fn(&mut S, &mut rune::Tx) + 'static>,
    t: Theme,
) -> El {
    let mut input = secret_input(secret, theme::BODY)
        .key(input_key)
        .label(field_label)
        .w_full()
        .placeholder(placeholder, t.text3)
        .color(t.text)
        .on_secret_edit(on_edit);
    if let Some(sub) = on_submit {
        input = input.on_submit(sub);
    }
    col()
        .key(key)
        .w_full()
        .gap(6.0)
        .child(label(field_label, theme::SMALL_STRONG, t.text2))
        .child(
            row()
                .w_full()
                .h(38.0)
                .px(12.0)
                .center_y()
                .radius(10.0)
                .continuous_corners()
                .fill(t.surface_alt)
                .border(t.hair, t.sep)
                .child(input),
        )
}

/// Authentic macOS sliding pill toggle switch.
pub fn switch_control(key: &str, on: bool, a11y_label: &str, t: Theme) -> El {
    let track_w = 38.0;
    let track_h = 22.0;
    let knob = 18.0;
    let pad = 2.0;
    let knob_x = if on { track_w - knob - pad } else { pad };
    el().key(key)
        .size(track_w, track_h)
        .radius(track_h * 0.5)
        .fill(if on { t.accent } else { t.control })
        .border(t.hair, if on { t.accent } else { t.sep })
        .role("switch")
        .label(a11y_label)
        .checked(on)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .motion(theme::SNAP)
        .child(
            el().key(format!("{key}-knob"))
                .pin(Some(knob_x), Some(pad), None, None)
                .size(knob, knob)
                .radius(knob * 0.5)
                .fill(Color::WHITE)
                .motion(theme::SNAP),
        )
}

// ── macOS Passwords Category Tile & Inset Grouped Cards ──────────────────────

/// Authentic Apple Passwords / Reminders 2-column sidebar category tile:
/// colored circular SF-symbol badge at top-left, bold tabular count at top-right,
/// and crisp category title below.
#[allow(clippy::too_many_arguments)]
pub fn category_tile(
    key: &str,
    sym: &'static Icon,
    badge_color: Color,
    title: &str,
    count: usize,
    active: bool,
    t: Theme,
) -> El {
    let fill = if active {
        badge_color
    } else if t.dark {
        Color::WHITE.alpha(0.085)
    } else {
        Color::WHITE.alpha(0.72)
    };
    let hover = if active {
        badge_color
    } else if t.dark {
        Color::WHITE.alpha(0.13)
    } else {
        Color::WHITE.alpha(0.92)
    };
    let border_color = if active {
        Color::WHITE.alpha(0.24)
    } else {
        t.sep_subtle
    };
    let circle_fill = if active { Color::WHITE } else { badge_color };
    let icon_color = if active { badge_color } else { Color::WHITE };
    let title_color = if active { Color::WHITE } else { t.text2 };
    let count_color = if active { Color::WHITE } else { t.text };

    col()
        .key(key)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(72.0)
        .px(11.0)
        .py(9.0)
        .justify_between()
        .radius(12.0)
        .continuous_corners()
        .fill(fill)
        .border(t.hair, border_color)
        .role("tab")
        .label(format!("{title}, {count}"))
        .a11y_selected(active)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .hover(hover)
        .press_scale(0.97)
        .motion(theme::SNAP)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    el().size(28.0, 28.0)
                        .radius(14.0)
                        .center()
                        .fill(circle_fill)
                        .child(ic(sym, 14.5, icon_color)),
                )
                .child(label(count.to_string(), theme::TILE_COUNT, count_color)),
        )
        .child(label_trunc(title, theme::SMALL_STRONG, title_color))
}

/// Apple macOS Settings / Passwords inset-grouped card container.
/// Automatically inserts subtle hairline dividers between child rows.
pub fn inset_group(
    key: &str,
    header: Option<&str>,
    footer: Option<&str>,
    rows: Vec<El>,
    t: Theme,
) -> El {
    let mut card = col()
        .w_full()
        .radius(12.0)
        .continuous_corners()
        .fill(t.surface)
        .border(t.hair, t.sep)
        .clip_rounded(12.0);
    let total = rows.len();
    for (idx, r) in rows.into_iter().enumerate() {
        card = card.child(r);
        if idx + 1 < total {
            card = card.child(inset_divider(16.0, t));
        }
    }
    col()
        .key(key)
        .w_full()
        .gap(7.0)
        .child_opt(header.map(|h| {
            el().px(4.0)
                .child(label(h.to_uppercase(), theme::SECTION_LABEL, t.text3))
        }))
        .child(card)
        .child_opt(footer.map(|f| el().px(4.0).child(label_wrap(f, theme::CAPTION, t.text3))))
}

/// Standard two-column detail row inside an [`inset_group`] with a left label, primary value,
/// and optional trailing action widget(s).
pub fn inset_row(key: &str, row_label: &str, value_el: El, trailing: Option<El>, t: Theme) -> El {
    row()
        .key(key)
        .w_full()
        .min_h(46.0)
        .px(16.0)
        .py(10.0)
        .gap(12.0)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(label(row_label, theme::CAPTION, t.text3))
                .child(value_el),
        )
        .child_opt(trailing)
}

// ── Live 2FA Radial Countdown Ring (GPU Vector Canvas) ───────────────────────

const SEGMENTS: usize = 48;
static UNIT_CIRCLE: LazyLock<[[f32; 2]; SEGMENTS + 1]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let (sin, cos) = (TAU * (i % SEGMENTS) as f32 / SEGMENTS as f32).sin_cos();
        [sin, -cos]
    })
});

fn ring_points(center: f32, radius: f32, fraction: f32) -> Vec<[f32; 2]> {
    let steps = fraction * SEGMENTS as f32;
    let end = steps.ceil() as usize;
    let mut points = Vec::with_capacity(end + 1);
    for &[x, y] in &UNIT_CIRCLE[..=end] {
        points.push([center + x * radius, center + y * radius]);
    }
    // Preserve sub-segment precision without trigonometry on the hot path.
    if steps.fract() != 0. {
        let [a, b] = [points[end - 1], points[end]];
        points[end] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * steps.fract());
    }
    points
}

/// Smooth Apple-style circular radial countdown timer for 2FA TOTP verification codes.
/// Draws a crisp track circle and a clockwise arc sweeping from 12 o'clock, automatically
/// shifting to amber/red when `remaining_secs <= 5.0`.
pub fn countdown_ring(
    remaining_secs: f32,
    period_secs: f32,
    size: f32,
    stroke_width: f32,
    t: Theme,
) -> El {
    let period = period_secs.max(1.0);
    let ratio = remaining_secs / period;
    let frac = if ratio.is_nan() {
        0.0
    } else {
        ratio.clamp(0.0, 1.0)
    };
    let active_color = if remaining_secs <= 5.0 {
        t.red
    } else if remaining_secs <= 10.0 {
        t.orange
    } else {
        t.accent
    };

    let center = size * 0.5;
    let radius = ((size - stroke_width - 1.) * 0.5).max(0.);
    let text_color = if remaining_secs <= 5. { t.red } else { t.text2 };
    let seconds = remaining_secs.ceil().max(0.) as u32;
    // Rune retains the canvas and label across unrelated view rebuilds.
    let digest = rune::memo::digest(&(
        "cupertino.countdown",
        size.to_bits(),
        stroke_width.to_bits(),
        frac.to_bits(),
        seconds,
        [t.track, active_color, text_color].map(theme::color_bits),
    ));
    rune::memo::cached(digest, || {
        let shape = Shape::with_capacity(1).stroke_with(
            ring_points(center, radius, frac),
            false,
            stroke_width,
            LineCap::Round,
            active_color,
        );
        let track_size = radius * 2. + stroke_width;
        el().size(size, size)
            .center()
            .child(
                el().size(track_size, track_size)
                    .radius(track_size / 2.)
                    .border(stroke_width, t.track),
            )
            .child(pin_fill(canvas(shape).size(size, size)))
            .child_opt((size >= 26.).then(|| {
                pin_fill(el()).center().child(label(
                    seconds.to_string(),
                    TextStyle::new((size * 0.34).clamp(9., 12.), 650.).features("tnum"),
                    text_color,
                ))
            }))
    })
}

// ── Deterministic Monogram Avatar ────────────────────────────────────────────

const AVATAR_PALETTE: [u32; 8] = [
    0x0A84FF, // Blue
    0x5E5CE6, // Indigo
    0xBF5AF2, // Purple
    0xFF375F, // Pink
    0xFF9F0A, // Orange
    0x30D158, // Green
    0x40C8E0, // Teal
    0x64D2FF, // Sky
];

/// How a website favicon or app icon should be framed inside a rounded tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IconBackdrop {
    /// Icon already fills its square canvas opaquely (e.g. Netflix, Stripe, AWS) — render
    /// full-bleed clipped to continuous rounded corners.
    FullBleed,
    /// Icon has transparent margins and dark foreground ink (e.g. GitHub, Apple, Linear) —
    /// render on a crisp pearl-white rounded plate with subtle inset padding so it stays
    /// legible in Dark Mode.
    LightPlate,
    /// Icon has transparent margins with bright/colored ink — render on a subtle neutral
    /// rounded plate with inset padding.
    #[default]
    NeutralPlate,
}

/// Inspects an RGBA bitmap once on decode to pick the cleanest Apple-style framing plate.
pub fn classify_icon_backdrop(width: u32, height: u32, rgba: &[u8]) -> IconBackdrop {
    if width == 0 || height == 0 || rgba.len() < (width as usize * height as usize * 4) {
        return IconBackdrop::NeutralPlate;
    }
    let w = width as usize;
    let h = height as usize;
    let stride = ((w.max(h)) / 24).max(1);

    let mut edge_total = 0u32;
    let mut edge_opaque = 0u32;
    let mut opaque_total = 0u32;
    let mut dark_opaque = 0u32;
    let mut lum_sum = 0.0f64;

    for y in (0..h).step_by(stride) {
        for x in (0..w).step_by(stride) {
            let idx = (y * w + x) * 4;
            let r = rgba[idx] as f64;
            let g = rgba[idx + 1] as f64;
            let b = rgba[idx + 2] as f64;
            let a = rgba[idx + 3];

            let is_edge = x < stride || y < stride || x + stride >= w || y + stride >= h;
            if is_edge {
                edge_total += 1;
                if a >= 235 {
                    edge_opaque += 1;
                }
            }
            if a >= 64 {
                opaque_total += 1;
                let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                lum_sum += lum;
                if lum < 92.0 {
                    dark_opaque += 1;
                }
            }
        }
    }

    if edge_total > 0 && (edge_opaque as f32 / edge_total as f32) >= 0.86 {
        return IconBackdrop::FullBleed;
    }
    if opaque_total == 0 {
        return IconBackdrop::NeutralPlate;
    }
    let avg_lum = lum_sum / opaque_total as f64;
    let dark_ratio = dark_opaque as f32 / opaque_total as f32;
    if avg_lum < 115.0 || dark_ratio >= 0.55 {
        IconBackdrop::LightPlate
    } else {
        IconBackdrop::NeutralPlate
    }
}

/// Renders a website favicon inside an Apple-style continuous rounded-square tile with
/// automatic contrast-aware backing plate, falling back cleanly to [`monogram_avatar`] when
/// no favicon is available yet.
pub fn site_avatar(
    pixels: Option<&Pixels>,
    backdrop: IconBackdrop,
    fallback_name: &str,
    size: f32,
    radius: f32,
    selected: bool,
    t: Theme,
) -> El {
    let Some(px) = pixels else {
        if !selected {
            return monogram_avatar(fallback_name, size, radius, t);
        }
        let ch = fallback_name
            .trim()
            .chars()
            .find(|c| c.is_alphanumeric())
            .map(|c| c.to_ascii_uppercase())
            .unwrap_or('?');
        return el()
            .size(size, size)
            .radius(radius)
            .continuous_corners()
            .center()
            .fill(Color::WHITE.alpha(0.22))
            .border(t.hair, Color::WHITE.alpha(0.18))
            .child(label(
                ch.to_string(),
                TextStyle::new(size * 0.44, 600.0),
                Color::WHITE,
            ));
    };

    match backdrop {
        IconBackdrop::FullBleed => {
            let rim = if selected {
                Color::WHITE.alpha(0.32)
            } else if t.dark {
                Color::WHITE.alpha(0.12)
            } else {
                Color::BLACK.alpha(0.08)
            };
            el().size(size, size)
                .radius(radius)
                .continuous_corners()
                .clip_rounded(radius)
                .border(t.hair, rim)
                .pixels_fit(px, SurfaceFit::Fill)
        }
        IconBackdrop::LightPlate => {
            let inset = (size * 0.14).round().clamp(4.0, 8.0);
            let inner = (size - inset * 2.0).max(12.0);
            let rim = if selected {
                Color::WHITE.alpha(0.42)
            } else if t.dark {
                Color::WHITE.alpha(0.18)
            } else {
                Color::BLACK.alpha(0.08)
            };
            el().size(size, size)
                .radius(radius)
                .continuous_corners()
                .center()
                .fill(Color::srgb(0xF5F5F7))
                .border(t.hair, rim)
                .child(
                    el().size(inner, inner)
                        .radius((radius - 2.5).max(3.0))
                        .pixels_fit(px, SurfaceFit::Fit),
                )
        }
        IconBackdrop::NeutralPlate => {
            let inset = (size * 0.14).round().clamp(4.0, 8.0);
            let inner = (size - inset * 2.0).max(12.0);
            let bg = if selected {
                Color::WHITE.alpha(0.22)
            } else if t.dark {
                Color::srgb(0x26262A)
            } else {
                Color::WHITE
            };
            let rim = if selected {
                Color::WHITE.alpha(0.26)
            } else if t.dark {
                Color::WHITE.alpha(0.10)
            } else {
                Color::BLACK.alpha(0.08)
            };
            el().size(size, size)
                .radius(radius)
                .continuous_corners()
                .center()
                .fill(bg)
                .border(t.hair, rim)
                .child(
                    el().size(inner, inner)
                        .radius((radius - 2.5).max(3.0))
                        .pixels_fit(px, SurfaceFit::Fit),
                )
        }
    }
}

/// Crisp Apple-style rounded-square monogram tile derived deterministically from a domain or name.
pub fn monogram_avatar(name: &str, size: f32, radius: f32, t: Theme) -> El {
    let cleaned = name
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.");
    let ch = cleaned
        .chars()
        .find(|c| c.is_alphanumeric())
        .unwrap_or('?')
        .to_ascii_uppercase();
    let hash = cleaned
        .bytes()
        .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    let base = Color::srgb(AVATAR_PALETTE[(hash as usize) % AVATAR_PALETTE.len()]);
    let bg = if t.dark {
        base.alpha(0.24)
    } else {
        base.alpha(0.15)
    };
    let fg = if t.dark {
        base.mix(Color::WHITE, 0.32)
    } else {
        base.mix(Color::BLACK, 0.12)
    };
    el().size(size, size)
        .radius(radius)
        .continuous_corners()
        .center()
        .fill(bg)
        .border(t.hair, base.alpha(if t.dark { 0.36 } else { 0.24 }))
        .child(label(
            ch.to_string(),
            TextStyle::new(size * 0.46, 680.0),
            fg,
        ))
}

// ── Toasts, Empty States & Modal Sheets ──────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Info,
    Error,
}

/// Floating Liquid Glass confirmation toast pill ("Copied Password", "Synced 517 items").
pub fn toast_capsule(message: &str, kind: ToastKind, t: Theme) -> El {
    let (sym, color) = match kind {
        ToastKind::Success => (&icons::CHECK, t.green),
        ToastKind::Info => (&icons::INFO, t.accent_text),
        ToastKind::Error => (&icons::ALERT, t.red),
    };
    let inner = row()
        .h(38.0)
        .px(15.0)
        .gap(8.0)
        .center_y()
        .role("status")
        .label(message)
        .child(ic(sym, 14.5, color))
        .child(label(message, theme::SMALL_STRONG, t.text));

    let rise = Transition::offset(0.0, 10.0).combined(Transition::opacity());
    let (fade_in, fade_out) = theme::quick_fade();
    glass(inner, 19.0, Tint::Bar, t)
        .transition(rise)
        .transition_motion(theme::GLIDE, theme::GLIDE_EXIT)
        .transition_opacity_motion(fade_in, fade_out)
}

/// Centered Apple empty-state placeholder with large muted glyph, headline, and subtitle.
pub fn empty_state(
    sym: &'static Icon,
    title: &str,
    subtitle: &str,
    action: Option<El>,
    t: Theme,
) -> El {
    col()
        .grow(1.0)
        .w_full()
        .h_full()
        .center()
        .px(32.0)
        .gap(10.0)
        .child(
            el().size(56.0, 56.0)
                .radius(16.0)
                .continuous_corners()
                .center()
                .fill(t.control)
                .child(ic(sym, 26.0, t.text3)),
        )
        .child(label(title, theme::HEADLINE, t.text))
        .child(label_wrap(subtitle, theme::BODY, t.text2).max_w(320.0))
        .child_opt(action.map(|a| el().pt(6.0).child(a)))
}

fn modal_card_surface(width: f32, content: El, t: Theme) -> El {
    let g = t.glass;
    let fill = if g.solid {
        if t.dark {
            Color::srgb(0x18181B)
        } else {
            Color::srgb(0xFBFBFD)
        }
    } else if t.dark {
        Color::srgba(0x1818_1BF5)
    } else {
        Color::srgba(0xFBFB_FDF7)
    };

    col()
        .w(width)
        .px(24.0)
        .py(24.0)
        .gap(16.0)
        .child(content)
        .radius(16.0)
        .continuous_corners()
        .box_shadow(Shadow::core_animation(0.0, 0.5, 1.0, g.contact))
        .box_shadow(Shadow::core_animation(0.0, 12.0, 28.0, g.ambient))
        .box_shadow(Shadow {
            x: 0.0,
            y: 1.0,
            blur: 1.0,
            spread: 0.0,
            color: g.sheen,
            inset: true,
        })
        .border_gradient(1.0, g.rim_top, g.rim_bottom)
        .fill(fill)
        .transition(Transition::scale(0.97))
        .transition_motion(
            Curve::tween(0.14, Easing::EASE_OUT),
            Curve::tween(0.10, Easing::EASE_OUT),
        )
}

/// Centered Apple sheet over a dimmed backdrop.
/// Uses a dense frosted sheet surface without an on-demand GPU backdrop-blur pass so
/// modals open immediately at full legibility with zero shader-compile stall.
pub fn modal_sheet(key: &str, width: f32, content: El, t: Theme) -> El {
    let card = modal_card_surface(width, content, t);

    pin_fill(el().key(key))
        .fill(Color::BLACK.alpha(if t.dark { 0.58 } else { 0.32 }))
        .center()
        .child(card)
        .raise()
}

/// Centered Apple modal sheet with full Rune modal isolation: blocks all background hover,
/// pointer, scroll, and keyboard input while open, and invokes `on_dismiss` on backdrop click
/// or `Escape`.
pub fn modal_sheet_dismiss<S: 'static>(
    key: &str,
    width: f32,
    content: El,
    t: Theme,
    on_dismiss: impl Fn(&mut S) + 'static,
) -> El {
    let card = modal_card_surface(width, content, t).modal::<S>(true, on_dismiss);

    pin_fill(el().key(key))
        .fill(Color::BLACK.alpha(if t.dark { 0.58 } else { 0.32 }))
        .center()
        .child(card)
        .raise()
}

// ── Collection and status controls ───────────────────────────────────────

/// Elevated, inset artwork or service tile. Content controls its own padding.
pub fn apple_card(content: El, t: Theme) -> El {
    col()
        .w_full()
        .radius(15.)
        .continuous_corners()
        .clip_rounded(15.)
        .fill(t.surface_card())
        .border(t.hair, t.art_border())
        .child(content)
}

pub fn kv_row(title: &str, value: El, t: Theme) -> El {
    row()
        .w_full()
        .min_h(38.)
        .px(14.)
        .gap(12.)
        .center_y()
        .child(flex_col().child(label_trunc(title, theme::BODY, t.text2)))
        .child(value)
}

pub fn two_line_row(
    leading: Option<El>,
    title: &str,
    subtitle: &str,
    trailing: Option<El>,
    t: Theme,
) -> El {
    row()
        .w_full()
        .px(14.)
        .py(10.)
        .gap(11.)
        .center_y()
        .child_opt(leading)
        .child(
            flex_col()
                .gap(2.)
                .child(label_trunc(title, theme::CARD_TITLE, t.text))
                .child(label_trunc(subtitle, theme::CARD_SUBTITLE, t.text2)),
        )
        .child_opt(trailing)
}

pub fn status_badge(title: &str, color: Color, t: Theme) -> El {
    row()
        .h(21.)
        .px(8.)
        .gap(5.)
        .center_y()
        .radius(10.5)
        .fill(color.alpha(0.11))
        .border(t.hair, t.badge_border())
        .child(el().size(6., 6.).radius(3.).fill(color))
        .child(label(title, theme::CAPTION, t.text))
}

pub fn progress_bar(fraction: f32, color: Color, t: Theme) -> El {
    let f = if fraction.is_nan() {
        0.
    } else {
        fraction.clamp(0., 1.)
    };
    row()
        .w_full()
        .h(6.)
        .radius(3.)
        .fill(t.track)
        .role("progressbar")
        .range_value(f.into(), 0., 1.)
        .child_opt((f > 0.).then(|| el().w_frac(f).h_full().radius(3.).fill(color)))
}

/// A synchronized low-rate luminance pulse. Static placeholders have no cycle or timer.
pub fn skeleton_rect(
    width: f32,
    height: f32,
    radius: f32,
    activity: crate::WindowActivity,
    t: Theme,
) -> El {
    let tile = el()
        .size(width, height)
        .radius(radius)
        .continuous_corners()
        .fill(t.control)
        .a11y_hidden();
    if crate::MotionPolicy::new(activity, t.reduced_motion).allows_ambient_loop() {
        tile.cycle(rune::Cycle {
            period: 1.8,
            phase: 0.,
            stops: &[(0., 0.6), (0.5, 1.), (1., 0.6)],
            still: 1.,
            fps: 12.,
        })
    } else {
        tile
    }
}

pub fn inline_error(message: &str, retry: Option<El>, t: Theme) -> El {
    row()
        .w_full()
        .radius(10.)
        .fill(t.red.alpha(0.09))
        .px(12.)
        .py(10.)
        .gap(8.)
        .center_y()
        .role("alert")
        .label(message)
        .child(ic(&icons::ALERT, 16., t.red))
        .child(flex_col().child(label_wrap(message, theme::BODY, t.text)))
        .child_opt(retry)
}

pub fn sync_status_pill(message: &str, color: Color, t: Theme) -> El {
    row()
        .h(26.)
        .px(10.)
        .gap(6.)
        .radius(13.)
        .center_y()
        .fill(t.surface_card())
        .border(t.hair, t.badge_border())
        .role("status")
        .label(message)
        .child(ic(&icons::SYNC, 13., color))
        .child(label(message, theme::SMALL, t.text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_ring_sweeps_clockwise_and_interpolates() {
        let pts = ring_points(12., 10., 1.);
        assert_eq!(pts[0], [12., 2.]);
        assert_eq!(pts.first(), pts.last());
        assert!((pts[SEGMENTS / 4][0] - 22.).abs() < 0.001);
        let arc = ring_points(12., 10., 0.5 / SEGMENTS as f32);
        assert_eq!(arc.len(), 2);
        assert_eq!(arc[1][0], (pts[0][0] + pts[1][0]) * 0.5);
        let t = Theme::resolve(true, 1., theme::Accent::Blue);
        for secs in [-1., 0., 0.2, 5., 10., 30., 45., f32::NAN] {
            let _ = countdown_ring(secs, 30., 28., 2.5, t);
        }
    }

    #[test]
    fn static_skeleton_does_not_schedule_frames() {
        use crate::WindowActivity::*;
        use rune::{Cx, Env, Runtime};
        let view = |(activity, reduced): &(crate::WindowActivity, bool), _: &mut Cx<_>| {
            let mut t = Theme::resolve(true, 1., theme::Accent::Blue);
            t.reduced_motion = *reduced;
            skeleton_rect(110., 14., 5., *activity, t)
        };
        for state in [
            (Focused, true),
            (Unfocused, false),
            (Hidden, false),
            (Sleeping, false),
        ] {
            let mut rt = Runtime::new(state, view, (200., 50.), Env::new(true, 1.));
            rt.frame(0.);
            rt.frame(1.);
            assert!(!rt.animating());
            assert_eq!(rt.next_wake(), None);
        }
    }
}
