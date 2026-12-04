mod models;

use crate::features::history;
use crate::platform::{preferences::HistoryRetention, win as platform_win};
use crate::ui::{app::{LyraFlowApp, SettingsTab, ShortcutCaptureTarget}, theme::{Palette, ThemeMode, ThemeName}, widgets::*};
use gpui::{Context, FocusHandle, FontWeight, Window, div, prelude::*, px, rgb, rgba};

impl LyraFlowApp {
    pub(crate) fn render_settings(
        &self,
        viewport: gpui::Size<gpui::Pixels>,
        aurora: bool,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let content_width = if viewport.width >= px(720.) {
            f32::from(viewport.width) - 98.0
        } else {
            f32::from(viewport.width)
        };
        let two_columns = content_width >= 720.0;

        let tab_button = |id: &'static str, tab: SettingsTab, label: &'static str| {
            let selected = self.settings_tab == tab;
            div()
                .id(id)
                .cursor_pointer()
                .flex_1()
                .py_3()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .border_b_2()
                .border_color(if selected {
                    rgb(palette.accent_foreground)
                } else {
                    rgba(0x00000000)
                })
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(if selected {
                    palette.accent_foreground
                } else {
                    palette.secondary_foreground
                }))
                .hover(|style| style.bg(rgb(palette.surface_hover)))
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.settings_tab = tab;
                    cx.notify();
                }))
                .child(label)
        };

        let header = div()
            .w_full()
            .px_6()
            .pt_6()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette.foreground))
                    .child("Ajustes"),
            )
            .child(
                div()
                    .w(px(260.))
                    .border_b_1()
                    .border_color(rgb(palette.border_subtle))
                    .flex()
                    .flex_row()
                    .child(tab_button("tab-general", SettingsTab::General, "General"))
                    .child(tab_button("tab-models", SettingsTab::Models, "Modelos")),
            );

        let body = if self.settings_tab == SettingsTab::General {
            self.render_settings_general(two_columns, aurora, palette, cx)
                .into_any_element()
        } else {
            self.render_settings_models(two_columns, aurora, palette, window, cx)
                .into_any_element()
        };

        div()
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(header)
            .child(
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .overflow_y_scroll()
                    .px_6()
                    .py_5()
                    .child(body),
            )
    }

    pub(in crate::ui) fn render_shortcut_recorder(
        &self,
        id: &'static str,
        target: ShortcutCaptureTarget,
        title: &'static str,
        current_label: String,
        focus: &FocusHandle,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let capturing = self.shortcut_capture == target;
        let feedback = self
            .shortcut_feedback
            .as_ref()
            .filter(|(t, _)| *t == target)
            .map(|(_, msg)| msg.clone());

        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(palette.foreground))
                    .child(title),
            )
            .child(
                div()
                    .w_full()
                    .py_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.foreground))
                            .child(current_label),
                    )
                    .child(
                        div()
                            .id(id)
                            .cursor_pointer()
                            .px_3()
                            .py(px(6.))
                            .rounded_xl()
                            .border_1()
                            .border_color(rgb(if capturing {
                                palette.focus_ring
                            } else {
                                palette.outline
                            }))
                            .bg(if capturing {
                                rgb(palette.selection)
                            } else {
                                rgba(0x00000000)
                            })
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.foreground))
                            .track_focus(focus)
                            .tab_stop(true)
                            .hover(|s| s.bg(rgb(palette.surface_hover)))
                            .on_click(cx.listener({
                                let focus = focus.clone();
                                move |view, _, window, cx| {
                                    view.shortcut_capture = target;
                                    view.shortcut_feedback = None;
                                    focus.focus(window);
                                    cx.notify();
                                }
                            }))
                            .on_key_down(cx.listener(move |view, event, _, cx| {
                                if view.shortcut_capture != target {
                                    return;
                                }
                                if let Some(candidate) = key_down_to_shortcut(event) {
                                    let conflict = match target {
                                        ShortcutCaptureTarget::Primary => {
                                            view.prefs.cancel_shortcut.conflicts_with(&candidate)
                                        }
                                        ShortcutCaptureTarget::Cancel => {
                                            view.prefs.shortcut.conflicts_with(&candidate)
                                        }
                                        ShortcutCaptureTarget::None => false,
                                    };
                                    let err = candidate
                                        .validation_error()
                                        .map(|s| s.to_string())
                                        .or_else(|| {
                                            if conflict {
                                                Some(
                                                    "Esa combinación ya la usa el otro atajo."
                                                        .into(),
                                                )
                                            } else {
                                                None
                                            }
                                        });
                                    if let Some(err_msg) = err {
                                        view.shortcut_feedback = Some((target, err_msg));
                                    } else {
                                        match target {
                                            ShortcutCaptureTarget::Primary => {
                                                view.prefs.shortcut = candidate;
                                            }
                                            ShortcutCaptureTarget::Cancel => {
                                                view.prefs.cancel_shortcut = candidate;
                                            }
                                            ShortcutCaptureTarget::None => {}
                                        }
                                        view.shortcut_capture = ShortcutCaptureTarget::None;
                                        view.shortcut_feedback =
                                            Some((target, "Atajo actualizado.".into()));
                                        view.restart_global_shortcuts();
                                        view.save_prefs(cx);
                                    }
                                } else {
                                    view.shortcut_feedback = Some((
                                        target,
                                        "Mantén 1 o 2 modificadores y pulsa una tecla principal."
                                            .into(),
                                    ));
                                }
                                cx.stop_propagation();
                                cx.notify();
                            }))
                            .child(if capturing {
                                "Pulsa las teclas…"
                            } else {
                                "Cambiar"
                            }),
                    ),
            )
            .when_some(feedback, |col, msg| {
                let ok = msg.contains("actualizado");
                col.child(
                    div()
                        .text_xs()
                        .text_color(rgb(if ok {
                            palette.secondary
                        } else {
                            palette.secondary_foreground
                        }))
                        .child(msg),
                )
            })
    }

    pub(in crate::ui) fn render_settings_general(
        &self,
        two_columns: bool,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let appearance_section = settings_section(
            "Apariencia",
            "",
            palette,
            [
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette.secondary_foreground))
                    .child("Tema de la aplicación")
                    .into_any_element(),
                div()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_start()
                    .gap_2()
                    .child(filter_chip(
                        "theme-aurora",
                        ThemeName::Aurora.label(),
                        self.prefs.appearance.theme == ThemeName::Aurora,
                        aurora,
                        palette,
                        cx.listener(|view, _, _, cx| view.set_theme(ThemeName::Aurora, cx)),
                    ))
                    .child(filter_chip(
                        "theme-classic",
                        ThemeName::Classic.label(),
                        self.prefs.appearance.theme == ThemeName::Classic,
                        aurora,
                        palette,
                        cx.listener(|view, _, _, cx| view.set_theme(ThemeName::Classic, cx)),
                    ))
                    .into_any_element(),
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette.secondary_foreground))
                    .child("Modo de color")
                    .into_any_element(),
                div()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_start()
                    .gap_2()
                    .children(
                        [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark].map(|mode| {
                            filter_chip(
                                format!("mode-{}", mode.id()),
                                mode.label(),
                                self.prefs.appearance.mode == mode,
                                aurora,
                                palette,
                                cx.listener(move |view, _, _, cx| view.set_mode(mode, cx)),
                            )
                        }),
                    )
                    .into_any_element(),
            ],
        );

        let history_section = settings_section(
            "Historial",
            "Se conserva al cerrar la app. Desactivarlo borra los dictados guardados.",
            palette,
            [div()
                .w_full()
                .min_w_0()
                .flex_shrink_0()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap_2()
                .children(
                    [
                        HistoryRetention::Disabled,
                        HistoryRetention::Hours24,
                        HistoryRetention::Hours48,
                        HistoryRetention::Hours72,
                    ]
                    .map(|period| {
                        filter_chip(
                            format!("history-{}", period.id()),
                            period.label(),
                            self.prefs.history_retention == period,
                            aurora,
                            palette,
                            cx.listener(move |view, _, _, cx| {
                                view.prefs.history_retention = period;
                                if let Ok(saved) =
                                    history::save_history(&view.history_entries, period.hours())
                                {
                                    view.history_entries = saved;
                                }
                                view.save_prefs(cx);
                            }),
                        )
                    }),
                )
                .into_any_element()],
        );

        let shortcuts_container = if two_columns {
            div().w_full().flex().flex_row().gap_5()
        } else {
            div().w_full().flex().flex_col().gap_3()
        }
        .child(self.render_shortcut_recorder(
            "shortcut-primary-btn",
            ShortcutCaptureTarget::Primary,
            "Iniciar y detener",
            self.prefs.shortcut.label(),
            &self.controls.shortcut_primary,
            palette,
            cx,
        ))
        .child(self.render_shortcut_recorder(
            "shortcut-cancel-btn",
            ShortcutCaptureTarget::Cancel,
            "Cancelar dictado",
            self.prefs.cancel_shortcut.label(),
            &self.controls.shortcut_cancel,
            palette,
            cx,
        ));

        let autostart_desc = if crate::platform::single_instance::is_dev_mode() {
            "Solo aplica a la versión instalada (desactivado en dev)."
        } else {
            "Se abre en el área de notificación."
        };
        let behavior_container = if two_columns {
            div().w_full().flex().flex_row().gap_5()
        } else {
            div().w_full().flex().flex_col().gap_3()
        }
        .child(div().flex_1().min_w_0().child(switch_row(
            "switch-auto-inject",
            "Insertar automáticamente",
            "Pega el resultado en la aplicación activa.",
            self.prefs.auto_inject,
            palette,
            cx.listener(|view, _, _, cx| {
                view.prefs.auto_inject = !view.prefs.auto_inject;
                view.save_prefs(cx);
            }),
        )))
        .child(div().flex_1().min_w_0().child(switch_row(
            "switch-autostart",
            "Iniciar con Windows",
            autostart_desc,
            self.prefs.launch_at_startup,
            palette,
            cx.listener(|view, _, _, cx| {
                view.prefs.launch_at_startup = !view.prefs.launch_at_startup;
                platform_win::set_auto_start_enabled(view.prefs.launch_at_startup);
                view.save_prefs(cx);
            }),
        )));

        let bottom_row = if two_columns {
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_start()
                .gap_5()
                .child(div().flex_1().min_w_0().child(appearance_section))
                .child(div().flex_1().min_w_0().child(history_section))
        } else {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(appearance_section)
                .child(history_section)
        };

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_4()
            .child(settings_section(
                "Control del dictado",
                "",
                palette,
                [
                    shortcuts_container.into_any_element(),
                    div()
                        .text_xs()
                        .text_color(rgb(palette.secondary_foreground))
                        .child("Combinaciones de 2 o 3 teclas. F12 y Windows + Espacio están reservados.")
                        .into_any_element(),
                ],
            ))
            .child(settings_section(
                "Comportamiento",
                "",
                palette,
                [behavior_container.into_any_element()],
            ))
            .child(bottom_row)
    }
}
