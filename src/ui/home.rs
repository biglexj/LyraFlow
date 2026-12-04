use crate::features::coordinator::DictationState;
use crate::ui::{app::{ActiveDialog, LyraFlowApp}, icons::{IconType, lyra_icon}, theme::Palette, widgets::*};
use gpui::{App, ClickEvent, Context, ExternalPaths, FontWeight, Window, div, prelude::*, px, rgb, rgba};

impl LyraFlowApp {
    pub(crate) fn render_home(
        &self,
        viewport: gpui::Size<gpui::Pixels>,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let listening = self.dictation_state.is_listening();
        let attempt_failed = self.dictation_state.is_attempt_failed();
        let processing = self.dictation_state.is_processing();
        let wide = viewport.width >= px(720.);
        let available_height = if wide {
            f32::from(viewport.height)
        } else {
            (f32::from(viewport.height) - 76.0).max(320.0)
        };
        let compact = available_height < 680.0;
        let viz_height = ((available_height - 540.0) * 0.16 + 44.0).clamp(44.0, 76.0);
        let button_height = if compact { 44.0 } else { 48.0 };
        let hero_gap = if compact { 8.0 } else { 10.0 };
        let hero_py = if compact { 12.0 } else { 16.0 };
        let outer_pad = if compact { 16.0 } else { 18.0 };
        let outer_gap = if compact { 10.0 } else { 12.0 };

        let subtitle = match &self.dictation_state {
            DictationState::Listening => {
                "Habla con naturalidad. LyraFlow se encarga del resto.".to_string()
            }
            DictationState::Transcribing {
                model,
                attempt,
                max_attempts,
            } => format!("Procesando con {model} (intento {attempt} de {max_attempts})…"),
            DictationState::AttemptFailed {
                attempt,
                max_attempts,
            } => format!("Reintentando ({attempt}/{max_attempts})…"),
            _ => format!(
                "Pulsa {} o arrastra un archivo de audio o imagen aquí.",
                self.prefs.shortcut.label()
            ),
        };

        let (badge_bg, badge_icon) = if aurora {
            (rgb(palette.selection), rgb(palette.accent_foreground))
        } else {
            (
                rgb(palette.primary_container),
                rgb(palette.on_primary_container),
            )
        };

        let bars = 17usize;
        let visualizer = div()
            .w_full()
            .h(px(viz_height))
            .px_4()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .children((0..bars).map(|index| {
                let pulse = ((self.wave_phase + index as f32 * 0.72).sin() + 1.0) / 2.0;
                let energy = if attempt_failed {
                    0.28 + 0.52 * pulse
                } else if listening {
                    0.12 + self.peak.max(0.08) * 0.88 * pulse
                } else if processing {
                    0.24 + 0.68 * pulse
                } else {
                    0.18 + 0.08 * (index as f32).sin().max(0.0)
                };
                let color = if attempt_failed {
                    rgb(palette.error)
                } else if listening || processing {
                    rgb(palette.meter)
                } else {
                    rgb(palette.border_subtle)
                };
                div()
                    .w(px(10.))
                    .h(px((viz_height * energy).max(8.0)))
                    .rounded_full()
                    .bg(color)
            }));

        let ws_guard = self.whisper_state.lock().ok();
        let whisper_available = ws_guard.as_ref().map(|w| w.available).unwrap_or(false);
        let whisper_detail_str = ws_guard
            .as_ref()
            .map(|w| w.detail.clone())
            .unwrap_or_else(|| "Clic para instalar Whisper local".into());
        let whisper_downloading = ws_guard.as_ref().map(|w| w.downloading).unwrap_or(false);
        let whisper_progress = ws_guard.as_ref().and_then(|w| w.progress);
        drop(ws_guard);

        let provider = self.prefs.provider;
        let has_key = !self.api_key.trim().is_empty();
        let provider_title = if self.prefs.provider_enabled {
            provider.label().to_string()
        } else {
            format!("{} (Desactivado)", provider.label())
        };
        let provider_detail = if !self.prefs.provider_enabled {
            "Dictado por nube desactivado".to_string()
        } else if !has_key {
            "Añade tu API key para escanear".to_string()
        } else if self.prefs.model.trim().is_empty() {
            "Pulsa para escanear o elegir modelo".to_string()
        } else {
            self.prefs.model.clone()
        };

        let whisper_title = if self.prefs.whisper_enabled {
            "Whisper local"
        } else {
            "Whisper local (Desactivado)"
        };
        let whisper_detail = if !self.prefs.whisper_enabled {
            "Dictado offline desactivado".to_string()
        } else {
            whisper_detail_str
        };

        let completed = match &self.dictation_state {
            DictationState::Completed { refined_text, .. } => Some(refined_text.clone()),
            _ => None,
        };
        let failed_msg = match &self.dictation_state {
            DictationState::Failed(msg) => Some(msg.clone()),
            _ => None,
        };
        let result_text = if let Some(ref text) = completed {
            if text.trim().is_empty() {
                "No se detectó voz clara.".to_string()
            } else {
                text.clone()
            }
        } else if let Some(ref msg) = failed_msg {
            msg.clone()
        } else {
            "Tu transcripción aparecerá aquí.".to_string()
        };

        let can_inject = completed.as_ref().is_some_and(|t| !t.trim().is_empty());
        let can_refine = self.whisper_result_text().is_some();
        let refining = self.is_refining_last_result();
        let can_start_refinement = !self.is_refining();
        let can_clear = self.dictation_state != DictationState::Idle;
        let record_enabled = !processing
            && (listening
                || (self.prefs.provider_enabled && has_key && !self.prefs.model.trim().is_empty())
                || (self.prefs.whisper_enabled && whisper_available));

        let active_quota = self
            .quota_exhaustion
            .as_ref()
            .filter(|q| q.is_active_for(self.prefs.provider, &self.prefs.model))
            .cloned();

        let hero_card = div()
            .w_full()
            .flex_1()
            .min_h(px(250.))
            .rounded_3xl()
            .border_1()
            .border_color(rgb(palette.border_subtle))
            .bg(rgb(palette.surface_card))
            .px_6()
            .py(px(hero_py))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(hero_gap));

        let result_card = div()
            .w_full()
            .flex_shrink_0()
            .rounded_3xl()
            .border_1()
            .border_color(rgb(palette.border_subtle))
            .bg(rgba(palette.surface_muted))
            .px_5()
            .py(px(12.))
            .flex()
            .flex_col()
            .gap(px(6.));

        let inject_btn = {
            let (bg, text) = if can_inject {
                (
                    rgb(palette.secondary_container),
                    rgb(palette.on_secondary_container),
                )
            } else {
                (
                    rgb(palette.disabled_surface),
                    rgb(palette.disabled_foreground),
                )
            };
            let mut btn = div()
                .id("inject-result")
                .h(px(32.))
                .px_3()
                .rounded_xl()
                .bg(bg)
                .text_color(text)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.))
                .track_focus(&self.controls.inject_result)
                .tab_stop(true)
                .focus(|style| style.border_1().border_color(rgb(palette.focus_ring)))
                .child(lyra_icon(IconType::Copy, 14.0, text))
                .child("Insertar");
            if can_inject {
                btn = btn
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(palette.surface_hover)))
                    .on_click(cx.listener(|view, _, _, cx| view.inject_last_result(cx)));
            }
            btn
        };

        let clear_btn = {
            let text = if can_clear {
                rgb(palette.foreground)
            } else {
                rgb(palette.disabled_foreground)
            };
            let mut btn = div()
                .id("clear-result")
                .h(px(32.))
                .px_3()
                .rounded_xl()
                .border_1()
                .border_color(rgb(if can_clear {
                    palette.outline
                } else {
                    palette.border_subtle
                }))
                .text_color(text)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.))
                .track_focus(&self.controls.clear_result)
                .tab_stop(true)
                .focus(|style| style.border_color(rgb(palette.focus_ring)))
                .child(lyra_icon(IconType::Clear, 14.0, text))
                .child("Limpiar");
            if can_clear {
                btn = btn
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(palette.surface_hover)))
                    .on_click(cx.listener(|view, _, _, cx| view.clear_result(cx)));
            }
            btn
        };

        let refine_btn = div()
            .id("refine-result")
            .h(px(32.))
            .px_3()
            .rounded_xl()
            .border_1()
            .border_color(rgb(palette.border_subtle))
            .text_color(rgb(if can_start_refinement {
                palette.foreground
            } else {
                palette.disabled_foreground
            }))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .flex()
            .items_center()
            .when(can_start_refinement, |btn| {
                btn.cursor_pointer()
                    .track_focus(&self.controls.refine_result)
                    .tab_stop(true)
                    .hover(|style| style.bg(rgb(palette.surface_hover)))
                    .focus(|style| style.border_color(rgb(palette.focus_ring)))
                    .on_click(cx.listener(|view, _, _, cx| view.refine_last_result(cx)))
                    .on_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, _, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            cx.stop_propagation();
                            view.refine_last_result(cx);
                        }
                    }))
            })
            .child(if refining { "Refinando…" } else { "Refinar" });

        let mut retry_buttons = Vec::new();
        if failed_msg.is_some() && self.last_request.is_some() {
            retry_buttons.push(
                div()
                    .id("retry-provider")
                    .cursor_pointer()
                    .h(px(32.))
                    .px_3()
                    .rounded_xl()
                    .bg(rgb(palette.secondary_container))
                    .text_color(rgb(palette.on_secondary_container))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .flex()
                    .items_center()
                    .hover(|s| s.bg(rgb(palette.surface_hover)))
                    .on_click(cx.listener(|view, _, _, cx| {
                        if let Some(req) = view.last_request.clone() {
                            view.quota_exhaustion = None;
                            view.launch_transcription(req, false);
                            cx.notify();
                        }
                    }))
                    .child(format!("Reintentar {}", provider.label()))
                    .into_any_element(),
            );
            if whisper_available {
                retry_buttons.push(
                    div()
                        .id("retry-whisper")
                        .cursor_pointer()
                        .h(px(32.))
                        .px_3()
                        .rounded_xl()
                        .bg(rgb(palette.secondary_container))
                        .text_color(rgb(palette.on_secondary_container))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex()
                        .items_center()
                        .hover(|s| s.bg(rgb(palette.surface_hover)))
                        .on_click(cx.listener(|view, _, _, cx| {
                            if let Some(req) = view.last_request.clone() {
                                view.launch_transcription(req, true);
                                cx.notify();
                            }
                        }))
                        .child("Reintentar con Whisper")
                        .into_any_element(),
                );
            }
        }

        let record_btn = {
            let (bg, text) = if record_enabled {
                (rgb(palette.accent), rgb(palette.on_accent))
            } else {
                (
                    rgb(palette.disabled_surface),
                    rgb(palette.disabled_foreground),
                )
            };
            let mut btn = div()
                .id("record")
                .flex_1()
                .h(px(button_height))
                .rounded_2xl()
                .bg(bg)
                .text_color(text)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .flex()
                .items_center()
                .justify_center()
                .track_focus(&self.controls.record)
                .tab_stop(true)
                .focus(|style| style.border_1().border_color(rgb(palette.focus_ring)))
                .child(if processing {
                    "Procesando…"
                } else if listening {
                    "Terminar y transcribir"
                } else {
                    "Comenzar dictado"
                });
            if record_enabled {
                btn = btn
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(palette.accent_hover)))
                    .active(|style| style.bg(rgb(palette.accent_pressed)))
                    .on_click(cx.listener(|view, _, _, cx| view.toggle_dictation(cx)));
            }
            btn
        };

        div()
            .id("home-scroll")
            .size_full()
            .overflow_y_scroll()
            .on_drop::<ExternalPaths>(cx.listener(|view, paths: &ExternalPaths, _, cx| {
                view.handle_dropped_files(paths.paths(), cx);
            }))
            .child(
                div()
                    .w_full()
                    .min_h(px(available_height))
                    .p(px(outer_pad))
                    .flex()
                    .flex_col()
                    .gap(px(outer_gap))
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_3xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette.foreground))
                                    .child("Tu voz, ya bien escrita"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(palette.secondary_foreground))
                                    .child(self.platform_subtitle()),
                            ),
                    )
                    .when_some(active_quota, |col, quota| {
                        let fallback_active = self.prefs.whisper_enabled && whisper_available;
                        col.child(
                            div()
                                .w_full()
                                .flex_shrink_0()
                                .rounded_2xl()
                                .bg(rgb(palette.error_container))
                                .text_color(rgb(palette.on_error_container))
                                .p_4()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(lyra_icon(
                                    IconType::Settings,
                                    22.0,
                                    rgb(palette.on_error_container),
                                ))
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
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(format!("⚠️ Cuota de {} agotada", quota.source())),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .child(if fallback_active {
                                                    "Transcripción autónoma con Whisper local activa. Las siguientes peticiones se procesarán localmente."
                                                } else {
                                                    "Actualiza tu API Key o elige otro proveedor o modelo para reanudar la transcripción en la nube."
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("quota-update-key")
                                        .cursor_pointer()
                                        .flex_shrink_0()
                                        .px_3()
                                        .py_2()
                                        .rounded_xl()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .hover(|s| s.bg(rgb(palette.surface_hover)))
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.dialog_api_key_field.value = view.api_key.clone();
                                            view.active_dialog = ActiveDialog::ApiKey;
                                            cx.notify();
                                        }))
                                        .child("Actualizar Key"),
                                ),
                        )
                    })
                    .child(
                        hero_card
                            .child(
                                div()
                                    .rounded_2xl()
                                    .bg(badge_bg)
                                    .p(px(if compact { 10.0 } else { 12.0 }))
                                    .child(lyra_icon(
                                        IconType::Mic,
                                        if compact { 28.0 } else { 32.0 },
                                        badge_icon,
                                    )),
                            )
                            .child(
                                div()
                                    .text_2xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette.foreground))
                                    .child(status_title(&self.dictation_state)),
                            )
                            .child(
                                div()
                                    .max_w_full()
                                    .text_sm()
                                    .text_color(rgb(palette.secondary_foreground))
                                    .child(subtitle),
                            )
                            .child(
                                div()
                                    .h(px(20.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette.accent_foreground))
                                    .when(self.seconds > 0.0 || listening, |el| {
                                        el.child(format!(
                                            "{} · {}",
                                            if listening {
                                                "Grabando"
                                            } else {
                                                "Audio capturado"
                                            },
                                            format_duration(self.seconds)
                                        ))
                                    }),
                            )
                            .child(visualizer)
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .gap_3()
                                    .child(record_btn)
                                    .when(listening || processing, |row| {
                                        row.child(
                                            div()
                                                .id("cancel")
                                                .cursor_pointer()
                                                .px_5()
                                                .h(px(button_height))
                                                .rounded_2xl()
                                                .border_1()
                                                .border_color(rgb(palette.control_border))
                                                .bg(rgb(palette.surface))
                                                .text_color(rgb(palette.foreground))
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .track_focus(&self.controls.cancel)
                                                .tab_stop(true)
                                                .hover(|style| style.bg(rgb(palette.surface_hover)))
                                                .active(|style| {
                                                    style.bg(rgb(palette.surface_pressed))
                                                })
                                                .focus(|style| {
                                                    style.border_color(rgb(palette.focus_ring))
                                                })
                                                .on_click(cx.listener(|view, _, window, cx| {
                                                    view.cancel_dictation(Some(window), cx)
                                                }))
                                                .child("Cancelar"),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        result_card
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .child(
                                        div()
                                            .text_xl()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(palette.foreground))
                                            .child("Último resultado"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .flex_wrap()
                                            .gap_2()
                                            .children(retry_buttons)
                                            .child(inject_btn)
                                            .when(can_refine, |row| row.child(refine_btn))
                                            .child(clear_btn),
                                    ),
                            )
                            .child(
                                div()
                                    .id("result-text-scroll")
                                    .w_full()
                                    .min_h(px(20.))
                                    .max_h(px(if compact { 52.0 } else { 68.0 }))
                                    .overflow_y_scroll()
                                    .text_sm()
                                    .text_color(rgb(if failed_msg.is_some() {
                                        palette.error
                                    } else {
                                        palette.foreground
                                    }))
                                    .child(result_text),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .gap_3()
                            .child(self.render_status_card(
                                "status-provider",
                                provider_title,
                                provider_detail,
                                self.prefs.provider_enabled && has_key && !self.prefs.model.trim().is_empty(),
                                None,
                                palette,
                                cx.listener(|view, _, _, cx| {
                                    if view.api_key.trim().is_empty() {
                                        view.dialog_api_key_field.value = view.api_key.clone();
                                        view.active_dialog = ActiveDialog::ApiKey;
                                    } else {
                                        view.active_dialog = ActiveDialog::ModelSelector;
                                    }
                                    cx.notify();
                                }),
                            ))
                            .child(self.render_status_card(
                                "status-whisper",
                                whisper_title.into(),
                                whisper_detail,
                                self.prefs.whisper_enabled && whisper_available,
                                whisper_progress,
                                palette,
                                cx.listener(move |view, _, _, cx| {
                                    if !whisper_downloading {
                                        view.active_dialog = ActiveDialog::WhisperSelector;
                                        cx.notify();
                                    }
                                }),
                            )),
                    ),
            )
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::ui) fn render_status_card(
        &self,
        id: &'static str,
        title: String,
        detail: String,
        available: bool,
        progress: Option<f32>,
        palette: &Palette,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .cursor_pointer()
            .flex_1()
            .min_w_0()
            .rounded_2xl()
            .border_1()
            .border_color(rgb(palette.border_subtle))
            .bg(rgba(palette.surface_muted_strong))
            .px_4()
            .py_3()
            .flex()
            .flex_row()
            .items_center()
            .gap_3()
            .hover(|style| style.bg(rgb(palette.surface_hover)))
            .on_click(on_click)
            .child(
                div()
                    .size(px(10.))
                    .rounded_full()
                    .flex_shrink_0()
                    .bg(rgb(if available {
                        palette.secondary
                    } else {
                        palette.tertiary
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.foreground))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(palette.secondary_foreground))
                            .child(detail),
                    )
                    .when_some(progress, |col, pct| {
                        let clamped = pct.clamp(0.0, 1.0);
                        col.child(
                            div()
                                .w_full()
                                .h(px(4.))
                                .mt_1()
                                .rounded_full()
                                .bg(rgb(palette.border_subtle))
                                .child(
                                    div()
                                        .h_full()
                                        .w(gpui::relative(clamped))
                                        .rounded_full()
                                        .bg(rgb(palette.secondary)),
                                ),
                        )
                    }),
            )
    }
}
