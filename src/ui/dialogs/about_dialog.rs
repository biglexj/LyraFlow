use crate::features::updates;
use crate::ui::{
    about,
    app::{CloseAbout, LyraFlowApp},
    icons::{IconType, lyra_icon},
    theme::{self, Palette},
};
use gpui::{Context, FontWeight, Rgba, SharedString, div, prelude::*, px, rgb, rgba};

fn about_pill(
    text: impl Into<SharedString>,
    bg: Rgba,
    text_color: Rgba,
    border: Option<Rgba>,
    bold: bool,
) -> gpui::Div {
    div()
        .rounded_full()
        .bg(bg)
        .when_some(border, |d, c| d.border_1().border_color(c))
        .px(px(10.0))
        .py(px(2.0))
        .text_size(px(12.0))
        .font_weight(if bold {
            FontWeight::BOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(text_color)
        .child(text.into())
}

impl LyraFlowApp {
    pub(in crate::ui) fn render_update_panel(
        &self,
        dark: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let checking = matches!(self.update_state, updates::State::Checking);
        let available = matches!(
            self.update_state,
            updates::State::Done(updates::Outcome::Available(_))
        );
        let failed = matches!(self.update_state, updates::State::Failed(_));
        let message = match &self.update_state {
            updates::State::Idle => format!("Versión instalada · v{}", about::VERSION),
            updates::State::Checking => "Buscando actualizaciones…".into(),
            updates::State::Done(updates::Outcome::Current(_)) => {
                "Estás en la última versión".into()
            }
            updates::State::Done(updates::Outcome::Available(version)) => {
                format!("v{version} disponible · fuente oficial")
            }
            updates::State::Done(updates::Outcome::Ahead(version)) => {
                if cfg!(debug_assertions) {
                    format!("Versión de desarrollo · publicada v{version}")
                } else {
                    format!("Estás en la última versión · v{}", about::VERSION)
                }
            }
            updates::State::Done(updates::Outcome::NoRelease) => {
                "No se encontró una versión estable publicada.".into()
            }
            updates::State::Failed(error) => error.clone(),
        };
        let btn_label = if checking {
            "Buscando…"
        } else if available {
            "Actualizar"
        } else if failed {
            "Reintentar"
        } else {
            "Buscar actualizaciones"
        };
        let panel_fill = if dark {
            rgba((palette.foreground << 8) | 0x08)
        } else {
            rgba((palette.surface << 8) | 0xFF)
        };
        let btn_fill = if available {
            rgba((palette.accent << 8) | 0xFF)
        } else if dark {
            rgba((palette.foreground << 8) | 0x0E)
        } else {
            rgba((palette.surface_raised << 8) | 0xFF)
        };
        let btn_text_color = rgb(if available {
            palette.on_accent
        } else {
            palette.foreground
        });
        let action_btn = div()
            .id("about-check-updates")
            .flex_shrink_0()
            .h(px(34.0))
            .px(px(12.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(rgb(if available {
                palette.accent
            } else {
                palette.control_border
            }))
            .bg(btn_fill)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .text_size(px(12.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(btn_text_color)
            .when(checking, |b| b.opacity(0.6).cursor_default())
            .when(!checking, |b| {
                b.cursor_pointer().hover(|s| {
                    s.bg(rgb(if available {
                        palette.accent_hover
                    } else {
                        palette.surface_hover
                    }))
                })
            })
            .on_click(cx.listener(move |view, _, _, cx| {
                if checking {
                    return;
                }
                if available {
                    cx.open_url(about::APP_PAGE_URL);
                } else {
                    view.check_updates(cx);
                }
            }))
            .when(!available, |b| {
                b.child(lyra_icon(IconType::Refresh, 14.0, btn_text_color))
            })
            .child(btn_label);

        div()
            .w_full()
            .rounded(px(16.0))
            .border_1()
            .border_color(rgb(palette.border_subtle))
            .bg(panel_fill)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(220.0))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(palette.foreground))
                                    .child(
                                        lyra_icon(
                                            IconType::AboutClock,
                                            16.0,
                                            rgb(palette.accent_foreground),
                                        )
                                        .flex_shrink_0(),
                                    )
                                    .child("Actualizaciones"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(rgb(if failed {
                                        palette.error
                                    } else {
                                        palette.secondary_foreground
                                    }))
                                    .child(message),
                            ),
                    )
                    .child(action_btn),
            )
    }

    pub(crate) fn render_about_dialog(
        &self,
        viewport: gpui::Size<gpui::Pixels>,
        _aurora: bool,
        dark: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let about_w = px(660.0).min((viewport.width - px(48.0)).max(px(1.0)));
        let compact = about_w < px(480.0);
        let panel_fill = if dark {
            rgba((palette.foreground << 8) | 0x08)
        } else {
            rgba((palette.surface << 8) | 0xFF)
        };
        let control_fill = if dark {
            rgba((palette.foreground << 8) | 0x0D)
        } else {
            rgba((palette.surface_raised << 8) | 0xFF)
        };
        let panel = || {
            div()
                .w_full()
                .rounded(px(16.0))
                .border_1()
                .border_color(rgb(palette.border_subtle))
                .bg(panel_fill)
                .p(px(16.0))
                .flex()
                .flex_col()
        };
        let link = |id: &'static str, title: &'static str, url: &'static str, icon: IconType, icon_size: f32| {
            div()
                .id(id)
                .cursor_pointer()
                .h(px(30.0))
                .px(px(12.0))
                .rounded(px(8.0))
                .bg(control_fill)
                .border_1()
                .border_color(rgb(palette.border_subtle))
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(palette.foreground))
                .hover(|style| {
                    style
                        .bg(rgb(palette.surface_hover))
                        .border_color(rgb(palette.accent_foreground))
                })
                .on_click(move |_, _, cx| cx.open_url(url))
                .child(lyra_icon(icon, icon_size, rgb(palette.secondary_foreground)))
                .child(title)
        };
        let support = |id: &'static str,
                       title: &'static str,
                       note: &'static str,
                       url: &'static str,
                       color: u32,
                       icon: IconType| {
            let fill = (color << 8) | 0x24;
            let border = (color << 8) | 0x52;
            let bubble_bg = (color << 8) | 0x2E;
            let hover_fill = (color << 8) | 0x38;
            div()
                .id(id)
                .flex_1()
                .min_w_0()
                .cursor_pointer()
                .rounded(px(12.0))
                .bg(rgba(fill))
                .border_1()
                .border_color(rgba(border))
                .px(px(12.0))
                .py(px(12.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .hover(|style| style.bg(rgba(hover_fill)))
                .on_click(move |_, _, cx| cx.open_url(url))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .size(px(32.0))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .bg(rgba(bubble_bg))
                                .child(lyra_icon(icon, 16.0, rgb(color))),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(palette.foreground))
                                        .truncate()
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(rgb(palette.secondary_foreground))
                                        .truncate()
                                        .child(note),
                                ),
                        ),
                )
                .child(
                    lyra_icon(
                        IconType::ExternalLink,
                        14.0,
                        rgb(palette.secondary_foreground),
                    )
                    .flex_shrink_0(),
                )
        };
        let donate = support(
            "about-donate",
            about::SUPPORT_LINKS[0].label,
            "Yape, Plin y transferencias directas",
            about::SUPPORT_LINKS[0].url,
            if dark { 0xEC4899 } else { 0xDB2777 },
            IconType::Heart,
        );
        let coffee = support(
            "about-coffee",
            about::SUPPORT_LINKS[1].label,
            "Apoyo para café y servidores",
            about::SUPPORT_LINKS[1].url,
            if dark { 0xF59E0B } else { 0xD97706 },
            IconType::Coffee,
        );
        let support_buttons = if compact {
            div().w_full().flex().flex_col().gap(px(8.0))
        } else {
            div().w_full().flex().flex_row().gap(px(12.0))
        }
        .child(donate)
        .child(coffee);

        div()
            .id("about-scrim")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|view, _, window, cx| {
                cx.stop_propagation();
                view.close_about(&CloseAbout, window, cx);
            }))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .children(self.about_backdrop.as_ref().map(|image| {
                        gpui::img(image.clone())
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(gpui::ObjectFit::Cover)
                    }))
                    .child(div().absolute().inset_0().bg(rgba((palette.background << 8) | 0xB3))),
            )
            .child(
                div()
                    .id("about-card")
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .p(px(24.0))
                    .w(about_w)
                    .max_h((viewport.height - px(40.0)).max(px(120.0)))
                    .rounded(px(24.0))
                    .border_1()
                    .border_color(rgb(palette.border_subtle))
                    .bg(rgb(palette.surface_raised))
                    .text_color(rgb(palette.foreground))
                    .shadow_lg()
                    .overflow_hidden()
                    .occlude()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .w_full()
                            .h(px(3.0))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(rgb(palette.accent)),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .flex_shrink_0()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .flex_1()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .min_w_0()
                                            .gap(px(8.0))
                                            .child(
                                                lyra_icon(
                                                    IconType::Info,
                                                    18.0,
                                                    rgb(palette.accent_foreground),
                                                )
                                                .flex_shrink_0(),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(18.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(palette.foreground))
                                                    .truncate()
                                                    .child("Acerca de LyraFlow"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(rgb(palette.secondary_foreground))
                                            .child("Información del producto, licencia y canales oficiales"),
                                    ),
                            )
                            .child(
                                div()
                                    .id("about-close")
                                    .cursor_pointer()
                                    .flex_shrink_0()
                                    .size(px(30.0))
                                    .rounded(px(8.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .border_1()
                                    .border_color(rgb(palette.border_subtle))
                                    .bg(control_fill)
                                    .track_focus(&self.controls.about_close)
                                    .tab_stop(true)
                                    .hover(|style| style.bg(rgb(palette.surface_hover)))
                                    .focus(|style| style.border_color(rgb(palette.focus_ring)))
                                    .on_click(cx.listener(|view, _, window, cx| {
                                        view.close_about(&CloseAbout, window, cx)
                                    }))
                                    .child(lyra_icon(
                                        IconType::Clear,
                                        15.0,
                                        rgb(palette.secondary_foreground),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(1.0))
                            .flex_shrink_0()
                            .bg(rgb(palette.border_subtle)),
                    )
                    .child(
                        div()
                            .id("about-body")
                            .w_full()
                            .min_w_0()
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .gap(px(12.0))
                                    .child(
                                        panel().child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(16.0))
                                                .child(
                                                    div()
                                                        .size(px(56.0))
                                                        .rounded(px(12.0))
                                                        .bg(control_fill)
                                                        .border_1()
                                                        .border_color(rgb(palette.border_subtle))
                                                        .p(px(7.0))
                                                        .flex_shrink_0()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .child(gpui::img(self.icon.clone()).size_full()),
                                                )
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(4.0))
                                                        .child(
                                                            div()
                                                                .text_size(px(18.0))
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(rgb(palette.foreground))
                                                                .truncate()
                                                                .child(about::APP_NAME),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_size(px(12.0))
                                                                .text_color(rgb(
                                                                    palette.secondary_foreground,
                                                                ))
                                                                .child(about::DESCRIPTION),
                                                        )
                                                        .child(
                                                            div()
                                                                .pt(px(4.0))
                                                                .flex()
                                                                .flex_wrap()
                                                                .items_center()
                                                                .gap(px(8.0))
                                                                .child(about_pill(
                                                                    format!("v{}", about::VERSION),
                                                                    rgba((palette.accent << 8) | 0x2E),
                                                                    rgb(palette.accent_foreground),
                                                                    None,
                                                                    true,
                                                                ))
                                                                .child(about_pill(
                                                                    about::PLATFORM,
                                                                    rgba(
                                                                        (palette.secondary << 8)
                                                                            | 0x24,
                                                                    ),
                                                                    rgb(palette.secondary),
                                                                    None,
                                                                    false,
                                                                ))
                                                                .child(about_pill(
                                                                    format!(
                                                                        "Licencia {}",
                                                                        about::LICENSE
                                                                    ),
                                                                    rgb(palette.secondary_container),
                                                                    rgb(
                                                                        palette.on_secondary_container,
                                                                    ),
                                                                    None,
                                                                    false,
                                                                ))
                                                                .child(about_pill(
                                                                    format!("{} © 2026", about::AUTHOR),
                                                                    control_fill,
                                                                    rgb(palette.secondary_foreground),
                                                                    Some(rgb(palette.border_subtle)),
                                                                    false,
                                                                )),
                                                        ),
                                                ),
                                        ),
                                    )
                                    .child(self.render_update_panel(dark, palette, cx))
                                    .child(
                                        panel()
                                            .gap(px(12.0))
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(8.0))
                                                    .text_size(px(14.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(palette.foreground))
                                                    .child(
                                                        lyra_icon(
                                                            IconType::Heart,
                                                            15.0,
                                                            rgb(palette.accent_foreground),
                                                        )
                                                        .flex_shrink_0(),
                                                    )
                                                    .child("Apoyo y comunidad"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(12.0))
                                                    .text_color(rgb(palette.secondary_foreground))
                                                    .child(about::THANKS),
                                            )
                                            .child(support_buttons)
                                            .child(
                                                div()
                                                    .w_full()
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap(px(8.0))
                                                    .child(link(
                                                        "about-website",
                                                        "biglexj.com",
                                                        about::APP_PAGE_URL,
                                                        IconType::BiglexWeb,
                                                        13.0,
                                                    ))
                                                    .child(link(
                                                        "about-github",
                                                        "@biglexj",
                                                        about::CREDIT_LINKS[1].url,
                                                        IconType::Github,
                                                        14.0,
                                                    ))
                                                    .child(link(
                                                        "about-repo",
                                                        "Repositorio",
                                                        about::REPO_URL,
                                                        IconType::ExternalLink,
                                                        13.0,
                                                    ))
                                                    .child(link(
                                                        "about-feedback",
                                                        "Reportar un problema",
                                                        about::CREDIT_LINKS[0].url,
                                                        IconType::Bug,
                                                        13.0,
                                                    )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .flex()
                                            .flex_col()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .id("about-tech-toggle")
                                                    .cursor_pointer()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(6.0))
                                                    .text_size(px(12.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(palette.foreground))
                                                    .hover(|s| {
                                                        s.text_color(rgb(palette.accent_foreground))
                                                    })
                                                    .on_click(cx.listener(|view, _, _, cx| {
                                                        view.about_tech_open =
                                                            !view.about_tech_open;
                                                        cx.notify();
                                                    }))
                                                    .child(lyra_icon(
                                                        if self.about_tech_open {
                                                            IconType::ChevronDown
                                                        } else {
                                                            IconType::ChevronRight
                                                        },
                                                        14.0,
                                                        rgb(palette.secondary_foreground),
                                                    ))
                                                    .child(lyra_icon(
                                                        IconType::Shield,
                                                        14.0,
                                                        rgb(palette.secondary_foreground),
                                                    ))
                                                    .child("Licencias y componentes de terceros"),
                                            )
                                            .when(self.about_tech_open, |section| {
                                                section.child(
                                                    panel()
                                                        .gap(px(8.0))
                                                        .child(
                                                            div()
                                                                .text_size(px(12.0))
                                                                .text_color(rgb(
                                                                    palette.secondary_foreground,
                                                                ))
                                                                .child(format!(
                                                                    "LyraFlow {} · {} · Rust + GPUI · Paleta Aurora {}",
                                                                    about::VERSION,
                                                                    about::PLATFORM,
                                                                    theme::palette_version()
                                                                )),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_size(px(12.0))
                                                                .text_color(rgb(palette.foreground))
                                                                .child(about::LICENSE_TEXT),
                                                        ),
                                                )
                                            }),
                                    ),
                            ),
                    ),
            )
    }
}
