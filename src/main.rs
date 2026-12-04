#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod features;
mod platform;
mod ui;

use gpui::{
    App, Application, Context, FontWeight, KeyBinding, SharedString, TitlebarOptions,
    Window, WindowOptions, div, prelude::*, px, rgb, size,
};
use ui::app::{
    ActiveDialog, CancelRecord, Destination, FocusNext, FocusPrevious, LyraFlowApp,
    ToggleMode, ToggleRecord, UseAurora, UseClassic,
};
use ui::icons::LyraAssets;
use ui::theme::{self, ThemeName};

impl Render for LyraFlowApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let wide = viewport.width >= px(720.);
        let dark = self.prefs.appearance.resolved_dark(self.system_dark);
        let aurora = self.is_aurora();
        let palette = theme::palette(self.prefs.appearance.theme, dark);

        let content = match self.destination {
            Destination::Home => self
                .render_home(viewport, aurora, &palette, cx)
                .into_any_element(),
            Destination::History => self.render_history(aurora, &palette, cx).into_any_element(),
            Destination::Settings => self
                .render_settings(viewport, aurora, &palette, window, cx)
                .into_any_element(),
        };

        let shell = if wide {
            div()
                .size_full()
                .flex()
                .flex_row()
                .child(self.render_navigation_rail(aurora, &palette, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_hidden()
                        .child(content),
                )
        } else {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .overflow_hidden()
                        .child(content),
                )
                .child(self.render_navigation_bar(aurora, &palette, cx))
        };
        let shell = if self.active_dialog == ActiveDialog::About && self.about_backdrop.is_some() {
            shell.opacity(0.)
        } else if self.active_dialog != ActiveDialog::None {
            shell.opacity(0.18)
        } else {
            shell
        };

        let mut root = div()
            .id("root")
            .relative()
            .size_full()
            .font_family("Segoe UI")
            .text_base()
            .bg(rgb(palette.background))
            .text_color(rgb(palette.foreground))
            .track_focus(&self.focus)
            .key_context("LyraFlowDemo")
            .on_action(cx.listener(|view, _: &ToggleRecord, _, cx| view.toggle_dictation(cx)))
            .on_action(cx.listener(|view, _: &CancelRecord, window, cx| view.cancel_dictation(Some(window), cx)))
            .on_action(cx.listener(Self::toggle_mode))
            .on_action(cx.listener(Self::open_about))
            .on_action(cx.listener(Self::close_about))
            .on_action(
                cx.listener::<UseAurora>(|view, _, _, cx| view.set_theme(ThemeName::Aurora, cx)),
            )
            .on_action(
                cx.listener::<UseClassic>(|view, _, _, cx| view.set_theme(ThemeName::Classic, cx)),
            )
            .on_action(cx.listener::<FocusNext>(|_, _, window, _| window.focus_next()))
            .on_action(cx.listener::<FocusPrevious>(|_, _, window, _| window.focus_prev()))
            .child(shell);

        if let Some((toast_msg, _)) = &self.toast {
            root = root.child(
                div()
                    .absolute()
                    .top_4()
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .rounded_full()
                            .bg(rgb(palette.foreground))
                            .text_color(rgb(palette.background))
                            .px_5()
                            .py(px(10.))
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(toast_msg.clone()),
                    ),
            );
        }

        match self.active_dialog {
            ActiveDialog::None => {}
            ActiveDialog::About => {
                root = root.child(self.render_about_dialog(viewport, aurora, dark, &palette, cx));
            }
            ActiveDialog::ApiKey => {
                root = root.child(self.render_api_key_dialog(aurora, dark, &palette, window, cx));
            }
            ActiveDialog::ModelSelector => {
                root = root
                    .child(self.render_model_selector_dialog(viewport, aurora, dark, &palette, cx));
            }
            ActiveDialog::WhisperSelector => {
                root = root.child(self.render_whisper_dialog(aurora, dark, &palette, cx));
            }
        }

        root
    }
}


pub(crate) fn should_start_minimized<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|arg| {
        let s = arg.as_ref();
        s.eq_ignore_ascii_case("--minimized") || s.eq_ignore_ascii_case("--autostart")
    })
}

fn main() {
    let start_minimized = should_start_minimized(std::env::args().skip(1));
    let Some(instance_listener) = crate::platform::single_instance::acquire_or_notify() else {
        return;
    };

    Application::new()
        .with_assets(LyraAssets)
        .run(move |cx: &mut App| {
            let (tray_tx, tray_rx) = std::sync::mpsc::channel();
            crate::platform::single_instance::listen_for_activation(
                instance_listener,
                tray_tx.clone(),
            );
            let tray = crate::platform::tray::TrayManager::start(tray_tx);
            let hide_on_start = start_minimized && tray.is_active();
            let mut tray_opt = Some(tray);
            let mut tray_rx_opt = Some(tray_rx);
            cx.bind_keys([
                KeyBinding::new("ctrl-space", ToggleRecord, Some("LyraFlowDemo")),
                KeyBinding::new("ctrl-alt-space", CancelRecord, Some("LyraFlowDemo")),
                KeyBinding::new("escape", CancelRecord, Some("LyraFlowDemo")),
                KeyBinding::new("ctrl-t", ToggleMode, Some("LyraFlowDemo")),
                KeyBinding::new("tab", FocusNext, Some("LyraFlowDemo")),
                KeyBinding::new("shift-tab", FocusPrevious, Some("LyraFlowDemo")),
            ]);
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let (window_bounds, usar_medida_inicial) =
                crate::platform::preferences::resolve_window_bounds(cx);
            let minimo = size(px(480.), px(520.));
            let window_min_size = cx
                .primary_display()
                .map_or(minimo, |monitor| minimo.min(&monitor.bounds().size));
            if let Err(error) = cx.open_window(
                WindowOptions {
                    window_bounds: Some(window_bounds),
                    window_min_size: Some(window_min_size),
                    titlebar: Some(TitlebarOptions {
                        title: Some(SharedString::from(
                            crate::platform::single_instance::window_title(),
                        )),
                        ..Default::default()
                    }),
                    app_id: Some(crate::platform::single_instance::app_id().into()),
                    show: !hide_on_start,
                    focus: !hide_on_start,
                    ..Default::default()
                },
                move |window, cx| {
                    #[cfg(windows)]
                    if usar_medida_inicial && !hide_on_start {
                        window.on_next_frame(|window, cx| {
                            crate::platform::preferences::ajustar_marco_inicial(
                                window, cx, 480.0, 520.0,
                            );
                        });
                    }
                    let tray = tray_opt.take().expect("tray manager");
                    let tray_rx = tray_rx_opt.take().expect("tray receiver");
                    cx.new(|cx| {
                        LyraFlowApp::new(
                            window,
                            cx,
                            tray,
                            tray_rx,
                            hide_on_start,
                            usar_medida_inicial && hide_on_start,
                        )
                    })
                },
            ) {
                eprintln!("No se pudo abrir LyraFlow GPUI: {error:#}");
                cx.quit();
            }
            if !hide_on_start {
                cx.activate(true);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::should_start_minimized;
    use crate::ui::dialogs::model_grid_layout;

    #[test]
    fn cli_minimized_flag_matches_minimized_and_autostart_case_insensitively() {
        assert!(should_start_minimized(["--minimized"]));
        assert!(should_start_minimized(["--MINIMIZED"]));
        assert!(should_start_minimized(["--autostart"]));
        assert!(should_start_minimized(["--foo", "--AutoStart"]));
        assert!(!should_start_minimized(["--dev", "open"]));
        assert!(!should_start_minimized::<[&str; 0], _>([]));
    }

    #[test]
    fn model_selector_uses_4_cols_and_70_by_80_bounds_for_many_models() {
        let (cols, modal_w, max_h) = model_grid_layout(50, 1210.0, 870.0);
        assert_eq!(cols, 4);
        assert!((modal_w - 847.0).abs() < 0.01);
        assert!((max_h - 696.0).abs() < 0.01);
    }

    #[test]
    fn model_selector_uses_2_cols_and_narrower_width_for_few_models() {
        let (cols, modal_w, max_h) = model_grid_layout(4, 1210.0, 870.0);
        assert_eq!(cols, 2);
        assert_eq!(modal_w, 480.0);
        assert!((max_h - 696.0).abs() < 0.01);
    }
}
