//! Interactive gallery & visual showcase for `cupertino-kit`.
//!
//! Run interactively with `cargo run --example gallery`, or capture a headless screenshot
//! with `cargo run --example gallery -- --snap gallery.png`.

use cupertino_kit::{
    Accent, Appearance, CupertinoAppExt, LibGlassBridge, Theme, ToastKind, accent_btn,
    category_tile, countdown_ring, destructive_btn, docked_pane, flex_col, ic, icons, inset_group,
    inset_row, label, monogram_avatar, pill_badge, search_field, secondary_btn, spacer,
    switch_control, theme, toast_capsule, toolbar_btn,
};
use rune::{App, AppSpec, Color, Cx, El, Side, TextEdit, Titlebar, col, el, row};

struct Gallery {
    appearance: Appearance,
    accent: Accent,
    selected_tile: usize,
    search: TextEdit,
    require_touch_id: bool,
    toast: Option<String>,
    visible: bool,
    glass: LibGlassBridge,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            appearance: Appearance::Dark,
            accent: Accent::Blue,
            selected_tile: 0,
            search: TextEdit::default(),
            require_touch_id: true,
            toast: Some("Copied Verification Code".into()),
            visible: true,
            glass: LibGlassBridge::open(1),
        }
    }
}

fn view(s: &Gallery, cx: &mut Cx<Gallery>) -> El {
    let dark = s.appearance.is_dark(cx.system_dark());
    let (w, h) = cx.window_size();
    let solid = cx.system_reduced_transparency() || !s.glass.plugin_alive();
    let mut t = Theme::resolve_with_glass(dark, cx.env().scale, s.accent, !solid);
    t.reduced_motion = cx.is_reduced_motion();
    let sidebar_w = 248.0f32.min(w * 0.32);

    if !s.glass.clear_when_inactive(s.visible, solid) {
        s.glass.sync_sidebar(w, h, sidebar_w, !dark);
    }
    let sidebar = docked_pane(
        col()
            .w(sidebar_w)
            .h_full()
            .pt(44.0)
            .px(12.0)
            .pb(14.0)
            .gap(12.0)
            .child(search_field(
                "gallery-search",
                "gallery-search-in",
                "gallery-search-clear",
                "Search",
                &s.search,
                |s: &mut Gallery| &mut s.search,
                |s: &mut Gallery| s.search.clear(),
                t,
            ))
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .child(
                        category_tile(
                            "t-all",
                            &icons::KEY,
                            t.blue,
                            "All",
                            517,
                            s.selected_tile == 0,
                            t,
                        )
                        .on_press(|s: &mut Gallery| s.selected_tile = 0),
                    )
                    .child(
                        category_tile(
                            "t-passkeys",
                            &icons::PASSKEY,
                            t.indigo,
                            "Passkeys",
                            47,
                            s.selected_tile == 1,
                            t,
                        )
                        .on_press(|s: &mut Gallery| s.selected_tile = 1),
                    ),
            )
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .child(
                        category_tile(
                            "t-codes",
                            &icons::CODES,
                            t.teal,
                            "Codes",
                            37,
                            s.selected_tile == 2,
                            t,
                        )
                        .on_press(|s: &mut Gallery| s.selected_tile = 2),
                    )
                    .child(
                        category_tile(
                            "t-wifi",
                            &icons::WIFI,
                            t.green,
                            "Wi-Fi",
                            51,
                            s.selected_tile == 3,
                            t,
                        )
                        .on_press(|s: &mut Gallery| s.selected_tile = 3),
                    ),
            )
            .child(spacer())
            .child(
                row().w_full().gap(8.0).child(
                    toolbar_btn(
                        "toggle-scheme",
                        None,
                        if dark { "Light Mode" } else { "Dark Mode" },
                        t,
                    )
                    .on_press(|s: &mut Gallery| {
                        s.appearance = if s.appearance == Appearance::Dark {
                            Appearance::Light
                        } else {
                            Appearance::Dark
                        };
                    }),
                ),
            ),
        Side::Right,
        false,
        t,
    );

    let main_col = flex_col()
        .h_full()
        .fill(t.bg)
        .pt(36.0)
        .px(28.0)
        .pb(24.0)
        .gap(20.0)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(14.0)
                .child(monogram_avatar("github.com", 48.0, 12.0, t))
                .child(
                    col()
                        .gap(2.0)
                        .child(label("cupertino-kit Gallery", theme::PAGE_TITLE, t.text))
                        .child(label(
                            "Shared macOS Liquid Glass primitives for Rune + libglass",
                            theme::SUBHEAD,
                            t.text2,
                        )),
                )
                .child(spacer())
                .child(pill_badge("Liquid Glass", t.accent_text, 0.16)),
        )
        .child(inset_group(
            "demo-card",
            Some("Credentials & Verification"),
            Some(
                "Built with Apple-style inset grouped cards, tabular typography, and vector rings.",
            ),
            vec![
                inset_row(
                    "r-user",
                    "User Name",
                    label("alice@icloud.com", theme::BODY, t.text),
                    Some(secondary_btn("copy-user", Some(&icons::COPY), "Copy", t)),
                    t,
                ),
                inset_row(
                    "r-code",
                    "Verification Code",
                    row()
                        .center_y()
                        .gap(12.0)
                        .child(label("482 917", theme::MONO_CODE, t.accent_text))
                        .child(countdown_ring(19.0, 30.0, 28.0, 2.5, t)),
                    Some(accent_btn("copy-code", Some(&icons::COPY), "Copy Code", t)),
                    t,
                ),
                inset_row(
                    "r-touchid",
                    "Require Authentication",
                    label(
                        "Prompt with Touch ID or polkit before revealing secrets",
                        theme::SUBHEAD,
                        t.text2,
                    ),
                    Some(
                        switch_control("sw-auth", s.require_touch_id, "Require Authentication", t)
                            .on_press(|s: &mut Gallery| s.require_touch_id = !s.require_touch_id),
                    ),
                    t,
                ),
            ],
            t,
        ))
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(accent_btn("b-primary", Some(&icons::CLOUD), "Sync Now", t))
                .child(secondary_btn(
                    "b-secondary",
                    Some(&icons::LOCK),
                    "Lock Vault",
                    t,
                ))
                .child(destructive_btn(
                    "b-danger",
                    Some(&icons::LOGOUT),
                    "Sign Out",
                    t,
                ))
                .child(spacer())
                .child(ic(&icons::SHIELD_CHECK, 18.0, t.green)),
        );

    let mut root = el()
        .key("gallery-root")
        .w_full()
        .h_full()
        .fill(if t.glass.solid {
            t.bg
        } else {
            Color::TRANSPARENT
        })
        .child(row().w_full().h_full().child(sidebar).child(main_col));

    if let Some(msg) = &s.toast {
        root = root.child(
            el().pin(None, None, Some(24.0), Some(20.0))
                .child(toast_capsule(msg, ToastKind::Success, t))
                .raise(),
        );
    }
    root
}

fn main() {
    let spec = AppSpec {
        families: (theme::DEFAULT_SANS, theme::DEFAULT_MONO),
        min_size: Some((720.0, 480.0)),
        ..AppSpec::without_init("cupertino-kit Gallery", (980.0, 620.0), view)
    };
    App::new(spec)
        .cupertino_low_power()
        .on_visibility(|s, visible, _| {
            s.visible = visible;
            s.glass.clear_when_inactive(visible, false);
        })
        .transparent(true)
        .titlebar(Titlebar::new(40.0))
        .init(Gallery::default)
        .run();
}
