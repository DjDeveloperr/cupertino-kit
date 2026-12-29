//! A compact media library showing how panes, navigation, and power policy fit together.
use cupertino_kit::*;
use rune::{App, AppSpec, Cx, El, Titlebar, col, row};

struct Library {
    glass: LibGlassBridge,
    visible: bool,
    focused: bool,
    tab: usize,
    inspector: bool,
    playing: bool,
}

const PAGES: [&str; 3] = ["Music", "Downloads", "Shared"];
const TITLES: [&str; 3] = ["Evening Light", "In the Pines", "First Snow"];

fn view(s: &Library, cx: &mut Cx<Library>) -> El {
    let (w, h) = cx.window_size();
    let m = ShellMetrics::compute(w, h);
    let activity = if !s.visible {
        WindowActivity::Hidden
    } else if s.focused {
        WindowActivity::Focused
    } else {
        WindowActivity::Unfocused
    };
    let motion = MotionPolicy::new(activity, cx.is_reduced_motion());
    let policy = motion.effective_material(
        s.glass.plugin_alive(),
        cx.system_reduced_transparency(),
        false,
    );
    let compositor = policy == MaterialPolicy::Compositor;
    let mut t = Theme::resolve_with_glass(true, cx.env().scale, Accent::Pink, compositor);
    t.reduced_motion = motion.reduced_motion;
    let show_sidebar = !m.sidebar_overlay;
    if !s.glass.clear_when_inactive(s.visible, !compositor) {
        let (left, right) = m.docked_widths(show_sidebar, s.inspector);
        s.glass.sync_panes(w, h, left, right, !t.dark);
    }

    let sidebar = show_sidebar.then(|| {
        let mut nav = col()
            .w_full()
            .pt(38.)
            .px(10.)
            .gap(3.)
            .child(nav_section_header("Library", t));
        for (i, symbol) in [&icons::MUSIC, &icons::DOWNLOAD, &icons::USERS]
            .into_iter()
            .enumerate()
        {
            nav = nav.child(
                nav_row(PAGES[i], symbol, PAGES[i], None, i == s.tab, t)
                    .on_press(move |s: &mut Library| s.tab = i),
            );
        }
        nav
    });
    let inspector = s.inspector.then(|| {
        col()
            .w_full()
            .pt(54.)
            .px(18.)
            .gap(20.)
            .child(section_header(
                "Details",
                Some(
                    icon_btn("close", &icons::CLOSE, 14., t.text, "Close details", t)
                        .on_press(|s: &mut Library| s.inspector = false),
                ),
                t,
            ))
            .child(account_header(
                "Alex Morgan",
                "Personal library",
                None,
                "AM",
                None,
                t,
            ))
            .child(storage_meter(37, 100, "Cloud storage", t))
            .child(sync_status_pill("Up to date", t.green, t))
    });
    let details = icon_btn(
        "details",
        &icons::INFO,
        17.,
        t.accent_text,
        "Toggle details",
        t,
    )
    .on_press(|s: &mut Library| s.inspector = !s.inspector);
    let header = window_titlebar_drag_area(46., page_header(PAGES[s.tab], None, Some(details), t));
    let mut page = flex_col()
        .h_full()
        .px(24.)
        .pt(36.)
        .pb(18.)
        .gap(16.)
        .child(header);
    if !show_sidebar {
        page = page.child(segmented_pill(
            "page",
            &PAGES,
            s.tab,
            |s: &mut Library, i| s.tab = i,
            t,
        ));
    }
    let mut items = col().w_full();
    for i in 0..3 {
        let index = (i + s.tab) % 3;
        let tile = monogram_avatar(TITLES[index], 42., 9., t);
        items = items.child(two_line_row(
            Some(tile),
            TITLES[index],
            "Alex Morgan",
            Some(label(["3:48", "2:56", "4:09"][index], theme::NUM, t.text2)),
            t,
        ));
        if i != 2 {
            items = items.child(inset_divider(67., t));
        }
    }
    let (symbol, action) = if s.playing {
        (&icons::PAUSE, "Pause")
    } else {
        (&icons::PLAY, "Play")
    };
    let bar = row()
        .w_full()
        .center_y()
        .gap(12.)
        .child(
            icon_btn("play", symbol, 20., t.text, action, t)
                .on_press(|s: &mut Library| s.playing = !s.playing),
        )
        .child(
            flex_col()
                .gap(5.)
                .child(label_trunc(TITLES[s.tab], theme::BODY_STRONG, t.text))
                .child(progress_bar(0.36, t.accent, t)),
        )
        .child(ic(&icons::VOLUME, 18., t.text2));
    page = page
        .child(apple_card(items, t))
        .child(spacer())
        .child(floating_glass_bar(bar, MaterialPolicy::Tinted, t));
    split_shell(m, sidebar, page, inspector, t)
}

fn main() {
    let spec = AppSpec {
        families: (theme::DEFAULT_SANS, theme::DEFAULT_MONO),
        min_size: Some((480., 440.)),
        ..AppSpec::without_init("Library", (1060., 580.), view)
    };
    App::new(spec)
        .cupertino_media_low_power()
        .transparent(true)
        .titlebar(Titlebar::new(36.))
        .on_focus(|s, focused, _| s.focused = focused)
        .on_visibility(|s, visible, _| {
            s.visible = visible;
            s.glass.clear_when_inactive(visible, false);
        })
        .init(|| Library {
            glass: LibGlassBridge::open(1),
            visible: true,
            focused: true,
            tab: 0,
            inspector: true,
            playing: false,
        })
        .run();
}
