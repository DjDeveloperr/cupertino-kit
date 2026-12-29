//! Responsive window chrome. Pass None for a closed pane.
use crate::theme::{
    FLOATING_BAR_H, FLOATING_BAR_R, INSPECTOR_MAX_W, INSPECTOR_MIN_W, SIDEBAR_MAX_W, SIDEBAR_MIN_W,
    SIDEBAR_OVERLAY_BP,
};
use crate::{ChildOpt, MaterialPolicy, Theme, Tint, docked_pane, flex_col, material_surface};
use rune::{El, Side, col, row};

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
}
