//! Responsive window chrome. Pass None for a closed pane.
use crate::controls::ic;
use crate::theme::{
    FLOATING_BAR_H, FLOATING_BAR_R, INSPECTOR_MAX_W, INSPECTOR_MIN_W, SIDEBAR_MAX_W, SIDEBAR_MIN_W,
    SIDEBAR_OVERLAY_BP, SNAP,
};
use crate::{ChildOpt, MaterialPolicy, Theme, Tint, docked_pane, flex_col, material_surface};
use rune::{Color, Cursor, Cx, El, Icon, Side, Titlebar, TxHandler, col, el, row};

/// Standard macOS full-size content view outer corner radius while floating.
pub const WINDOW_CORNER_RADIUS: f32 = 12.0;

/// Compact draggable top strip hosting the macOS traffic light controls.
pub const WINDOW_CONTROLS_H: f32 = 36.0;

static TL_CLOSE_ICON: Icon = Icon {
    name: "ck-tl-close",
    view: 12.0,
    body: r##"<path d="M3.4 3.4L8.6 8.6M8.6 3.4L3.4 8.6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"##,
};

static TL_MINIMIZE_ICON: Icon = Icon {
    name: "ck-tl-minimize",
    view: 12.0,
    body: r##"<path d="M2.9 6H9.1" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"##,
};

static TL_ZOOM_ICON: Icon = Icon {
    name: "ck-tl-zoom",
    view: 12.0,
    body: r##"<path d="M3.5 8.5V4.4L7.6 8.5H3.5ZM8.5 3.5V7.6L4.4 3.5H8.5Z" fill="currentColor"/>"##,
};

/// Full-size content view titlebar: suppresses separate compositor SSD titlebars
/// (KWin/KDE, X11, etc.) and Rune's default GNOME caption button while keeping
/// native titlebar dragging, double-click maximize, and 8-way edge/corner resizing.
pub fn full_size_titlebar(height: f32) -> Titlebar {
    Titlebar::new(height).controls(false).own_frame(true)
}

/// Outer corner radius for a full-size content view window: continuous 12 pt corners
/// while floating, 0 pt when maximized, full screen, or tiled against screen edges.
pub fn window_corner_radius<S: 'static>(cx: &Cx<S>) -> f32 {
    if cx.is_maximized()
        || cx.is_full_screen()
        || cx.tiled_edges().is_some_and(|edges| edges.any())
    {
        0.0
    } else {
        WINDOW_CORNER_RADIUS
    }
}

/// Wraps an app's root layout in a full-size content view frame with continuous
/// rounded corners and a subtle specular outer hairline while floating (so frameless
/// windows on KDE/GNOME never show sharp 90° corners).
pub fn full_size_window<S: 'static>(cx: &Cx<S>, content: El, t: Theme) -> El {
    let r = window_corner_radius(cx);
    if r <= 0.0 {
        return content;
    }
    let rim = if t.dark {
        Color::WHITE.alpha(0.14)
    } else {
        Color::BLACK.alpha(0.12)
    };
    el().w_full()
        .h_full()
        .radius(r)
        .continuous_corners()
        .clip_rounded(r)
        .border(1.0, rim)
        .child(content)
}

/// Authentic macOS Sequoia/Tahoe 12 pt traffic lights with group-hover glyph reveal
/// and unfocused graphite dimming. Clicking calls native close, minimize, and zoom.
pub fn window_traffic_lights(focused: bool, maximized: bool, t: Theme) -> El {
    let dim_fill = if t.dark {
        Color::WHITE.alpha(0.18)
    } else {
        Color::BLACK.alpha(0.14)
    };
    let dim_ring = if t.dark {
        Color::WHITE.alpha(0.24)
    } else {
        Color::BLACK.alpha(0.18)
    };

    let dot = |key: &str,
               label: &str,
               fill: Color,
               ring: Color,
               glyph: Color,
               icon: &'static Icon,
               handler: TxHandler| {
        let base_fill = if focused { fill } else { dim_fill };
        let base_ring = if focused { ring } else { dim_ring };
        el().key(key)
            .size(12.0, 12.0)
            .radius(6.0)
            .center()
            .role("button")
            .label(label)
            .cursor(Cursor::Pointer)
            .no_window_drag()
            .fill(base_fill)
            .group_fill(fill)
            .border(0.75, base_ring)
            .hover_brightness(0.92)
            .press_scale(0.92)
            .motion(SNAP)
            .on_press(handler)
            .child(
                el().center()
                    .group_opacity(0.0, 1.0)
                    .child(ic(icon, 8.5, glyph)),
            )
    };

    row()
        .key("ck-window-traffic-lights")
        .h(20.0)
        .px(2.0)
        .gap(8.0)
        .center_y()
        .hover_group()
        .no_window_drag()
        .child(dot(
            "ck-tl-close",
            "Close Window",
            Color::srgb(0xFF5F57),
            Color::srgb(0xE0443E),
            Color::srgb(0x4D0000).alpha(0.85),
            &TL_CLOSE_ICON,
            TxHandler::any(|tx| tx.close_window()),
        ))
        .child(dot(
            "ck-tl-minimize",
            "Minimize Window",
            Color::srgb(0xFEBC2E),
            Color::srgb(0xD89E24),
            Color::srgb(0x634000).alpha(0.85),
            &TL_MINIMIZE_ICON,
            TxHandler::any(|tx| tx.minimize()),
        ))
        .child(dot(
            "ck-tl-zoom",
            if maximized {
                "Restore Window"
            } else {
                "Zoom Window"
            },
            Color::srgb(0x28C840),
            Color::srgb(0x1AAB29),
            Color::srgb(0x004B0D).alpha(0.85),
            &TL_ZOOM_ICON,
            TxHandler::any(|tx| tx.toggle_maximized()),
        ))
}

/// Draggable top titlebar strip containing macOS traffic lights at the top-left.
/// Designed to sit directly inside a full-height glass sidebar or header.
pub fn window_controls_bar<S: 'static>(cx: &Cx<S>, focused: bool, t: Theme) -> El {
    window_titlebar_drag_area(
        WINDOW_CONTROLS_H,
        row()
            .w_full()
            .px(14.0)
            .center_y()
            .child(window_traffic_lights(focused, cx.is_maximized(), t)),
    )
}

pub fn adaptive_sidebar_width(w: f32) -> f32 {
    (w * 0.21)
        .round()
        .clamp(SIDEBAR_MIN_W, SIDEBAR_MAX_W)
        .min(w.max(0.))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShellMetrics {
    pub width: f32,
    pub height: f32,
    pub sidebar_w: f32,
    pub inspector_w: f32,
    pub sidebar_overlay: bool,
    pub inspector_overlay: bool,
}

impl ShellMetrics {
    pub fn compute(w: f32, h: f32) -> Self {
        let width = w.max(0.);
        let height = h.max(0.);
        let sidebar_w = adaptive_sidebar_width(width);
        let inspector_w = (width * 0.27)
            .round()
            .clamp(INSPECTOR_MIN_W, INSPECTOR_MAX_W)
            .min(width);
        Self {
            width,
            height,
            sidebar_w,
            inspector_w,
            sidebar_overlay: width < SIDEBAR_OVERLAY_BP,
            inspector_overlay: width - sidebar_w - inspector_w < 420.,
        }
    }

    /// Compositor regions for open, docked panes. Overlay panes sit over app content.
    pub fn docked_widths(self, sidebar_open: bool, inspector_open: bool) -> (f32, f32) {
        (
            if sidebar_open && !self.sidebar_overlay {
                self.sidebar_w
            } else {
                0.
            },
            if inspector_open && !self.inspector_overlay {
                self.inspector_w
            } else {
                0.
            },
        )
    }
}

/// Overlays use a dense surface over the page. Docked panes expose compositor glass.
/// Opening the inspector takes priority if two overlays would overlap.
pub fn split_shell(
    m: ShellMetrics,
    sidebar: Option<El>,
    content: El,
    inspector: Option<El>,
    t: Theme,
) -> El {
    let hide_left =
        m.sidebar_overlay && inspector.is_some() && m.sidebar_w + m.inspector_w > m.width;
    let pane = |slot: El, left: bool| {
        let (width, overlay, side) = if left {
            (m.sidebar_w, m.sidebar_overlay, Side::Right)
        } else {
            (m.inspector_w, m.inspector_overlay, Side::Left)
        };
        let body = col().w(width).h_full().child(slot);
        if overlay {
            docked_pane(body, side, false, t.solid_chrome())
                .pin(
                    left.then_some(0.),
                    Some(0.),
                    (!left).then_some(0.),
                    Some(0.),
                )
                .raise()
        } else {
            docked_pane(body, side, false, t)
        }
    };
    row()
        .size(m.width, m.height)
        .child_opt(sidebar.filter(|_| !hide_left).map(|s| pane(s, true)))
        .child(flex_col().h_full().fill(t.bg).child(content))
        .child_opt(inspector.map(|s| pane(s, false)))
}

pub fn floating_glass_bar(content: El, policy: MaterialPolicy, t: Theme) -> El {
    let bar = row()
        .w_full()
        .h(FLOATING_BAR_H)
        .px(16.)
        .center_y()
        .child(content);
    material_surface(bar, FLOATING_BAR_R, Tint::Bar, policy, t)
}

/// Native titlebar drag and double-click handling preserves interactive descendants.
pub fn window_titlebar_drag_area(height: f32, content: El) -> El {
    row()
        .w_full()
        .h(height)
        .center_y()
        .window_drag()
        .child(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_breakpoints_preserve_content_space() {
        for w in [0., 120., 739., 740., 820., 1000., 2400.] {
            let m = ShellMetrics::compute(w, 600.);
            assert!(m.sidebar_w <= w && m.inspector_w <= w);
            assert_eq!(m.sidebar_overlay, w < 740.);
            let (left, right) = m.docked_widths(true, true);
            assert!(w - left - right >= 420_f32.min(w));
            assert_eq!(m.docked_widths(false, false), (0., 0.));
        }
        assert_eq!(adaptive_sidebar_width(740.), 166.);
        assert_eq!(
            ShellMetrics::compute(2000., 900.).docked_widths(true, true),
            (228., 320.)
        );
    }

    #[test]
    fn full_size_content_view_chrome_and_radii() {
        let tb = full_size_titlebar(44.0);
        assert!(tb.has_own_frame());
        assert!(!tb.has_controls());

        fn view(r_out: &std::cell::Cell<f32>, cx: &mut Cx<std::cell::Cell<f32>>) -> El {
            let t = Theme::resolve(true, 1.0, crate::Accent::default());
            r_out.set(window_corner_radius(cx));
            let bar = window_controls_bar(cx, true, t);
            full_size_window(cx, bar, t)
        }

        let mut rt = rune::Runtime::new(
            std::cell::Cell::new(-1.0),
            view,
            (800., 600.),
            rune::Env::default(),
        );
        rt.set_maximized(false);
        rt.frame(0.016);
        assert_eq!(rt.state.get(), WINDOW_CORNER_RADIUS);
        rt.set_maximized(true);
        rt.frame(0.016);
        assert_eq!(rt.state.get(), 0.0);
    }
}
