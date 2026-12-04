use crate::ui::{app::{Destination, LyraFlowApp, OpenAbout}, icons::{IconType, lyra_icon}, theme::Palette, widgets::*};
use gpui::{Context, FontWeight, div, prelude::*, px, rgb, rgba};

impl LyraFlowApp {
    pub(in crate::ui) fn render_nav_destination(
        &self,
        dest: Destination,
        aurora: bool,
        palette: &Palette,
        wide: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let selected = self.destination == dest;
        let (bg, text_color, icon_color) = if selected {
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
                    rgb(palette.on_secondary_container),
                )
            }
        } else {
            (
                rgba(0x00000000),
                rgb(palette.secondary_foreground),
                rgb(palette.secondary_foreground),
            )
        };
        let focus = match dest {
            Destination::Home => &self.controls.nav_home,
            Destination::History => &self.controls.nav_history,
            Destination::Settings => &self.controls.nav_settings,
        };
        let id = match dest {
            Destination::Home => "nav-home",
            Destination::History => "nav-history",
            Destination::Settings => "nav-settings",
        };
        let mut btn = div()
            .id(id)
            .cursor_pointer()
            .h(px(64.))
            .rounded_2xl()
            .bg(bg)
            .px_1()
            .py(px(9.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .track_focus(focus)
            .tab_stop(true)
            .hover(|style| {
                if !selected {
                    style.bg(rgb(palette.surface_hover))
                } else {
                    style
                }
            })
            .focus(|style| style.border_1().border_color(rgb(palette.focus_ring)))
            .on_click(cx.listener(move |view, _, _, cx| {
                view.destination = dest;
                cx.notify();
            }))
            .child(lyra_icon(dest.icon(), 22.0, icon_color))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text_color)
                    .child(dest.label()),
            );
        if wide {
            btn = btn.w_full();
        } else {
            btn = btn.flex_1();
        }
        btn
    }

    pub(crate) fn render_navigation_rail(
        &self,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let destinations = self.visible_destinations();
        let (theme_bg, theme_text, theme_icon) = if aurora {
            (
                rgb(palette.selection),
                rgb(palette.foreground),
                rgb(palette.accent_foreground),
            )
        } else {
            (
                rgb(palette.primary_container),
                rgb(palette.on_primary_container),
                rgb(palette.on_primary_container),
            )
        };

        let rail = div()
            .w(px(98.))
            .h_full()
            .flex_shrink_0()
            .border_r_1()
            .border_color(rgb(palette.border_subtle))
            .bg(rgb(palette.surface))
            .px_2()
            .py(px(18.))
            .flex()
            .flex_col()
            .items_center();

        let mut nav_items = Vec::with_capacity(destinations.len());
        for dest in destinations {
            nav_items.push(self.render_nav_destination(dest, aurora, palette, true, cx));
        }

        rail.child(
            div()
                .id("nav-theme")
                .cursor_pointer()
                .w(px(78.))
                .h(px(64.))
                .rounded_2xl()
                .bg(theme_bg)
                .px_1()
                .py(px(9.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_1()
                .track_focus(&self.controls.nav_theme)
                .tab_stop(true)
                .focus(|style| style.border_1().border_color(rgb(palette.focus_ring)))
                .on_click(cx.listener(|view, _, _, cx| view.cycle_mode(cx)))
                .child(lyra_icon(
                    mode_icon(self.prefs.appearance.mode),
                    22.0,
                    theme_icon,
                ))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme_text)
                        .child("Tema"),
                ),
        )
        .child(div().flex_1())
        .child(
            div()
                .w(px(78.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .children(nav_items),
        )
        .child(div().flex_1())
        .child(
            div()
                .id("nav-about")
                .cursor_pointer()
                .w(px(78.))
                .h(px(64.))
                .rounded_2xl()
                .bg(rgba(palette.surface_muted_strong))
                .px_1()
                .py(px(9.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_1()
                .track_focus(&self.controls.nav_about)
                .tab_stop(true)
                .hover(|style| style.bg(rgb(palette.surface_hover)))
                .focus(|style| style.border_1().border_color(rgb(palette.focus_ring)))
                .on_click(
                    cx.listener(|view, _, window, cx| view.open_about(&OpenAbout, window, cx)),
                )
                .child(lyra_icon(
                    IconType::Info,
                    22.0,
                    rgb(palette.secondary_foreground),
                ))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette.secondary_foreground))
                        .child("Acerca de"),
                ),
        )
    }

    pub(crate) fn render_navigation_bar(
        &self,
        aurora: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let destinations = self.visible_destinations();
        let bar = div()
            .w_full()
            .h(px(76.))
            .flex_shrink_0()
            .border_t_1()
            .border_color(rgb(palette.border_subtle))
            .bg(rgb(palette.surface))
            .px_4()
            .py_2()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.));
        let mut nav_items = Vec::with_capacity(destinations.len());
        for dest in destinations {
            nav_items.push(self.render_nav_destination(dest, aurora, palette, false, cx));
        }

        bar.children(nav_items).child(
            div()
                .id("nav-about-bar")
                .cursor_pointer()
                .flex_1()
                .h(px(60.))
                .rounded_2xl()
                .bg(rgba(palette.surface_muted_strong))
                .px_1()
                .py(px(8.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_1()
                .hover(|style| style.bg(rgb(palette.surface_hover)))
                .on_click(
                    cx.listener(|view, _, window, cx| view.open_about(&OpenAbout, window, cx)),
                )
                .child(lyra_icon(
                    IconType::Info,
                    22.0,
                    rgb(palette.secondary_foreground),
                ))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette.secondary_foreground))
                        .child("Acerca de"),
                ),
        )
    }

}
