mod about_dialog;

use crate::features::providers::{self, WhisperModel};
use crate::platform::preferences::WhisperLanguage;
use crate::ui::{app::{ActiveDialog, LyraFlowApp}, text_input::render_text_field, theme::Palette, widgets::*};
use gpui::{Context, FontWeight, SharedString, Window, div, prelude::*, px, rgb, rgba};

impl LyraFlowApp {
    pub(crate) fn render_api_key_dialog(
        &self,
        aurora: bool,
        dark: bool,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let can_save = !self.dialog_api_key_field.value.trim().is_empty();
        div()
            .id("apikey-scrim")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p_5()
            .bg(rgba(modal_veil_color(aurora, dark)))
            .on_click(cx.listener(|view, _, _, cx| {
                cx.stop_propagation();
                view.active_dialog = ActiveDialog::None;
                cx.notify();
            }))
            .child(
                div()
                    .id("apikey-card")
                    .w(px(440.))
                    .max_w_full()
                    .rounded_3xl()
                    .bg(rgb(palette.surface_raised))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .shadow_lg()
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .occlude()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.foreground))
                            .child(format!("Conectar con {}", self.prefs.provider.label())),
                    )
                    .child(render_text_field(
                        "dialog-api-key",
                        "Clave de API",
                        "Pega aquí tu clave",
                        &self.dialog_api_key_field,
                        true,
                        true,
                        false,
                        Some("Pegar clave API desde el portapapeles"),
                        palette,
                        window,
                        cx.listener(|view, event, _, cx| {
                            if view.dialog_api_key_field.handle_key_down(event, false, cx) {
                                cx.notify();
                            }
                            cx.stop_propagation();
                        }),
                        Some(Box::new(cx.listener(|view, _, _, cx| {
                            view.dialog_api_key_field.revealed =
                                !view.dialog_api_key_field.revealed;
                            cx.notify();
                        }))),
                        Some(Box::new(cx.listener(|view, _, _, cx| {
                            if let Some(item) = cx.read_from_clipboard()
                                && let Some(text) = item.text()
                            {
                                view.dialog_api_key_field.value = text.replace(['\r', '\n'], "");
                                cx.notify();
                            }
                        }))),
                    ))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .justify_end()
                            .gap_2()
                            .child(
                                div()
                                    .id("apikey-cancel")
                                    .cursor_pointer()
                                    .px_4()
                                    .py_2()
                                    .rounded_xl()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette.secondary_foreground))
                                    .hover(|s| s.bg(rgb(palette.surface_hover)))
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.active_dialog = ActiveDialog::None;
                                        cx.notify();
                                    }))
                                    .child("Cancelar"),
                            )
                            .child({
                                let mut btn = div()
                                    .id("apikey-save")
                                    .px_4()
                                    .py_2()
                                    .rounded_xl()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if can_save {
                                        palette.accent_foreground
                                    } else {
                                        palette.disabled_foreground
                                    }))
                                    .child("Guardar");
                                if can_save {
                                    btn = btn
                                        .cursor_pointer()
                                        .hover(|s| s.bg(rgb(palette.surface_hover)))
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            let key = view.dialog_api_key_field.value.clone();
                                            view.active_dialog = ActiveDialog::None;
                                            view.update_api_key(key, cx);
                                        }));
                                }
                                btn
                            }),
                    ),
            )
    }

    pub(crate) fn render_model_selector_dialog(
        &self,
        viewport: gpui::Size<gpui::Pixels>,
        aurora: bool,
        dark: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let provider = self.prefs.provider;
        let models = self.prefs.available_models(provider);
        let is_enabled = self.prefs.provider_enabled;
        let (cols, modal_w, max_h) = model_grid_layout(
            models.len(),
            f32::from(viewport.width),
            f32::from(viewport.height),
        );
        let list_max_h = (max_h - 156.0).max(160.0);

        let rows: Vec<_> = models
            .chunks(cols)
            .enumerate()
            .map(|(row_idx, chunk)| {
                let mut cells = Vec::with_capacity(cols);
                for col_idx in 0..cols {
                    if let Some(model_id) = chunk.get(col_idx) {
                        let idx = row_idx * cols + col_idx;
                        let selected = is_enabled && *model_id == self.prefs.model;
                        let bg = if selected {
                            if aurora {
                                rgb(palette.selection)
                            } else {
                                rgb(palette.primary_container)
                            }
                        } else {
                            rgba(palette.surface_muted_strong)
                        };
                        let text = if selected && !aurora {
                            rgb(palette.on_primary_container)
                        } else {
                            rgb(palette.foreground)
                        };
                        let chosen = model_id.clone();
                        cells.push(
                            div()
                                .id(SharedString::from(format!("modelsel-opt-{idx}")))
                                .cursor_pointer()
                                .flex_1()
                                .min_w_0()
                                .rounded_xl()
                                .border_1()
                                .border_color(rgb(if selected {
                                    palette.accent_foreground
                                } else {
                                    palette.border_subtle
                                }))
                                .bg(bg)
                                .px_3()
                                .py(px(10.))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .hover(|s| s.bg(rgb(palette.surface_hover)))
                                .on_click(cx.listener(move |view, _, _, cx| {
                                    view.prefs.model = chosen.clone();
                                    view.prefs.provider_enabled = true;
                                    view.model_field.value = chosen.clone();
                                    view.active_dialog = ActiveDialog::None;
                                    view.save_prefs(cx);
                                }))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(text)
                                        .child(model_id.clone()),
                                )
                                .when(selected, |cell| {
                                    cell.child(
                                        div()
                                            .size(px(8.))
                                            .rounded_full()
                                            .flex_shrink_0()
                                            .bg(rgb(palette.accent_foreground)),
                                    )
                                })
                                .into_any_element(),
                        );
                    } else {
                        cells.push(div().flex_1().min_w_0().into_any_element());
                    }
                }
                div().w_full().flex().flex_row().gap_2().children(cells)
            })
            .collect();

        div()
            .id("modelsel-scrim")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p_5()
            .bg(rgba(modal_veil_color(aurora, dark)))
            .on_click(cx.listener(|view, _, _, cx| {
                cx.stop_propagation();
                view.active_dialog = ActiveDialog::None;
                cx.notify();
            }))
            .child(
                div()
                    .id("modelsel-card")
                    .w(px(modal_w))
                    .max_w(px((f32::from(viewport.width) * 0.70).max(340.0)))
                    .max_h(px(max_h))
                    .overflow_hidden()
                    .rounded_3xl()
                    .bg(rgb(palette.surface_raised))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .shadow_lg()
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .occlude()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .w_full()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette.foreground))
                                    .child(format!("Modelo de {}", provider.label())),
                            )
                            .child({
                                let enabled = !self.is_scanning_models && !self.api_key.trim().is_empty();
                                let mut btn = div()
                                    .id("modelsel-scan")
                                    .px_3()
                                    .py_1()
                                    .rounded_xl()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if enabled {
                                        palette.accent_foreground
                                    } else {
                                        palette.disabled_foreground
                                    }))
                                    .child(if self.is_scanning_models {
                                        "Escaneando…"
                                    } else {
                                        "Escanear"
                                    });
                                if enabled {
                                    btn = btn
                                        .cursor_pointer()
                                        .hover(|s| s.bg(rgb(palette.surface_hover)))
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.scan_models(false, None);
                                            cx.notify();
                                        }));
                                }
                                btn
                            }),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_sm()
                            .text_color(rgb(palette.secondary_foreground))
                            .child(if models.is_empty() {
                                "No hay modelos escaneados todavía. Pulsa «Escanear» para consultar la API.".to_string()
                            } else {
                                format!("Elige el modelo que procesará tu dictado ({} disponibles):", models.len())
                            }),
                    )
                    .when(!models.is_empty(), |col| {
                        col.child(
                            div()
                                .id("modelsel-list")
                                .w_full()
                                .max_h(px(list_max_h))
                                .overflow_y_scroll()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .children(rows),
                        )
                    })
                    .child(
                        div()
                            .w_full()
                            .flex_shrink_0()
                            .pt_2()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .id("modelsel-toggle")
                                    .cursor_pointer()
                                    .px_3()
                                    .py_2()
                                    .rounded_xl()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if is_enabled {
                                        palette.error
                                    } else {
                                        palette.accent_foreground
                                    }))
                                    .hover(|s| s.bg(rgb(palette.surface_hover)))
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.prefs.provider_enabled = !view.prefs.provider_enabled;
                                        view.active_dialog = ActiveDialog::None;
                                        view.save_prefs(cx);
                                    }))
                                    .child(if is_enabled {
                                        format!("Desactivar {}", provider.label())
                                    } else {
                                        format!("Activar {}", provider.label())
                                    }),
                            )
                            .child(
                                div()
                                    .id("modelsel-close")
                                    .cursor_pointer()
                                    .px_4()
                                    .py_2()
                                    .rounded_xl()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette.accent_foreground))
                                    .hover(|s| s.bg(rgb(palette.surface_hover)))
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.active_dialog = ActiveDialog::None;
                                        cx.notify();
                                    }))
                                    .child("Cerrar"),
                            ),
                    ),
            )
    }

    pub(crate) fn render_whisper_dialog(
        &self,
        aurora: bool,
        dark: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let ws = self.whisper_state.lock().ok();
        let current_model = ws.as_ref().and_then(|w| w.model);
        drop(ws);
        let is_enabled = self.prefs.whisper_enabled;
        let is_same = Some(self.selected_whisper_model) == current_model;

        div()
            .id("whisper-scrim")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p_5()
            .bg(rgba(modal_veil_color(aurora, dark)))
            .on_click(cx.listener(|view, _, _, cx| {
                cx.stop_propagation();
                view.active_dialog = ActiveDialog::None;
                cx.notify();
            }))
            .child(
                div()
                    .id("whisper-card")
                    .w(px(520.))
                    .max_w_full()
                    .rounded_3xl()
                    .bg(rgb(palette.surface_raised))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .shadow_lg()
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .occlude()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.foreground))
                            .child("Modelo de Whisper local"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.secondary_foreground))
                            .child("Idioma de transcripción:"),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap_1()
                            .children(WhisperLanguage::ALL.iter().copied().map(|lang| {
                                filter_chip(
                                    format!("wlang-{}", lang.code()),
                                    lang.label(),
                                    self.prefs.whisper_language == lang,
                                    aurora,
                                    palette,
                                    cx.listener(move |view, _, _, cx| {
                                        view.prefs.whisper_language = lang;
                                        view.save_prefs(cx);
                                    }),
                                )
                            })),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(palette.secondary_foreground))
                            .child(
                                "Elige la variante de Whisper que procesará tus dictados offline:",
                            ),
                    )
                    .child(div().w_full().flex().flex_col().gap_2().children(
                        WhisperModel::ALL.iter().copied().enumerate().map(|(i, m)| {
                            let selected = self.selected_whisper_model == m;
                            let active = is_enabled && Some(m) == current_model;
                            let bg = if selected {
                                if aurora {
                                    rgb(palette.selection)
                                } else {
                                    rgb(palette.primary_container)
                                }
                            } else {
                                rgba(palette.surface_muted_strong)
                            };
                            div()
                                .id(SharedString::from(format!("wmodel-{i}")))
                                .cursor_pointer()
                                .w_full()
                                .rounded_xl()
                                .border_1()
                                .border_color(rgb(if selected {
                                    palette.accent_foreground
                                } else {
                                    palette.border_subtle
                                }))
                                .bg(bg)
                                .p_3()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .hover(|s| s.bg(rgb(palette.surface_hover)))
                                .on_click(cx.listener(move |view, _, _, cx| {
                                    view.selected_whisper_model = m;
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .w_full()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(palette.foreground))
                                                .child(m.label()),
                                        )
                                        .when(active, |row| {
                                            row.child(
                                                div()
                                                    .rounded_lg()
                                                    .bg(rgb(palette.accent))
                                                    .text_color(rgb(palette.on_accent))
                                                    .px_2()
                                                    .py(px(1.))
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .child("Activo"),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(palette.secondary_foreground))
                                        .child(m.description()),
                                )
                        }),
                    ))
                    .child(
                        div()
                            .w_full()
                            .pt_2()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .id("whisper-toggle")
                                    .cursor_pointer()
                                    .px_3()
                                    .py_2()
                                    .rounded_xl()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if is_enabled {
                                        palette.error
                                    } else {
                                        palette.accent_foreground
                                    }))
                                    .hover(|s| s.bg(rgb(palette.surface_hover)))
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.prefs.whisper_enabled = !view.prefs.whisper_enabled;
                                        view.active_dialog = ActiveDialog::None;
                                        view.save_prefs(cx);
                                    }))
                                    .child(if is_enabled {
                                        "Desactivar Whisper"
                                    } else {
                                        "Activar Whisper"
                                    }),
                            )
                            .child(
                                div()
                                    .id("whisper-confirm")
                                    .cursor_pointer()
                                    .px_4()
                                    .py_2()
                                    .rounded_xl()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette.accent_foreground))
                                    .hover(|s| s.bg(rgb(palette.surface_hover)))
                                    .on_click(cx.listener(move |view, _, _, cx| {
                                        if !is_same {
                                            view.prefs.whisper_enabled = true;
                                            let model = view.selected_whisper_model;
                                            let shared = view.whisper_state.clone();
                                            std::thread::Builder::new()
                                                .name("lyraflow-whisper-install".into())
                                                .spawn(move || {
                                                    providers::install_whisper_blocking(
                                                        model, shared,
                                                    );
                                                })
                                                .ok();
                                            view.save_prefs(cx);
                                        }
                                        view.active_dialog = ActiveDialog::None;
                                        cx.notify();
                                    }))
                                    .child(if is_same { "Cerrar" } else { "Instalar" }),
                            ),
                    ),
            )
    }
}

pub(crate) fn model_grid_layout(count: usize, viewport_width: f32, viewport_height: f32) -> (usize, f32, f32) {
    let max_w = (viewport_width * 0.70).max(340.0);
    let max_h = (viewport_height * 0.80).max(280.0);
    if count <= 4 {
        let cols = if viewport_width < 520.0 || count <= 1 {
            1
        } else {
            2
        };
        let modal_w = max_w.min(480.0);
        (cols, modal_w, max_h)
    } else {
        let cols = if max_w >= 720.0 {
            4
        } else if max_w >= 520.0 {
            3
        } else if max_w >= 380.0 {
            2
        } else {
            1
        };
        (cols, max_w, max_h)
    }
}

