use crate::platform::preferences::{self, AiProvider, SystemPromptMode, WhisperLanguage};
use crate::ui::{app::{ActiveDialog, LyraFlowApp}, text_input::render_text_field, theme::Palette, widgets::*};
use gpui::{Context, FontWeight, Window, div, prelude::*, px, rgb};

impl LyraFlowApp {

    pub(in crate::ui) fn render_settings_models(
        &self,
        two_columns: bool,
        aurora: bool,
        palette: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let provider = self.prefs.provider;
        let has_key = !self.api_key.trim().is_empty();
        let available_models = self.prefs.available_models(provider);
        let model_dirty = !self.model_field.value.trim().is_empty()
            && self.model_field.value.trim() != self.prefs.model.trim();

        let connection_section = settings_section(
            "Conexión",
            "Proveedor y credenciales de acceso.",
            palette,
            [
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
                        [
                            AiProvider::Gemini,
                            AiProvider::OpenAiCompatible,
                            AiProvider::MiniMax,
                        ]
                        .map(|option| {
                            filter_chip(
                                format!("provider-{}", option.id()),
                                option.label(),
                                provider == option,
                                aurora,
                                palette,
                                cx.listener(move |view, _, _, cx| {
                                    view.select_provider(option, cx);
                                }),
                            )
                        }),
                    )
                    .into_any_element(),
                render_text_field(
                    "settings-api-key",
                    &format!("Clave API de {}", provider.label()),
                    "Pega aquí tu clave de API",
                    &self.api_key_field,
                    true,
                    true,
                    false,
                    Some("Pegar clave API desde el portapapeles"),
                    palette,
                    window,
                    cx.listener(|view, event, _, cx| {
                        if view.api_key_field.handle_key_down(event, false, cx) {
                            let val = view.api_key_field.value.clone();
                            view.update_api_key(val, cx);
                        }
                        cx.stop_propagation();
                    }),
                    Some(Box::new(cx.listener(|view, _, _, cx| {
                        view.api_key_field.revealed = !view.api_key_field.revealed;
                        cx.notify();
                    }))),
                    Some(Box::new(cx.listener(|view, _, _, cx| {
                        if let Some(item) = cx.read_from_clipboard()
                            && let Some(text) = item.text()
                        {
                            let clean = text.replace(['\r', '\n'], "");
                            view.update_api_key(clean, cx);
                        }
                    }))),
                )
                .into_any_element(),
                div()
                    .text_xs()
                    .text_color(rgb(palette.secondary_foreground))
                    .child("La clave se guarda cifrada con DPAPI para tu usuario de Windows.")
                    .into_any_element(),
                if provider == AiProvider::OpenAiCompatible || provider == AiProvider::MiniMax {
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(render_text_field(
                            "settings-endpoint",
                            "URL completa del endpoint",
                            provider.default_endpoint(),
                            &self.endpoint_field,
                            false,
                            has_key,
                            false,
                            Some("Pegar URL del endpoint desde el portapapeles"),
                            palette,
                            window,
                            cx.listener(|view, event, _, cx| {
                                if view.endpoint_field.handle_key_down(event, false, cx) {
                                    view.prefs.endpoint = view.endpoint_field.value.clone();
                                    view.save_prefs(cx);
                                }
                                cx.stop_propagation();
                            }),
                            None,
                            Some(Box::new(cx.listener(|view, _, _, cx| {
                                if let Some(item) = cx.read_from_clipboard()
                                    && let Some(text) = item.text()
                                {
                                    let clean = text.replace(['\r', '\n'], "");
                                    view.endpoint_field.value = clean.clone();
                                    view.prefs.endpoint = clean;
                                    view.save_prefs(cx);
                                }
                            }))),
                        ))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette.secondary_foreground))
                                .child(if provider == AiProvider::MiniMax {
                                    "URL base del servicio de MiniMax."
                                } else {
                                    "El endpoint y el modelo deben admitir audio mediante Chat Completions."
                                }),
                        )
                        .into_any_element()
                } else {
                    div().into_any_element()
                },
            ],
        );

        let model_section = settings_section(
            "Modelo",
            "Escanea o selecciona el modelo del proveedor conectado.",
            palette,
            [
                render_text_field(
                    "settings-model",
                    "Identificador del modelo",
                    "Escanea o pega el ID del modelo",
                    &self.model_field,
                    false,
                    has_key,
                    false,
                    Some("Pegar identificador del modelo desde el portapapeles"),
                    palette,
                    window,
                    cx.listener(|view, event, _, cx| {
                        if view.model_field.handle_key_down(event, false, cx) {
                            cx.notify();
                        }
                        cx.stop_propagation();
                    }),
                    None,
                    Some(Box::new(cx.listener(|view, _, _, cx| {
                        if let Some(item) = cx.read_from_clipboard()
                            && let Some(text) = item.text()
                        {
                            view.model_field.value = text.replace(['\r', '\n'], "");
                            cx.notify();
                        }
                    }))),
                )
                .into_any_element(),
                div()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child({
                        let enabled = has_key && model_dirty;
                        let mut btn = div()
                            .id("save-model-btn")
                            .px_4()
                            .py_2()
                            .rounded_full()
                            .bg(rgb(if enabled {
                                palette.accent
                            } else {
                                palette.disabled_surface
                            }))
                            .text_color(rgb(if enabled {
                                palette.on_accent
                            } else {
                                palette.disabled_foreground
                            }))
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Guardar modelo");
                        if enabled {
                            btn = btn
                                .cursor_pointer()
                                .hover(|s| s.bg(rgb(palette.accent_hover)))
                                .on_click(cx.listener(|view, _, _, cx| {
                                    let target = view.model_field.value.trim().to_string();
                                    if !target.is_empty() {
                                        view.prefs.model = target.clone();
                                        view.model_field.value = target.clone();
                                        view.show_toast(format!("Modelo guardado: {target}"));
                                        view.save_prefs(cx);
                                    }
                                }));
                        }
                        btn
                    })
                    .when(!available_models.is_empty(), |row| {
                        row.child(
                            div()
                                .id("open-models-modal")
                                .cursor_pointer()
                                .px_3()
                                .py_2()
                                .rounded_full()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette.accent_foreground))
                                .hover(|s| s.bg(rgb(palette.surface_hover)))
                                .on_click(cx.listener(|view, _, _, cx| {
                                    view.active_dialog = ActiveDialog::ModelSelector;
                                    cx.notify();
                                }))
                                .child(format!("Ver modelos ({})", available_models.len())),
                        )
                    })
                    .child({
                        let enabled = has_key && !self.is_scanning_models;
                        let mut btn = div()
                            .id("scan-models-btn")
                            .px_3()
                            .py_2()
                            .rounded_full()
                            .text_sm()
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
                                    view.active_dialog = ActiveDialog::ModelSelector;
                                    view.scan_models(false, None);
                                    cx.notify();
                                }));
                        }
                        btn
                    })
                    .into_any_element(),
                if !has_key {
                    div()
                        .text_xs()
                        .text_color(rgb(palette.accent_foreground))
                        .child("Añade tu clave en Conexión para escanear o elegir modelos.")
                        .into_any_element()
                } else {
                    div().into_any_element()
                },
            ],
        );

        let effective_mode = if !has_key {
            SystemPromptMode::Literal
        } else {
            self.prefs.prompt_mode
        };

        let transcription_section = settings_section(
            "Transcripción",
            "Modo de dictado, instrucciones y motor local.",
            palette,
            [
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(palette.foreground))
                    .child("Modo de transcripción")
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
                        [
                            SystemPromptMode::Smart,
                            SystemPromptMode::Literal,
                            SystemPromptMode::Custom,
                        ]
                        .map(|mode| {
                            let enabled = has_key || mode == SystemPromptMode::Literal;
                            filter_chip(
                                format!("prompt-{}", mode.id()),
                                mode.label(),
                                effective_mode == mode,
                                aurora,
                                palette,
                                cx.listener(move |view, _, _, cx| {
                                    if !enabled {
                                        return;
                                    }
                                    view.prefs.prompt_mode = mode;
                                    match mode {
                                        SystemPromptMode::Smart => {
                                            view.prefs.system_prompt =
                                                preferences::DEFAULT_SYSTEM_PROMPT.to_string();
                                        }
                                        SystemPromptMode::Literal => {
                                            view.prefs.system_prompt =
                                                preferences::LITERAL_SYSTEM_PROMPT.to_string();
                                        }
                                        SystemPromptMode::Custom => {
                                            if view.prefs.system_prompt
                                                == preferences::DEFAULT_SYSTEM_PROMPT
                                                || view.prefs.system_prompt
                                                    == preferences::LITERAL_SYSTEM_PROMPT
                                            {
                                                view.prefs.system_prompt.clear();
                                            }
                                        }
                                    }
                                    view.prompt_field.value = view.prefs.system_prompt.clone();
                                    view.save_prefs(cx);
                                }),
                            )
                        }),
                    )
                    .into_any_element(),
                div()
                    .text_xs()
                    .text_color(rgb(palette.secondary_foreground))
                    .child(if has_key {
                        effective_mode.description()
                    } else {
                        "Añade una clave API en Conexión para activar el refinamiento con IA."
                    })
                    .into_any_element(),
                if has_key && effective_mode == SystemPromptMode::Custom {
                    div()
                        .w_full()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(render_text_field(
                            "settings-custom-prompt",
                            "Instrucciones personalizadas",
                            &format!("Ejemplo: {}", preferences::CUSTOM_SYSTEM_PROMPT_EXAMPLE),
                            &self.prompt_field,
                            false,
                            true,
                            true,
                            Some("Pegar instrucciones desde el portapapeles"),
                            palette,
                            window,
                            cx.listener(|view, event, _, cx| {
                                if view.prompt_field.handle_key_down(event, true, cx) {
                                    view.prefs.system_prompt = view.prompt_field.value.clone();
                                    view.save_prefs(cx);
                                }
                                cx.stop_propagation();
                            }),
                            None,
                            Some(Box::new(cx.listener(|view, _, _, cx| {
                                if let Some(item) = cx.read_from_clipboard()
                                    && let Some(text) = item.text()
                                {
                                    view.prompt_field.value = text.clone();
                                    view.prefs.system_prompt = text;
                                    view.save_prefs(cx);
                                }
                            }))),
                        ))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette.secondary_foreground))
                                .child(format!(
                                    "Ejemplo sencillo: «{}»",
                                    preferences::CUSTOM_SYSTEM_PROMPT_EXAMPLE
                                )),
                        )
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap_4()
                                .child(
                                    div()
                                        .id("use-example-prompt")
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette.accent_foreground))
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.prefs.system_prompt =
                                                preferences::CUSTOM_SYSTEM_PROMPT_EXAMPLE
                                                    .to_string();
                                            view.prompt_field.value =
                                                view.prefs.system_prompt.clone();
                                            view.save_prefs(cx);
                                        }))
                                        .child("Usar ejemplo"),
                                )
                                .child(
                                    div()
                                        .id("reset-smart-prompt")
                                        .cursor_pointer()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette.secondary_foreground))
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.prefs.prompt_mode = SystemPromptMode::Smart;
                                            view.prefs.system_prompt =
                                                preferences::DEFAULT_SYSTEM_PROMPT.to_string();
                                            view.prompt_field.value =
                                                view.prefs.system_prompt.clone();
                                            view.save_prefs(cx);
                                        }))
                                        .child("Restablecer modo inteligente"),
                                ),
                        )
                        .into_any_element()
                } else {
                    div().into_any_element()
                },
                div()
                    .w_full()
                    .h(px(1.))
                    .bg(rgb(palette.border_subtle))
                    .into_any_element(),
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(palette.foreground))
                    .child("Idioma de Whisper local")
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
                    .children(WhisperLanguage::ALL.iter().copied().map(|lang| {
                        filter_chip(
                            format!("whisper-lang-{}", lang.code()),
                            lang.label(),
                            self.prefs.whisper_language == lang,
                            aurora,
                            palette,
                            cx.listener(move |view, _, _, cx| {
                                view.prefs.whisper_language = lang;
                                view.save_prefs(cx);
                            }),
                        )
                    }))
                    .into_any_element(),
                div()
                    .id("toggle-experimental")
                    .cursor_pointer()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette.accent_foreground))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.show_experimental = !view.show_experimental;
                        cx.notify();
                    }))
                    .child(if self.show_experimental {
                        "Ocultar opciones experimentales"
                    } else {
                        "Opciones experimentales"
                    })
                    .into_any_element(),
                if self.show_experimental {
                    switch_row(
                        "switch-whisper-llm",
                        "Whisper + Refinamiento por LLM (Experimental)",
                        "Utiliza Whisper local para transcribir audio a texto y luego procesa el resultado con un modelo LLM de texto para corregir formato y sintaxis.",
                        self.prefs.whisper_llm_refinement,
                        palette,
                        cx.listener(|view, _, _, cx| {
                            view.prefs.whisper_llm_refinement = !view.prefs.whisper_llm_refinement;
                            view.save_prefs(cx);
                        }),
                    )
                    .into_any_element()
                } else {
                    div().into_any_element()
                },
            ],
        );

        let left_column = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_4()
            .child(connection_section)
            .child(model_section);

        if two_columns {
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_row()
                .items_start()
                .gap_5()
                .child(div().flex_1().min_w_0().child(left_column))
                .child(div().flex_1().min_w_0().child(transcription_section))
                .into_any_element()
        } else {
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_4()
                .child(left_column)
                .child(transcription_section)
                .into_any_element()
        }
    }
}
