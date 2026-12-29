//! Modal popovers and confirmation sheets with Escape and outside-click dismissal.
use crate::{
    ChildOpt, MaterialPolicy, Theme, Tint, accent_btn, destructive_btn, flex_col, ic, label_trunc,
    label_wrap, material_surface, modal_sheet_dismiss, secondary_btn, spacer, theme,
};
use rune::{Align, Cursor, El, Icon, Side, Transition, col, row};

pub fn anchored_popover<S: 'static>(
    anchor: &str,
    side: Side,
    width: f32,
    content: El,
    on_dismiss: impl Fn(&mut S) + 'static,
    t: Theme,
) -> El {
    let panel = col()
        .key(format!("{anchor}-popover"))
        .w(width)
        .max_w_frac(1.)
        .px(6.)
        .py(6.)
        .child(content);
    let panel = material_surface(panel, 14., Tint::Bar, MaterialPolicy::Tinted, t)
        .anchored_fit(anchor, side, Align::End, 6.)
        .anchored_margin(8.)
        .modal(true, on_dismiss)
        .raise();
    if t.reduced_motion {
        panel
    } else {
        panel
            .transition(Transition::scale(0.97))
            .transition_motion(theme::POPOVER_IN, theme::POPOVER_OUT)
    }
}

pub fn menu_popover<S: 'static>(
    anchor: &str,
    width: f32,
    items: impl IntoIterator<Item = El>,
    on_dismiss: impl Fn(&mut S) + 'static,
    t: Theme,
) -> El {
    let menu = items
        .into_iter()
        .fold(col().role("menu").w_full().gap(2.), El::child);
    anchored_popover(anchor, Side::Bottom, width, menu, on_dismiss, t)
}

pub fn menu_row(
    key: &str,
    icon: Option<&'static Icon>,
    title: &str,
    trailing: Option<El>,
    destructive: bool,
    t: Theme,
) -> El {
    let ink = if destructive { t.red } else { t.text };
    row()
        .key(key)
        .role("menuitem")
        .label(title)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .w_full()
        .h(32.)
        .center_y()
        .gap(9.)
        .px(10.)
        .radius(8.)
        .hover(t.hover)
        .press(t.press)
        .child_opt(icon.map(|i| ic(i, 15., ink)))
        .child(flex_col().child(label_trunc(title, theme::BODY, ink)))
        .child_opt(trailing)
}

#[allow(clippy::too_many_arguments)]
pub fn confirm_sheet<S: 'static>(
    key: &str,
    title: &str,
    message: &str,
    confirm_label: &str,
    destructive: bool,
    on_confirm: impl Fn(&mut S) + 'static,
    on_cancel: impl Fn(&mut S) + 'static,
    t: Theme,
) -> El {
    let cancel = std::rc::Rc::new(on_cancel);
    let dismiss = cancel.clone();
    let action = if destructive {
        destructive_btn
    } else {
        accent_btn
    };
    let buttons = row()
        .w_full()
        .gap(8.)
        .child(spacer())
        .child(
            secondary_btn(&format!("{key}-cancel"), None, "Cancel", t)
                .on_press(move |s: &mut S| cancel(s)),
        )
        .child(action(&format!("{key}-confirm"), None, confirm_label, t).on_press(on_confirm));
    let body = col()
        .role("alertdialog")
        .label(title)
        .w_full()
        .gap(10.)
        .child(label_wrap(title, theme::HEADLINE, t.text))
        .child(label_wrap(message, theme::BODY, t.text2))
        .child(buttons);
    modal_sheet_dismiss(key, 380., body, t, move |s: &mut S| dismiss(s))
}
