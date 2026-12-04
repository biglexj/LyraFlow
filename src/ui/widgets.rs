use crate::features::coordinator::DictationState;
use crate::platform::win::{KeyboardShortcut, ShortcutKey, ShortcutModifier};
use crate::ui::icons::IconType;
use crate::ui::theme::{Palette, ThemeMode};
use gpui::{App, ClickEvent, FontWeight, KeyDownEvent, SharedString, Window, WindowAppearance, div, prelude::*, px, rgb, rgba};
use std::collections::BTreeSet;

pub(in crate::ui) fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

pub(in crate::ui) fn mode_icon(mode: ThemeMode) -> IconType {
    match mode {
        ThemeMode::System => IconType::System,
        ThemeMode::Light => IconType::Sun,
        ThemeMode::Dark => IconType::Moon,
    }
}

pub(in crate::ui) fn format_duration(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    format!("{:02}:{:02}", total / 60, total % 60)
}

pub(in crate::ui) fn status_title(state: &DictationState) -> String {
    match state {
        DictationState::Idle => "Listo para escucharte".into(),
        DictationState::Listening => "Te estoy escuchando".into(),
        DictationState::Transcribing { .. } | DictationState::AttemptFailed { .. } => {
            "Dándole forma a tus ideas".into()
        }
        DictationState::Completed { elapsed_millis, .. } => {
            format!("Listo en {elapsed_millis} ms")
        }
        DictationState::Failed(_) => "Algo interrumpió el dictado".into(),
    }
}

pub(in crate::ui) fn map_shortcut_key(key: &str) -> Option<ShortcutKey> {
    match key.to_lowercase().as_str() {
        "space" => Some(ShortcutKey::Space),
        "a" => Some(ShortcutKey::A),
        "b" => Some(ShortcutKey::B),
        "c" => Some(ShortcutKey::C),
        "d" => Some(ShortcutKey::D),
        "e" => Some(ShortcutKey::E),
        "f" => Some(ShortcutKey::F),
        "g" => Some(ShortcutKey::G),
        "h" => Some(ShortcutKey::H),
        "i" => Some(ShortcutKey::I),
        "j" => Some(ShortcutKey::J),
        "k" => Some(ShortcutKey::K),
        "l" => Some(ShortcutKey::L),
        "m" => Some(ShortcutKey::M),
        "n" => Some(ShortcutKey::N),
        "o" => Some(ShortcutKey::O),
        "p" => Some(ShortcutKey::P),
        "q" => Some(ShortcutKey::Q),
        "r" => Some(ShortcutKey::R),
        "s" => Some(ShortcutKey::S),
        "t" => Some(ShortcutKey::T),
        "u" => Some(ShortcutKey::U),
        "v" => Some(ShortcutKey::V),
        "w" => Some(ShortcutKey::W),
        "x" => Some(ShortcutKey::X),
        "y" => Some(ShortcutKey::Y),
        "z" => Some(ShortcutKey::Z),
        "f1" => Some(ShortcutKey::F1),
        "f2" => Some(ShortcutKey::F2),
        "f3" => Some(ShortcutKey::F3),
        "f4" => Some(ShortcutKey::F4),
        "f5" => Some(ShortcutKey::F5),
        "f6" => Some(ShortcutKey::F6),
        "f7" => Some(ShortcutKey::F7),
        "f8" => Some(ShortcutKey::F8),
        "f9" => Some(ShortcutKey::F9),
        "f10" => Some(ShortcutKey::F10),
        "f11" => Some(ShortcutKey::F11),
        _ => None,
    }
}

pub(in crate::ui) fn key_down_to_shortcut(event: &KeyDownEvent) -> Option<KeyboardShortcut> {
    let key = map_shortcut_key(&event.keystroke.key)?;
    let mut modifiers = BTreeSet::new();
    if event.keystroke.modifiers.control {
        modifiers.insert(ShortcutModifier::Control);
    }
    if event.keystroke.modifiers.alt {
        modifiers.insert(ShortcutModifier::Alt);
    }
    if event.keystroke.modifiers.shift {
        modifiers.insert(ShortcutModifier::Shift);
    }
    if event.keystroke.modifiers.platform {
        modifiers.insert(ShortcutModifier::Windows);
    }
    Some(KeyboardShortcut { modifiers, key })
}


pub(in crate::ui) fn filter_chip(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    selected: bool,
    aurora: bool,
    palette: &Palette,
    listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let (bg, text, border) = if selected {
        if aurora {
            (
                rgb(palette.selection),
                rgb(palette.foreground),
                rgb(palette.accent_foreground),
            )
        } else {
            (
                rgb(palette.secondary_container),
                rgb(palette.on_secondary_container),
                rgb(palette.secondary),
            )
        }
    } else {
        (
            rgba(0x00000000),
            rgb(palette.secondary_foreground),
            rgb(palette.outline),
        )
    };
    div()
        .id(id.into())
        .cursor_pointer()
        .h(px(34.))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .whitespace_nowrap()
        .px_3()
        .rounded_lg()
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_sm()
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(text)
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .active(|style| style.bg(rgb(palette.surface_pressed)))
        .on_click(listener)
        .child(label.into())
}

pub(in crate::ui) fn settings_section(
    title: &'static str,
    supporting: &'static str,
    palette: &Palette,
    children: impl IntoIterator<Item = gpui::AnyElement>,
) -> impl IntoElement {
    div()
        .w_full()
        .min_w_0()
        .rounded_2xl()
        .border_1()
        .border_color(rgb(palette.border_subtle))
        .bg(rgba(palette.surface_muted))
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(palette.foreground))
                        .child(title),
                )
                .when(!supporting.is_empty(), |col| {
                    col.child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette.secondary_foreground))
                            .child(supporting),
                    )
                }),
        )
        .children(children)
}

pub(in crate::ui) fn switch_row(
    id: &'static str,
    title: &'static str,
    supporting: &'static str,
    checked: bool,
    palette: &Palette,
    listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let track_bg = if checked {
        rgb(palette.accent)
    } else {
        rgba(palette.surface_muted_strong)
    };
    let track_border = if checked {
        rgba(0x00000000)
    } else {
        rgb(palette.outline)
    };
    let knob_bg = if checked {
        rgb(palette.on_accent)
    } else {
        rgb(palette.outline)
    };
    div()
        .id(id)
        .cursor_pointer()
        .w_full()
        .py_1()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .on_click(listener)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(palette.foreground))
                        .child(title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.secondary_foreground))
                        .child(supporting),
                ),
        )
        .child(
            div()
                .w(px(46.))
                .h(px(26.))
                .flex_shrink_0()
                .rounded_full()
                .border_1()
                .border_color(track_border)
                .bg(track_bg)
                .px(px(3.))
                .flex()
                .items_center()
                .when(checked, |track| track.justify_end())
                .when(!checked, |track| track.justify_start())
                .child(
                    div()
                        .size(if checked { px(18.) } else { px(14.) })
                        .rounded_full()
                        .bg(knob_bg),
                ),
        )
}

pub(in crate::ui) fn modal_veil_color(aurora: bool, dark: bool) -> u32 {
    if dark {
        if aurora { 0x020908D4 } else { 0x141218D4 }
    } else if aurora {
        0xFAFFFDC7
    } else {
        0xF9F7FCC7
    }
}

