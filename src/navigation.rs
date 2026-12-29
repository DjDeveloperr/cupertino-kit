//! Navigation controls. Rows accept Rune handlers directly via `.on_press(...)`.
use crate::{ChildOpt, Theme, flex_col, ic, icon_btn, icons, label, label_trunc, theme};
use rune::{Cursor, El, Icon, col, row};

pub fn nav_section_header(title: &str, t: Theme) -> El {
    col()
        .w_full()
        .px(10.)
        .pt(12.)
        .pb(4.)
        .child(label_trunc(title, theme::SECTION_LABEL, t.text2))
}

pub fn nav_row(
    key: &str,
    icon: &'static Icon,
    title: &str,
    badge: Option<El>,
    selected: bool,
    t: Theme,
) -> El {
    let r = row()
        .key(key)
        .w_full()
        .h(33.)
        .px(10.)
        .gap(9.)
        .center_y()
        .radius(9.)
        .continuous_corners()
        .role("tab")
        .label(title)
        .a11y_selected(selected)
        .focusable(true)
        .cursor(Cursor::Pointer);
    let r = if selected {
        r.fill(t.glass.sel)
    } else {
        r.hover(t.glass.hover).press(t.press)
    };
    r.child(ic(icon, 16., t.accent_text))
        .child(flex_col().child(label_trunc(title, theme::NAV_ITEM, t.text)))
        .child_opt(badge)
}

pub fn page_header(title: &str, subtitle: Option<&str>, trailing: Option<El>, t: Theme) -> El {
    row()
        .w_full()
        .center_y()
        .gap(12.)
        .child(
            flex_col()
                .gap(3.)
                .child(label_trunc(title, theme::PAGE_TITLE, t.text))
                .child_opt(subtitle.map(|s| label_trunc(s, theme::SUBHEAD, t.text2))),
        )
        .child_opt(trailing)
}

pub fn section_header(title: &str, trailing: Option<El>, t: Theme) -> El {
    row()
        .w_full()
        .center_y()
        .gap(10.)
        .child(flex_col().child(label_trunc(title, theme::HEADLINE, t.text)))
        .child_opt(trailing)
}

/// One segment per title. The callback receives its zero-based index.
pub fn segmented_pill<S: 'static>(
    key: &str,
    titles: &[&str],
    selected: usize,
    on_select: impl Fn(&mut S, usize) + 'static,
    t: Theme,
) -> El {
    let select = std::rc::Rc::new(on_select);
    let mut group = row()
        .key(key)
        .role("tablist")
        .px(3.)
        .py(3.)
        .gap(2.)
        .radius(11.)
        .fill(t.control);
    for (index, &title) in titles.iter().enumerate() {
        let active = index == selected;
        let select = select.clone();
        let pill = row()
            .key(format!("{key}-{index}"))
            .center()
            .h(25.)
            .px(12.)
            .radius(8.)
            .role("tab")
            .label(title)
            .a11y_selected(active)
            .focusable(true)
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut S| select(s, index));
        let pill = if active {
            pill.fill(t.seg_active).border(t.hair, t.sep_subtle)
        } else {
            pill.hover(t.hover)
        };
        group = group.child(pill.child(label(
            title,
            theme::SMALL_STRONG,
            if active { t.text } else { t.text2 },
        )));
    }
    group
}

pub fn back_forward_buttons<S: 'static>(
    key: &str,
    can_back: bool,
    can_forward: bool,
    back: impl Fn(&mut S) + 'static,
    forward: impl Fn(&mut S) + 'static,
    t: Theme,
) -> El {
    let button = |suffix: &str, icon, title: &str, enabled: bool| {
        icon_btn(
            &format!("{key}-{suffix}"),
            icon,
            15.,
            if enabled { t.text } else { t.text3 },
            title,
            t,
        )
        .disabled(!enabled)
    };
    row()
        .gap(2.)
        .child(button("back", &icons::CHEVRON_LEFT, "Back", can_back).on_press(back))
        .child(button("forward", &icons::CHEVRON_RIGHT, "Forward", can_forward).on_press(forward))
}
