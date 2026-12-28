//! Liquid Glass chrome primitives and automatic Hyprland `libglass` SHM bridge.

use std::sync::Mutex;

use rune::{BackdropBlur, Color, El, Icon, Shadow, Side};

use crate::controls::{button_box, ic};
use crate::theme::{self, Theme};

/// Material density of a Liquid Glass surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    Panel,
    Bar,
    Button,
}

/// Applies Apple-style Liquid Glass styling: continuous corners, Core Animation contact +
/// ambient shadows, specular border gradient, inner sheen, and optional in-window backdrop blur.
/// Automatically degrades to an opaque panel when `Theme.glass.solid` is set.
///
/// Set `blur_backdrop = false` (or call [`glass_over_compositor`]) when the surface already sits
/// over a transparent window blurred by `libglass_hypr.so` at the compositor level; this avoids
/// redundant multi-pass GPU pyramid blurs over empty transparent pixels.
pub fn glass_surface(e: El, radius: f32, tint: Tint, blur_backdrop: bool, t: Theme) -> El {
    let g = t.glass;
    let fill = match (g.solid, tint) {
        (true, _) => g.opaque,
        (false, Tint::Panel) => g.panel,
        (false, Tint::Bar) => g.bar,
        (false, Tint::Button) => g.button,
    };
    let lift = if tint == Tint::Button { 0.6 } else { 1.0 };
    let e = e
        .radius(radius)
        .continuous_corners()
        .box_shadow(Shadow::core_animation(0.0, 0.5, 1.0, g.contact))
        .box_shadow(Shadow::core_animation(
            0.0,
            8.0 * lift,
            18.0 * lift,
            g.ambient.alpha(g.ambient.a * lift),
        ))
        .box_shadow(Shadow {
            x: 0.0,
            y: 1.0,
            blur: 1.0,
            spread: 0.0,
            color: g.sheen,
            inset: true,
        })
        .border_gradient(1.0, g.rim_top, g.rim_bottom)
        .fill(fill);
    if g.solid || !blur_backdrop {
        return e;
    }
    // Compact blur radius halves mip-pyramid depth and GPU fragment bandwidth while keeping
    // crisp Apple frosted glass legibility on floating sheets and toasts.
    let sigma = if tint == Tint::Button { 6.0 } else { 10.0 };
    e.backdrop_blur(
        BackdropBlur::new(sigma)
            .saturate(g.saturate)
            .brightness(g.brighten),
    )
}

/// Applies Apple-style Liquid Glass styling with an efficient in-window frosted backdrop blur
/// (best for floating sheets, popovers, and toasts layered over opaque app content).
pub fn glass(e: El, radius: f32, tint: Tint, t: Theme) -> El {
    glass_surface(e, radius, tint, true, t)
}

/// Applies Apple-style Liquid Glass chrome without a redundant in-window GPU blur pass.
/// Use this for cards sitting directly over a transparent window already blurred by the
/// Hyprland `libglass` compositor plugin (e.g., lock screens and onboarding).
pub fn glass_over_compositor(e: El, radius: f32, tint: Tint, t: Theme) -> El {
    glass_surface(e, radius, tint, false, t)
}

/// Flat full-height docked macOS 26/27 sidebar or inspector pane: flush to the window edge
/// with a translucent tint over the compositor Liquid Glass backdrop and a single hairline
/// divider facing the adjacent content column.
pub fn docked_pane(e: El, divider_side: Side, blur_content: bool, t: Theme) -> El {
    let g = t.glass;
    let fill = if g.solid { g.opaque } else { g.panel };
    let divider = if t.dark {
        Color::WHITE.alpha(0.11)
    } else {
        t.sep
    };
    let sides = match divider_side {
        Side::Top => [t.hair, 0.0, 0.0, 0.0],
        Side::Right => [0.0, t.hair, 0.0, 0.0],
        Side::Bottom => [0.0, 0.0, t.hair, 0.0],
        Side::Left => [0.0, 0.0, 0.0, t.hair],
    };
    let e = e.fill(fill).border_sides(sides, divider);
    if g.solid || !blur_content {
        return e;
    }
    e.backdrop_blur(
        BackdropBlur::new(12.0)
            .saturate(g.saturate)
            .brightness(g.brighten),
    )
}

/// Circular 34 pt floating Liquid Glass toolbar icon button.
pub fn glass_btn(key: &str, i: &'static Icon, title: &str, t: Theme) -> El {
    let btn = button_box(key, 34.0, 34.0, 0.0, title)
        .hover_brightness(if t.dark { 1.25 } else { 0.96 })
        .press_scale(0.94)
        .motion(theme::SNAP)
        .child(ic(i, 15.0, t.text));
    glass(btn, 17.0, Tint::Button, t)
}

// ── Automatic Hyprland `libglass` SHM compositor bridge ──────────────────────

/// Publishes live window-local Liquid Glass regions to `/dev/shm/libglass-<euid>` so
/// `libglass_hypr.so` renders 240 Hz optical frost + Snell refraction behind transparent
/// Rune panes with zero per-app Hyprland rules. Safely no-ops outside Hyprland or in headless
/// mode.
pub struct LibGlassBridge {
    #[cfg(feature = "libglass")]
    surface: Option<libglass::GlassSurface>,
    last_state: Mutex<Option<GlassPublishKey>>,
}

#[derive(Clone, Copy, PartialEq)]
struct GlassPublishKey {
    win_w: u32,
    win_h: u32,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    full_window: bool,
    is_light: bool,
    visible: bool,
}

impl LibGlassBridge {
    pub fn open(surface_id: u32) -> Self {
        #[cfg(feature = "libglass")]
        let surface = if rune::is_headless() {
            None
        } else {
            libglass::GlassSurface::open(surface_id)
        };
        #[cfg(not(feature = "libglass"))]
        let _ = surface_id;
        Self {
            #[cfg(feature = "libglass")]
            surface,
            last_state: Mutex::new(None),
        }
    }

    /// True if the Hyprland `libglass_hypr.so` compositor plugin is actively running.
    pub fn plugin_alive(&self) -> bool {
        #[cfg(feature = "libglass")]
        {
            self.surface
                .as_ref()
                .map(|s| s.is_plugin_alive())
                .unwrap_or(false)
        }
        #[cfg(not(feature = "libglass"))]
        {
            false
        }
    }

    /// Publishes a left docked sidebar region (rounded outer corners, flush square inner edge).
    /// Takes `&self` so apps can call it directly from `view(s, cx)` with exact logical `cx.window_size()`.
    pub fn sync_sidebar(&self, win_w: f32, win_h: f32, sidebar_w: f32, is_light: bool) {
        let key = GlassPublishKey {
            win_w: win_w.round().max(0.0) as u32,
            win_h: win_h.round().max(0.0) as u32,
            x: 0,
            y: 0,
            w: sidebar_w.round().max(0.0) as u32,
            h: win_h.round().max(0.0) as u32,
            full_window: false,
            is_light,
            visible: sidebar_w > 1.0 && win_w > 1.0 && win_h > 1.0,
        };
        if let Ok(mut guard) = self.last_state.lock() {
            if *guard == Some(key) {
                return;
            }
            *guard = Some(key);
        }
        #[cfg(feature = "libglass")]
        if let Some(surf) = &self.surface {
            if !key.visible {
                surf.set_inactive();
                return;
            }
            let mut reg = libglass::GlassRegion::preset(libglass::Material::Sidebar, is_light);
            reg.win_w = win_w;
            reg.win_h = win_h;
            reg.x = 0.0;
            reg.y = 0.0;
            reg.w = sidebar_w;
            reg.h = win_h;
            reg.radii = [-1.0, 0.0, 0.0, -1.0];
            surf.update(&reg);
        }
    }

    /// Publishes a top docked toolbar region (rounded top corners, flush square bottom edge).
    pub fn sync_top_bar(&self, win_w: f32, win_h: f32, bar_h: f32, is_light: bool) {
        let key = GlassPublishKey {
            win_w: win_w.round().max(0.0) as u32,
            win_h: win_h.round().max(0.0) as u32,
            x: 0,
            y: 0,
            w: win_w.round().max(0.0) as u32,
            h: bar_h.round().max(0.0) as u32,
            full_window: false,
            is_light,
            visible: bar_h > 1.0 && win_w > 1.0 && win_h > 1.0,
        };
        if let Ok(mut guard) = self.last_state.lock() {
            if *guard == Some(key) {
                return;
            }
            *guard = Some(key);
        }
        #[cfg(feature = "libglass")]
        if let Some(surf) = &self.surface {
            if !key.visible {
                surf.set_inactive();
                return;
            }
            let mut reg = libglass::GlassRegion::preset(libglass::Material::Sidebar, is_light);
            reg.win_w = win_w;
            reg.win_h = win_h;
            reg.x = 0.0;
            reg.y = 0.0;
            reg.w = win_w;
            reg.h = bar_h;
            reg.radii = [-1.0, -1.0, 0.0, 0.0];
            surf.update(&reg);
        }
    }

    /// Publishes a bottom docked bar region (flush square top edge, rounded bottom corners).
    pub fn sync_bottom_bar(&self, win_w: f32, win_h: f32, bar_h: f32, is_light: bool) {
        let y = (win_h - bar_h).max(0.0);
        let key = GlassPublishKey {
            win_w: win_w.round().max(0.0) as u32,
            win_h: win_h.round().max(0.0) as u32,
            x: 0,
            y: y.round().max(0.0) as u32,
            w: win_w.round().max(0.0) as u32,
            h: bar_h.round().max(0.0) as u32,
            full_window: false,
            is_light,
            visible: bar_h > 1.0 && win_w > 1.0 && win_h > 1.0,
        };
        if let Ok(mut guard) = self.last_state.lock() {
            if *guard == Some(key) {
                return;
            }
            *guard = Some(key);
        }
        #[cfg(feature = "libglass")]
        if let Some(surf) = &self.surface {
            if !key.visible {
                surf.set_inactive();
                return;
            }
            let mut reg = libglass::GlassRegion::preset(libglass::Material::Sidebar, is_light);
            reg.win_w = win_w;
            reg.win_h = win_h;
            reg.x = 0.0;
            reg.y = y;
            reg.w = win_w;
            reg.h = bar_h;
            reg.radii = [0.0, 0.0, -1.0, -1.0];
            surf.update(&reg);
        }
    }

    /// Publishes a full-window Liquid Glass region (ideal for lock screens and onboarding).
    /// Takes `&self` so apps can call it directly from `view(s, cx)` with exact logical `cx.window_size()`.
    pub fn sync_full_window(&self, win_w: f32, win_h: f32, is_light: bool) {
        let key = GlassPublishKey {
            win_w: win_w.round().max(0.0) as u32,
            win_h: win_h.round().max(0.0) as u32,
            x: 0,
            y: 0,
            w: win_w.round().max(0.0) as u32,
            h: win_h.round().max(0.0) as u32,
            full_window: true,
            is_light,
            visible: win_w > 1.0 && win_h > 1.0,
        };
        if let Ok(mut guard) = self.last_state.lock() {
            if *guard == Some(key) {
                return;
            }
            *guard = Some(key);
        }
        #[cfg(feature = "libglass")]
        if let Some(surf) = &self.surface {
            if !key.visible {
                surf.set_inactive();
                return;
            }
            let mut reg = libglass::GlassRegion::preset(libglass::Material::Window, is_light);
            reg.win_w = win_w;
            reg.win_h = win_h;
            reg.x = 0.0;
            reg.y = 0.0;
            reg.w = win_w;
            reg.h = win_h;
            reg.radii = [-1.0; 4];
            surf.update(&reg);
        }
    }

    /// Clears the published region (e.g. under Reduce Transparency).
    pub fn clear(&self) {
        if let Ok(mut guard) = self.last_state.lock() {
            if let Some(prev) = *guard
                && !prev.visible
            {
                return;
            }
            *guard = Some(GlassPublishKey {
                win_w: 0,
                win_h: 0,
                x: 0,
                y: 0,
                w: 0,
                h: 0,
                full_window: false,
                is_light: false,
                visible: false,
            });
        }
        #[cfg(feature = "libglass")]
        if let Some(surf) = &self.surface {
            surf.set_inactive();
        }
    }
}
