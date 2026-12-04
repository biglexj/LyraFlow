use crate::features::history;
use crate::ui::{app::LyraFlowApp, icons::{IconType, lyra_icon}, theme::Palette};
use gpui::{ClipboardItem, Context, FontWeight, SharedString, div, prelude::*, px, rgb, rgba};

impl LyraFlowApp {
    pub(crate) fn render_history(
        &self,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (badge_bg, badge_text) = if aurora {
            (rgb(palette.selection), rgb(palette.foreground))
        } else {
            (
                rgb(palette.primary_container),
                rgb(palette.on_primary_container),
            )
        };

        let header = div()
            .w_full()
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(palette.foreground))
                            .child("Historial de Transcripciones"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette.secondary_foreground))
                            .child("Recuperación rápida y copiado en 1-clic"),
                    ),
            )
            .when(!self.history_entries.is_empty(), |row| {
                row.child(
                    div()
                        .id("history-clear-all")
                        .cursor_pointer()
                        .px_3()
                        .py_2()
                        .rounded_xl()
                        .border_1()
                        .border_color(rgb(palette.outline))
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette.foreground))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .hover(|s| s.bg(rgb(palette.surface_hover)))
                        .on_click(cx.listener(|view, _, _, cx| {
                            if let Ok(saved) =
                                history::save_history(&[], view.prefs.history_retention.hours())
                            {
                                view.history_entries = saved;
                            }
                            cx.notify();
                        }))
                        .child(lyra_icon(IconType::Clear, 16.0, rgb(palette.foreground)))
                        .child("Limpiar todo"),
                )
            });

        let body = if self.history_entries.is_empty() {
            div()
                .flex_1()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(lyra_icon(
                    IconType::History,
                    48.0,
                    rgb(palette.secondary_foreground),
                ))
                .child(
                    div()
                        .text_base()
                        .text_color(rgb(palette.secondary_foreground))
                        .child("No hay transcripciones recientes"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.outline))
                        .child("Tus dictados procesados aparecerán aquí automáticamente."),
                )
                .into_any_element()
        } else {
            let can_start_refinement = !self.is_refining();
            let cards: Vec<_> = self
                .history_entries
                .iter()
                .enumerate()
                .map(|(idx, entry)| {
                    let entry_id = entry.id.clone();
                    let refine_id = entry.id.clone();
                    let text_to_copy = entry.display_text().to_string();
                    let can_refine = entry.whisper_text().is_some();
                    let refining = self.is_refining_history_entry(&entry.id);
                    let provider_label = if entry.provider_name.trim().is_empty() {
                        "Transcripción".to_string()
                    } else {
                        entry.provider_name.clone()
                    };
                    div()
                        .w_full()
                        .rounded_2xl()
                        .border_1()
                        .border_color(rgb(palette.border_subtle))
                        .bg(rgba(palette.surface_muted))
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .rounded_lg()
                                        .bg(badge_bg)
                                        .px_2()
                                        .py_1()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(badge_text)
                                        .child(provider_label),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!("history-del-{idx}")))
                                        .cursor_pointer()
                                        .p_2()
                                        .rounded_lg()
                                        .hover(|s| s.bg(rgb(palette.surface_hover)))
                                        .on_click(cx.listener(move |view, _, _, cx| {
                                            let remaining: Vec<_> = view
                                                .history_entries
                                                .iter()
                                                .filter(|e| e.id != entry_id)
                                                .cloned()
                                                .collect();
                                            if let Ok(saved) = history::save_history(
                                                &remaining,
                                                view.prefs.history_retention.hours(),
                                            ) {
                                                view.history_entries = saved;
                                            }
                                            cx.notify();
                                        }))
                                        .child(lyra_icon(
                                            IconType::Clear,
                                            16.0,
                                            rgb(palette.secondary_foreground),
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(palette.foreground))
                                .child(entry.display_text().to_string()),
                        )
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_end()
                                .gap_2()
                                .when(can_refine, |row| {
                                    row.child(
                                        div()
                                            .id(SharedString::from(format!("history-refine-{refine_id}")))
                                            .px_4()
                                            .py_2()
                                            .rounded_xl()
                                            .border_1()
                                            .border_color(rgb(palette.outline))
                                            .text_color(rgb(if can_start_refinement {
                                                palette.foreground
                                            } else {
                                                palette.disabled_foreground
                                            }))
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .when(can_start_refinement, |button| {
                                                button
                                                    .cursor_pointer()
                                                    .hover(|style| style.bg(rgb(palette.surface_hover)))
                                                    .on_click(cx.listener(move |view, _, _, cx| {
                                                        view.refine_history_entry(&refine_id, cx);
                                                    }))
                                            })
                                            .child(if refining { "Refinando…" } else { "Refinar" }),
                                    )
                                })
                                .child(
                                    div()
                                        .id(SharedString::from(format!("history-copy-{idx}")))
                                        .cursor_pointer()
                                        .px_4()
                                        .py_2()
                                        .rounded_xl()
                                        .bg(rgb(palette.accent))
                                        .text_color(rgb(palette.on_accent))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .hover(|s| s.bg(rgb(palette.accent_hover)))
                                        .on_click(cx.listener(move |view, _, _, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                text_to_copy.clone(),
                                            ));
                                            view.show_toast("Texto copiado al portapapeles");
                                            cx.notify();
                                        }))
                                        .child(lyra_icon(IconType::Copy, 16.0, rgb(palette.on_accent)))
                                        .child("Copiar al portapapeles"),
                                ),
                        )
                })
                .collect();

            div()
                .id("history-list")
                .flex_1()
                .w_full()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_3()
                .children(cards)
                .into_any_element()
        };

        div()
            .size_full()
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(header)
            .child(body)
    }
}
