//! Reusable account, verification, service and device controls.
use crate::{
    ChildOpt, Theme, apple_card, flex_col, label, label_trunc, progress_bar, status_badge, theme,
    two_line_row,
};
use rune::{Autofill, Color, El, InputMode, TextEdit, Tx, col, el, row, text_input};

pub fn account_header(
    name: &str,
    email: &str,
    status: Option<El>,
    avatar_initials: &str,
    trailing: Option<El>,
    t: Theme,
) -> El {
    let avatar = el()
        .size(52., 52.)
        .radius(26.)
        .center()
        .fill(t.accent)
        .border(t.hair, t.art_border())
        .child(label(avatar_initials, theme::TITLE2, t.on_accent()));
    row()
        .w_full()
        .gap(13.)
        .center_y()
        .child(avatar)
        .child(
            flex_col()
                .gap(3.)
                .child(label_trunc(name, theme::TITLE2, t.text))
                .child(label_trunc(email, theme::SUBHEAD, t.text2))
                .child_opt(status),
        )
        .child_opt(trailing)
}

#[allow(clippy::too_many_arguments)]
pub fn service_card(
    title: &str,
    subtitle: &str,
    status_label: &str,
    status_color: Color,
    icon: El,
    primary_btn: El,
    secondary_btn: Option<El>,
    t: Theme,
) -> El {
    let header = two_line_row(
        Some(icon),
        title,
        subtitle,
        Some(status_badge(status_label, status_color, t)),
        t,
    );
    let actions = row()
        .w_full()
        .px(14.)
        .pb(14.)
        .gap(8.)
        .child(primary_btn)
        .child_opt(secondary_btn);
    apple_card(
        col().w_full().pt(4.).gap(4.).child(header).child(actions),
        t,
    )
}

fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).take(6).collect()
}

fn normalize(edit: &mut TextEdit) {
    if edit.text.len() > 6 || !edit.text.bytes().all(|b| b.is_ascii_digit()) {
        edit.amend_text(digits(&edit.text));
    }
}

/// One focus stop and one editable selection. A complete pasted code replaces
/// partial input. Enter submits only after all six digits have been entered.
pub fn verification_code_field<S: 'static>(
    key: &str,
    edit: &TextEdit,
    access: impl Fn(&mut S) -> &mut TextEdit + Clone + 'static,
    on_submit: impl Fn(&mut S, &mut Tx) + 'static,
    t: Theme,
) -> El {
    let paste = access.clone();
    let change = access.clone();
    let submit = access.clone();
    let input = text_input(edit, theme::MONO_CODE.tracking(8.))
        .key(key)
        .label("Six-digit verification code")
        .w_full()
        .single_line()
        .input_mode(InputMode::Numeric)
        .autofill(Autofill::OneTimeCode)
        .spellcheck(false)
        .placeholder("000000", t.text3)
        .color(t.text)
        .caret_color(t.accent_text)
        .on_edit(access)
        .on_input_paste(move |s: &mut S, content, _| {
            let code = digits(content.text());
            let field = paste(s);
            if code.len() == 6 {
                field.replace_text_recorded(code);
            } else if !code.is_empty() {
                field.paste(&code);
            }
            true
        })
        .on_input_change(move |s: &mut S, _| normalize(change(s)))
        .on_submit(move |s: &mut S, tx| {
            let field = submit(s);
            normalize(field);
            if field.text.len() == 6 {
                on_submit(s, tx);
            }
        });
    row()
        .w(174.)
        .h(48.)
        .px(15.)
        .center_y()
        .radius(12.)
        .continuous_corners()
        .fill(t.surface_alt)
        .border(
            if edit.focused { 1.5 } else { t.hair },
            if edit.focused { t.accent } else { t.sep },
        )
        .child(input)
}

pub fn storage_meter(used_bytes: u64, total_bytes: u64, title: &str, t: Theme) -> El {
    let fraction = if total_bytes == 0 {
        0.
    } else {
        (used_bytes as f64 / total_bytes as f64).min(1.) as f32
    };
    let color = if fraction >= 0.95 {
        t.red
    } else if fraction >= 0.8 {
        t.orange
    } else {
        t.accent
    };
    let value = if total_bytes == 0 {
        "—".to_owned()
    } else {
        format!("{:.0}%", fraction * 100.)
    };
    col()
        .w_full()
        .gap(6.)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.)
                .child(flex_col().child(label_trunc(title, theme::SMALL_STRONG, t.text)))
                .child(label(value, theme::NUM, t.text2)),
        )
        .child(progress_bar(fraction, color, t).label(title))
}

pub fn device_row(
    key: &str,
    icon: El,
    name: &str,
    detail: &str,
    trailing: Option<El>,
    t: Theme,
) -> El {
    two_line_row(Some(icon), name, detail, trailing, t).key(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typing_and_formatted_paste_keep_six_digits_in_one_field() {
        let mut edit = TextEdit::new("0a1 23-4567");
        normalize(&mut edit);
        assert_eq!(edit.text, "012345");
        assert_eq!(digits(" 123–456\n"), "123456");
        assert_eq!(digits("abc"), "");
    }

    #[test]
    fn rune_paste_replaces_partial_otp_and_preserves_leading_zero() {
        use rune::{Cx, Env, Runtime};
        let view = |s: &TextEdit, _: &mut Cx<TextEdit>| {
            let t = Theme::resolve(false, 1., theme::Accent::Blue);
            verification_code_field("otp", s, |s: &mut TextEdit| s, |_, _| {}, t)
        };
        let mut rt = Runtime::new(TextEdit::new("12"), view, (210., 72.), Env::new(false, 1.));
        rt.frame(0.);
        rt.click("otp");
        rt.frame(0.1);
        rt.paste("Code: 012-345");
        rt.frame(0.2);
        assert_eq!(rt.state.text, "012345");
        rt.paste("ignore");
        rt.frame(0.3);
        assert_eq!(rt.state.text, "012345");
    }
}
