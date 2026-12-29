//! Liquid Glass chrome primitives and automatic Hyprland `libglass` SHM bridge.

#[cfg(feature = "libglass")]
use std::sync::Mutex;

use crate::power::MaterialPolicy;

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

/// Apply the policy selected by MotionPolicy. A solid theme always wins.
/// Compositor surfaces should only be used over a published transparent region.
pub fn material_surface(e: El, radius: f32, tint: Tint, policy: MaterialPolicy, t: Theme) -> El {
    match policy {
        MaterialPolicy::Compositor => glass_over_compositor(e, radius, tint, t),
        MaterialPolicy::LocalBlur => glass(e, radius, tint, t),
        MaterialPolicy::Opaque | MaterialPolicy::Tinted => {
            let alpha = if t.glass.solid || policy == MaterialPolicy::Opaque {
                1.0
            } else {
                0.94
            };
            e.radius(radius)
                .continuous_corners()
                .fill(t.glass.opaque.alpha(alpha))
                .border(t.hair, t.sep)
        }
    }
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
    bridge: Option<libglass::GlassBridge>,
    #[cfg(feature = "libglass")]
    surface_id: u32,
    #[cfg(feature = "libglass")]
    slots: Mutex<[Option<(usize, Region)>; 2]>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Edge {
    Left,
    Right,
    Top,
    Bottom,
    Window,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Region {
    edge: Edge,
    window: [f32; 2],
    rect: [f32; 4],
    light: bool,
}

impl Region {
    fn new(edge: Edge, w: f32, h: f32, extent: f32, light: bool) -> Option<Self> {
        if ![w, h, extent].iter().all(|x| x.is_finite() && *x > 1.0) {
            return None;
        }
        let width = extent.min(w);
        let height = extent.min(h);
        let rect = match edge {
            Edge::Left => [0., 0., width, h],
            Edge::Right => [w - width, 0., width, h],
            Edge::Top => [0., 0., w, height],
            Edge::Bottom => [0., h - height, w, height],
            Edge::Window => [0., 0., w, h],
        };
        Some(Self {
            edge,
            window: [w, h],
            rect,
            light,
        })
    }

    #[cfg(feature = "libglass")]
    fn glass(self) -> libglass::GlassRegion {
        let [w, h] = self.window;
        let [x, y, rw, rh] = self.rect;
        let radii = match self.edge {
            Edge::Left => [-1., 0., 0., -1.],
            Edge::Right => [0., -1., -1., 0.],
            Edge::Top => [-1., -1., 0., 0.],
            Edge::Bottom => [0., 0., -1., -1.],
            Edge::Window => [-1.; 4],
        };
        let material = if self.edge == Edge::Window {
            libglass::Material::Window
        } else {
            libglass::Material::Sidebar
        };
        libglass::GlassRegion::preset(material, self.light)
            .with_window_size(w, h)
            .with_rect(x, y, rw, rh)
            .with_radii(radii)
    }
}

impl LibGlassBridge {
    /// Each region receives its own slot, even across bridges with the same ID.
    pub fn open(surface_id: u32) -> Self {
        #[cfg(not(feature = "libglass"))]
        let _ = surface_id;
        Self {
            #[cfg(feature = "libglass")]
            bridge: if rune::is_headless() {
                None
            } else {
                libglass::GlassBridge::open()
            },
            #[cfg(feature = "libglass")]
            surface_id,
            #[cfg(feature = "libglass")]
            slots: Mutex::default(),
        }
    }

    pub fn plugin_alive(&self) -> bool {
        #[cfg(feature = "libglass")]
        {
            self.bridge
                .as_ref()
                .is_some_and(libglass::GlassBridge::is_plugin_alive)
        }
        #[cfg(not(feature = "libglass"))]
        {
            false
        }
    }

    /// Each update replaces the entire set, including when switching back to a single bar.
    fn publish(&self, regions: [Option<Region>; 2]) {
        #[cfg(not(feature = "libglass"))]
        let _ = regions;
        #[cfg(feature = "libglass")]
        if let Some(bridge) = &self.bridge {
            let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
            for (i, wanted) in regions.into_iter().enumerate() {
                let current = &mut slots[i];
                if current.map(|(_, r)| r) == wanted {
                    continue;
                }
                let Some(region) = wanted else {
                    if let Some((slot, _)) = current.take() {
                        bridge.clear_slot(slot);
                    }
                    continue;
                };
                let id = self.surface_id;
                if let Some(slot) = current
                    .map(|(slot, _)| slot)
                    .or_else(|| bridge.alloc_distinct_slot(id))
                {
                    bridge.update_slot(slot, id, &region.glass());
                    *current = Some((slot, region));
                }
            }
        }
    }

    /// Publish independent docked regions in logical points. Zero hides either pane.
    pub fn sync_panes(
        &self,
        win_w: f32,
        win_h: f32,
        sidebar_w: f32,
        inspector_w: f32,
        is_light: bool,
    ) {
        let left = Region::new(Edge::Left, win_w, win_h, sidebar_w, is_light);
        let available = win_w - left.map_or(0., |l| l.rect[2]);
        let right = Region::new(
            Edge::Right,
            win_w,
            win_h,
            inspector_w.max(0.).min(available),
            is_light,
        );
        self.publish([left, right]);
    }

    pub fn sync_sidebar(&self, win_w: f32, win_h: f32, sidebar_w: f32, is_light: bool) {
        self.sync_panes(win_w, win_h, sidebar_w, 0., is_light);
    }

    pub fn sync_inspector(&self, win_w: f32, win_h: f32, inspector_w: f32, is_light: bool) {
        self.sync_panes(win_w, win_h, 0., inspector_w, is_light);
    }

    pub fn sync_top_bar(&self, win_w: f32, win_h: f32, bar_h: f32, is_light: bool) {
        self.publish([Region::new(Edge::Top, win_w, win_h, bar_h, is_light), None]);
    }

    pub fn sync_bottom_bar(&self, win_w: f32, win_h: f32, bar_h: f32, is_light: bool) {
        self.publish([
            Region::new(Edge::Bottom, win_w, win_h, bar_h, is_light),
            None,
        ]);
    }

    pub fn sync_full_window(&self, win_w: f32, win_h: f32, is_light: bool) {
        self.publish([
            Region::new(Edge::Window, win_w, win_h, win_w, is_light),
            None,
        ]);
    }

    /// Converts zoomed view-point geometry back into window points when `Cx::zoom(zoom)` is
    /// active, then publishes docked left/right panes.
    pub fn sync_panes_zoomed(
        &self,
        win_w: f32,
        win_h: f32,
        sidebar_w: f32,
        inspector_w: f32,
        zoom: f32,
        is_light: bool,
    ) {
        let k = if zoom.is_finite() && zoom > 0.0 {
            zoom
        } else {
            1.0
        };
        self.sync_panes(
            win_w * k,
            win_h * k,
            sidebar_w * k,
            inspector_w * k,
            is_light,
        );
    }

    pub fn sync_sidebar_zoomed(
        &self,
        win_w: f32,
        win_h: f32,
        sidebar_w: f32,
        zoom: f32,
        is_light: bool,
    ) {
        self.sync_panes_zoomed(win_w, win_h, sidebar_w, 0., zoom, is_light);
    }

    pub fn sync_full_window_zoomed(&self, win_w: f32, win_h: f32, zoom: f32, is_light: bool) {
        let k = if zoom.is_finite() && zoom > 0.0 {
            zoom
        } else {
            1.0
        };
        self.sync_full_window(win_w * k, win_h * k, is_light);
    }

    /// Call on visibility changes even if no more frames are scheduled. When true,
    /// skip publishing until the window is visible and transparency is enabled.
    pub fn clear_when_inactive(&self, visible: bool, reduced_transparency: bool) -> bool {
        let inactive = !visible || reduced_transparency;
        if inactive {
            self.clear();
        }
        inactive
    }

    pub fn clear(&self) {
        self.publish([None, None]);
    }
}

impl Drop for LibGlassBridge {
    fn drop(&mut self) {
        self.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pane_geometry_is_clamped_and_right_aligned() {
        let r = Region::new(Edge::Right, 900., 580., 260., false).unwrap();
        assert_eq!(r.rect, [640., 0., 260., 580.]);
        #[cfg(feature = "libglass")]
        assert_eq!(r.glass().radii, [0., -1., -1., 0.]);
        assert_eq!(
            Region::new(Edge::Left, 140., 580., 220., false)
                .unwrap()
                .rect[2],
            140.
        );
        assert!(Region::new(Edge::Right, 900., 580., 0., false).is_none());
    }

    #[cfg(feature = "libglass")]
    #[test]
    fn panes_can_be_released_and_republished_independently() {
        let name = format!("cupertino-kit-test-{}", std::process::id());
        let shm = libglass::GlassBridge::open_named(&format!("/{name}")).unwrap();
        std::fs::remove_file(format!("/dev/shm/{name}")).unwrap();
        let b = LibGlassBridge {
            bridge: Some(shm),
            surface_id: 1,
            slots: Mutex::default(),
        };
        b.sync_panes(900., 580., 185., 260., true);
        let [Some((left, _)), Some((right, _))] = *b.slots.lock().unwrap() else {
            panic!()
        };
        assert_ne!(left, right);
        b.sync_inspector(900., 580., 240., false);
        assert!(b.slots.lock().unwrap()[0].is_none());
        assert!(!b.clear_when_inactive(true, false));
        assert!(b.clear_when_inactive(false, false));
        assert_eq!(*b.slots.lock().unwrap(), [None, None]);
        b.sync_panes(900., 580., 185., 260., true);
        assert!(b.clear_when_inactive(true, true));
        assert_eq!(*b.slots.lock().unwrap(), [None, None]);

        // Zoomed view points (0.8x on a 1000x600 window -> 1250x750 view points) convert back
        // to exact 1000x600 window points for compositor window-size matching.
        b.sync_sidebar_zoomed(1250., 750., 250., 0.8, false);
        let [Some((_, left_reg)), None] = *b.slots.lock().unwrap() else {
            panic!()
        };
        assert!((left_reg.window[0] - 1000.).abs() < 0.01);
        assert!((left_reg.window[1] - 600.).abs() < 0.01);
        assert!((left_reg.rect[2] - 200.).abs() < 0.01);
    }
}
