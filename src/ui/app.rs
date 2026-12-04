use crate::features::{audio::{Capture, MAX_SECONDS}, coordinator::{self, CoordinatorEvent, DictationState, QuotaExhaustion, TranscriptionJobConfig}, history::{self, TranscriptionHistoryEntry}, providers::{self, TranscriptionRequest, WhisperModel, WhisperSetupState}, scanner, updates};
use crate::platform::{modal_backdrop, preferences::{self, AiProvider, AppPreferences, HistoryRetention, SystemPromptMode}, secrets, tray::{TrayEvent, TrayManager}, win::{self as platform_win, DesktopTextInjector, HotkeySignal, WindowsGlobalShortcut}};
use crate::ui::{about, icons::IconType, text_input::TextFieldState, theme::{ThemeMode, ThemeName}, widgets::*};
use gpui::{ClipboardItem, Context, FocusHandle, Subscription, Timer, Window, actions};
use std::{fs, path::PathBuf, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}, mpsc}, time::{Duration, Instant}};

actions!(
    lyraflow,
    [
        ToggleRecord,
        CancelRecord,
        ToggleMode,
        OpenAbout,
        CloseAbout,
        UseAurora,
        UseClassic,
        FocusNext,
        FocusPrevious
    ]
);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Destination {
    Home,
    History,
    Settings,
}

impl Destination {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Destination::Home => "Inicio",
            Destination::History => "Historial",
            Destination::Settings => "Ajustes",
        }
    }

    pub(crate) fn icon(self) -> IconType {
        match self {
            Destination::Home => IconType::Home,
            Destination::History => IconType::History,
            Destination::Settings => IconType::Settings,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SettingsTab {
    General,
    Models,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ActiveDialog {
    None,
    About,
    ApiKey,
    ModelSelector,
    WhisperSelector,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ShortcutCaptureTarget {
    None,
    Primary,
    Cancel,
}

pub(crate) struct ScanOutcome {
    pub(crate) provider: AiProvider,
    pub(crate) auto_select_best: bool,
    pub(crate) result: Result<Vec<String>, String>,
}

enum RefinementTarget {
    LastResult,
    History { entry_id: String, provider: AiProvider },
}

struct PendingRefinement {
    target: RefinementTarget,
    receiver: mpsc::Receiver<Result<String, String>>,
}

pub(crate) struct FocusControls {
    pub(crate) nav_theme: FocusHandle,
    pub(crate) nav_home: FocusHandle,
    pub(crate) nav_history: FocusHandle,
    pub(crate) nav_settings: FocusHandle,
    pub(crate) nav_about: FocusHandle,
    pub(crate) record: FocusHandle,
    pub(crate) cancel: FocusHandle,
    pub(crate) inject_result: FocusHandle,
    pub(crate) refine_result: FocusHandle,
    pub(crate) clear_result: FocusHandle,
    pub(crate) about_close: FocusHandle,
    pub(crate) shortcut_primary: FocusHandle,
    pub(crate) shortcut_cancel: FocusHandle,
}

impl FocusControls {
    fn new(cx: &mut Context<LyraFlowApp>) -> Self {
        let handle = |cx: &mut Context<LyraFlowApp>| cx.focus_handle().tab_stop(true);
        Self {
            nav_theme: handle(cx),
            nav_home: handle(cx),
            nav_history: handle(cx),
            nav_settings: handle(cx),
            nav_about: handle(cx),
            record: handle(cx),
            cancel: handle(cx),
            inject_result: handle(cx),
            refine_result: handle(cx),
            clear_result: handle(cx),
            about_close: handle(cx),
            shortcut_primary: handle(cx),
            shortcut_cancel: handle(cx),
        }
    }
}

pub(crate) struct LyraFlowApp {
    pub(crate) icon: Arc<gpui::Image>,
    pub(crate) focus: FocusHandle,
    pub(crate) controls: FocusControls,
    pub(crate) prefs: AppPreferences,
    pub(crate) api_key: String,
    pub(crate) api_key_field: TextFieldState,
    pub(crate) dialog_api_key_field: TextFieldState,
    pub(crate) endpoint_field: TextFieldState,
    pub(crate) model_field: TextFieldState,
    pub(crate) prompt_field: TextFieldState,
    pub(crate) destination: Destination,
    pub(crate) settings_tab: SettingsTab,
    pub(crate) active_dialog: ActiveDialog,
    pub(crate) about_tech_open: bool,
    pub(crate) about_backdrop: Option<Arc<gpui::RenderImage>>,
    pub(crate) update_state: updates::State,
    pub(crate) update_rx: Option<mpsc::Receiver<Result<updates::Outcome, String>>>,
    pub(crate) show_experimental: bool,
    pub(crate) system_dark: bool,

    // Audio + coordinación
    pub(crate) capture: Option<Capture>,
    #[cfg(target_os = "windows")]
    dictation_overlay: Option<crate::platform::dictation_overlay::DictationOverlay>,
    pub(crate) dictation_state: DictationState,
    pub(crate) last_request: Option<TranscriptionRequest>,
    pub(crate) quota_exhaustion: Option<QuotaExhaustion>,
    pub(crate) transcription_cancel: Option<Arc<AtomicBool>>,
    pub(crate) coord_tx: mpsc::Sender<CoordinatorEvent>,
    pub(crate) coord_rx: mpsc::Receiver<CoordinatorEvent>,
    pending_refinement: Option<PendingRefinement>,

    // Descubrimiento de modelos
    pub(crate) is_scanning_models: bool,
    pub(crate) scan_tx: mpsc::Sender<ScanOutcome>,
    pub(crate) scan_rx: mpsc::Receiver<ScanOutcome>,

    // Whisper local
    pub(crate) whisper_state: Arc<Mutex<WhisperSetupState>>,
    pub(crate) selected_whisper_model: WhisperModel,

    // Historial
    pub(crate) history_entries: Vec<TranscriptionHistoryEntry>,

    // Plataforma Windows
    pub(crate) hotkey_tx: mpsc::Sender<HotkeySignal>,
    pub(crate) hotkey_rx: mpsc::Receiver<HotkeySignal>,
    pub(crate) global_shortcut: Option<WindowsGlobalShortcut>,
    pub(crate) text_injector: DesktopTextInjector,
    pub(crate) shortcut_capture: ShortcutCaptureTarget,
    pub(crate) shortcut_feedback: Option<(ShortcutCaptureTarget, String)>,

    // Telemetría y mensajes UI
    pub(crate) window_handle: gpui::AnyWindowHandle,
    pub(crate) hwnd: isize,
    pub(crate) window_shown_once: bool,
    pub(crate) needs_initial_frame_adjust: bool,
    pub(crate) allow_quit: bool,
    pub(crate) tray_rx: mpsc::Receiver<TrayEvent>,
    pub(crate) tray: Option<TrayManager>,
    pub(crate) seconds: f64,
    pub(crate) peak: f32,
    pub(crate) wave_phase: f32,
    pub(crate) toast: Option<(String, Instant)>,
    pub(crate) _appearance_observer: Subscription,
}


impl LyraFlowApp {
    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        tray: TrayManager,
        tray_rx: mpsc::Receiver<TrayEvent>,
        hide_on_start: bool,
        needs_initial_frame_adjust: bool,
    ) -> Self {
        let focus = cx.focus_handle();
        if !hide_on_start {
            focus.focus(window);
        }
        let controls = FocusControls::new(cx);
        let prefs = preferences::load_all();
        let api_key = secrets::load_api_key(prefs.provider);

        let api_key_field = TextFieldState::new(&api_key, cx);
        let dialog_api_key_field = TextFieldState::new(&api_key, cx);
        let endpoint_field = TextFieldState::new(&prefs.endpoint, cx);
        let model_field = TextFieldState::new(&prefs.model, cx);
        let initial_prompt = if prefs.prompt_mode == SystemPromptMode::Custom
            && (prefs.system_prompt == preferences::DEFAULT_SYSTEM_PROMPT
                || prefs.system_prompt == preferences::LITERAL_SYSTEM_PROMPT)
        {
            ""
        } else {
            &prefs.system_prompt
        };
        let prompt_field = TextFieldState::new(initial_prompt, cx);

        let window_handle = window.window_handle();
        let hwnd = platform_win::window_hwnd(window);
        let tray_active = tray.is_active();
        let system_dark = is_dark(window.appearance());
        platform_win::apply_window_dark_mode(hwnd, prefs.appearance.resolved_dark(system_dark));
        let weak = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            let should_save = weak
                .read_with(cx, |this, _| this.window_shown_once)
                .unwrap_or(true);
            if should_save {
                preferences::save_window_bounds(window);
            }
            weak.update(cx, |this, _| {
                if !this.allow_quit
                    && this.tray.as_ref().is_some_and(TrayManager::is_active)
                    && this.hwnd != 0
                {
                    platform_win::set_window_visible(this.hwnd, false);
                    false
                } else {
                    if let Some(mut tray) = this.tray.take() {
                        tray.stop();
                    }
                    #[cfg(target_os = "windows")]
                    {
                        this.dictation_overlay.take();
                    }
                    this.global_shortcut.take();
                    this.capture.take();
                    true
                }
            })
            .unwrap_or(true)
        });
        let appearance_observer = cx.observe_window_appearance(window, |view, window, cx| {
            let dark = is_dark(window.appearance());
            if view.system_dark != dark {
                view.system_dark = dark;
                platform_win::apply_window_dark_mode(
                    view.hwnd,
                    view.prefs.appearance.resolved_dark(dark),
                );
                cx.notify();
            }
        });

        let (coord_tx, coord_rx) = mpsc::channel();
        let (scan_tx, scan_rx) = mpsc::channel();
        let (hotkey_tx, hotkey_rx) = mpsc::channel();

        let global_shortcut = WindowsGlobalShortcut::start(
            prefs.shortcut.clone(),
            prefs.cancel_shortcut.clone(),
            hotkey_tx.clone(),
        );
        platform_win::set_auto_start_enabled(prefs.launch_at_startup);

        let whisper_initial = providers::current_whisper_state(None);
        let selected_whisper_model = whisper_initial.model.unwrap_or(WhisperModel::Base);
        let whisper_state = Arc::new(Mutex::new(whisper_initial));

        let history_entries = history::load_history(prefs.history_retention.hours());

        cx.spawn(async move |view, cx| {
            loop {
                Timer::after(Duration::from_millis(50)).await;
                if view.update(cx, |view, cx| view.tick(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();

        let mut app = Self {
            icon: Arc::new(gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                include_bytes!("../../assets/branding/icons/icon-transparent.png").to_vec(),
            )),
            focus,
            controls,
            prefs,
            api_key,
            api_key_field,
            dialog_api_key_field,
            endpoint_field,
            model_field,
            prompt_field,
            destination: Destination::Home,
            settings_tab: SettingsTab::General,
            active_dialog: ActiveDialog::None,
            about_tech_open: false,
            about_backdrop: None,
            update_state: updates::State::Idle,
            update_rx: None,
            show_experimental: false,
            system_dark,
            capture: None,
            #[cfg(target_os = "windows")]
            dictation_overlay: None,
            dictation_state: DictationState::Idle,
            last_request: None,
            quota_exhaustion: None,
            transcription_cancel: None,
            coord_tx,
            coord_rx,
            pending_refinement: None,
            is_scanning_models: false,
            scan_tx,
            scan_rx,
            whisper_state,
            selected_whisper_model,
            history_entries,
            hotkey_tx,
            hotkey_rx,
            global_shortcut: Some(global_shortcut),
            text_injector: DesktopTextInjector::default(),
            shortcut_capture: ShortcutCaptureTarget::None,
            shortcut_feedback: None,
            window_handle,
            hwnd,
            window_shown_once: !hide_on_start,
            needs_initial_frame_adjust,
            allow_quit: false,
            tray_rx,
            tray: Some(tray),
            seconds: 0.0,
            peak: 0.0,
            wave_phase: 0.0,
            toast: None,
            _appearance_observer: appearance_observer,
        };

        platform_win::apply_titlebar_icon();
        window.defer(cx, move |_, _| {
            platform_win::apply_titlebar_icon();
            if hide_on_start && tray_active && hwnd != 0 {
                platform_win::set_window_visible(hwnd, false);
            }
        });

        if !app.api_key.trim().is_empty()
            && app
                .prefs
                .discovered_models
                .get(&app.prefs.provider)
                .map(|m| m.is_empty())
                .unwrap_or(true)
        {
            app.scan_models(app.prefs.model.trim().is_empty(), None);
        }

        app.check_updates(cx);
        app
    }

    pub(crate) fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now() + Duration::from_secs(4)));
    }

    pub(crate) fn request_quit(&mut self, cx: &mut Context<Self>) {
        self.allow_quit = true;
        if let Some(cancel) = self.transcription_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.capture.take();
        #[cfg(target_os = "windows")]
        {
            self.dictation_overlay.take();
        }
        self.global_shortcut.take();
        if let Some(mut tray) = self.tray.take() {
            tray.stop();
        }
        cx.quit();
    }

    pub(crate) fn restore_window(&mut self, cx: &mut Context<Self>) {
        let first_show = !std::mem::replace(&mut self.window_shown_once, true);
        let needs_adjust = std::mem::take(&mut self.needs_initial_frame_adjust);
        let focus = self.focus.clone();
        let hwnd = self.hwnd;
        let handle = self.window_handle;

        if !first_show {
            platform_win::set_window_visible(hwnd, true);
            let _ = handle.update(cx, |_, window, _| {
                window.activate_window();
                focus.focus(window);
            });
            platform_win::apply_titlebar_icon();
            cx.activate(true);
            return;
        }

        let _ = handle.update(cx, |_, window, _| {
            window.activate_window();
            focus.focus(window);
        });
        cx.spawn(async move |_, cx| {
            Timer::after(Duration::from_millis(32)).await;
            platform_win::set_window_visible(hwnd, true);
            platform_win::apply_titlebar_icon();
            if needs_adjust {
                let _ = handle.update(cx, |_, window, _| {
                    #[cfg(windows)]
                    window.on_next_frame(|window, cx| {
                        preferences::ajustar_marco_inicial(window, cx, 480.0, 520.0);
                    });
                });
            }
            let _ = cx.update(|cx| {
                cx.activate(true);
            });
        })
        .detach();
    }

    pub(crate) fn tick(&mut self, cx: &mut Context<Self>) {
        let mut changed = false;
        while let Ok(event) = self.tray_rx.try_recv() {
            changed = true;
            match event {
                TrayEvent::OpenApp => {
                    self.restore_window(cx);
                }
                TrayEvent::ToggleDictation => {
                    self.toggle_dictation(cx);
                }
                TrayEvent::QuitApp => {
                    self.request_quit(cx);
                    return;
                }
            }
        }
        if let Some(receiver) = &self.update_rx {
            match receiver.try_recv() {
                Ok(result) => {
                    self.update_state = match &result {
                        Ok(outcome) => updates::State::Done(outcome.clone()),
                        Err(error) => updates::State::Failed(error.clone()),
                    };
                    self.update_rx = None;
                    changed = true;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.update_state = updates::State::Failed("La consulta se interrumpió. Vuelve a intentarlo.".into());
                    self.update_rx = None;
                    changed = true;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        if let Some((_, expires_at)) = &self.toast
            && Instant::now() >= *expires_at
        {
            self.toast = None;
            changed = true;
        }

        while let Ok(signal) = self.hotkey_rx.try_recv() {
            changed = true;
            match signal {
                HotkeySignal::ToggleRecord => self.toggle_dictation(cx),
                HotkeySignal::CancelRecord => self.cancel_dictation(None, cx),
                #[cfg(target_os = "windows")]
                HotkeySignal::StatusChanged { thread_id, status } => {
                    if let Some(shortcut) = &mut self.global_shortcut {
                        shortcut.update_status(thread_id, status);
                    }
                }
            }
        }

        while let Ok(event) = self.coord_rx.try_recv() {
            changed = true;
            match event {
                CoordinatorEvent::State(state) => {
                    self.dictation_state = state;
                }
                CoordinatorEvent::Quota(quota) => {
                    self.quota_exhaustion = Some(quota);
                }
                CoordinatorEvent::Done {
                    result,
                    auto_inject,
                } => {
                    self.discard_last_result_refinement();
                    let mut history_id = None;
                    if !result.raw_text.trim().is_empty() && self.history_enabled() {
                        let id = format!(
                            "{}-{}",
                            history::now_millis(),
                            self.history_entries.len() + 1000
                        );
                        let entry = TranscriptionHistoryEntry {
                            id: id.clone(),
                            timestamp_ms: history::now_millis(),
                            raw_transcript: result.raw_text.clone(),
                            refined_text: result.raw_text.clone(),
                            provider_name: result.provider.clone(),
                            audio_duration_ms: result.elapsed_millis,
                        };
                        let mut updated = vec![entry];
                        updated.extend(self.history_entries.clone());
                        if let Ok(saved) =
                            history::save_history(&updated, self.prefs.history_retention.hours())
                        {
                            self.history_entries = saved;
                            history_id = Some(id);
                        }
                    }
                    let final_text = result.raw_text.clone();
                    self.dictation_state = DictationState::Completed {
                        raw_text: result.raw_text,
                        refined_text: final_text.clone(),
                        provider: result.provider,
                        elapsed_millis: result.elapsed_millis,
                        history_id,
                    };
                    if auto_inject && !final_text.trim().is_empty() {
                        let injector = std::mem::take(&mut self.text_injector);
                        let text_to_inject = final_text;
                        std::thread::spawn(move || {
                            injector.inject(&text_to_inject);
                        });
                    }
                }
            }
        }

        if let Some(refinement) = self.pending_refinement.take() {
            let outcome = match refinement.receiver.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Se interrumpió el refinamiento. Vuelve a intentarlo.".into()))
                }
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if let Some(outcome) = outcome {
                match (refinement.target, outcome) {
                    (RefinementTarget::LastResult, Ok(refined)) => self.apply_refinement(refined),
                    (RefinementTarget::History { entry_id, provider }, Ok(refined)) => {
                        self.save_history_refinement(&entry_id, provider, refined);
                    }
                    (_, Err(error)) => self.show_toast(error),
                }
                changed = true;
            } else {
                self.pending_refinement = Some(refinement);
            }
        }

        while let Ok(outcome) = self.scan_rx.try_recv() {
            changed = true;
            self.is_scanning_models = false;
            match outcome.result {
                Ok(models) => {
                    if models.is_empty() {
                        self.show_toast("No se detectaron modelos compatibles en este proveedor.");
                    } else {
                        self.prefs
                            .discovered_models
                            .insert(outcome.provider, models.clone());
                        if outcome.provider == self.prefs.provider
                            && (outcome.auto_select_best || self.prefs.model.trim().is_empty())
                        {
                            self.prefs.model = models[0].clone();
                            self.model_field.value = self.prefs.model.clone();
                        }
                        let _ = preferences::save_all(&self.prefs);
                        self.show_toast(format!("Modelos escaneados: {}", models.len()));
                    }
                }
                Err(err) => {
                    self.show_toast(err);
                }
            }
        }

        if let Some(capture) = &self.capture {
            self.wave_phase = (self.wave_phase + 0.44) % std::f32::consts::TAU;
            let (seconds, peak, error) = match capture.progress.lock() {
                Ok(progress) => (
                    progress.samples as f64
                        / f64::from(capture.sample_rate)
                        / f64::from(capture.channels),
                    progress.peak,
                    progress.error.clone(),
                ),
                Err(_) => (
                    self.seconds,
                    0.0,
                    Some("No se pudo leer el estado del micrófono.".into()),
                ),
            };
            self.seconds = seconds;
            self.peak = peak;
            if let Some(error) = error {
                self.capture.take();
                self.peak = 0.0;
                self.dictation_state = DictationState::Failed(error);
            } else if seconds >= f64::from(MAX_SECONDS) {
                self.stop_and_transcribe(cx);
            }
            changed = true;
        } else if self.dictation_state.is_processing() || self.dictation_state.is_attempt_failed() {
            self.wave_phase = (self.wave_phase + 0.34) % std::f32::consts::TAU;
            changed = true;
        } else if let Ok(ws) = self.whisper_state.lock()
            && ws.downloading
        {
            changed = true;
        }

        #[cfg(target_os = "windows")]
        self.update_dictation_overlay();

        if changed {
            cx.notify();
        }
    }

    #[cfg(target_os = "windows")]
    fn update_dictation_overlay(&mut self) {
        if self.dictation_overlay.is_none() {
            self.dictation_overlay = crate::platform::dictation_overlay::DictationOverlay::new();
        }
        if let Some(overlay) = &mut self.dictation_overlay {
            overlay.sync(&self.dictation_state, self.peak);
        }
    }

    pub(crate) fn toggle_dictation(&mut self, cx: &mut Context<Self>) {
        if self.dictation_state.is_processing() {
            return;
        }
        if self.capture.is_some() {
            self.stop_and_transcribe(cx);
        } else {
            self.discard_last_result_refinement();
            self.text_injector.remember_foreground_target();
            match Capture::start() {
                Ok(capture) => {
                    self.capture = Some(capture);
                    self.seconds = 0.0;
                    self.peak = 0.0;
                    self.dictation_state = DictationState::Listening;
                }
                Err(error) => {
                    self.dictation_state = DictationState::Failed(format!("{error:#}"));
                }
            }
            cx.notify();
        }
    }

    pub(crate) fn stop_and_transcribe(&mut self, cx: &mut Context<Self>) {
        let Some(capture) = self.capture.take() else {
            return;
        };
        self.peak = 0.0;
        match capture.finish() {
            Ok(recording) => {
                self.seconds = recording.seconds;
                let _ = fs::remove_file(&recording.path);
                let has_key = !self.api_key.trim().is_empty();
                let req = TranscriptionRequest {
                    audio: recording.wav_16khz_mono,
                    mime_type: "audio/wav".into(),
                    model: self.prefs.model.clone(),
                    system_prompt: self.prefs.effective_system_prompt(has_key).to_string(),
                    provider: self.prefs.provider,
                };
                self.launch_transcription(req, false);
            }
            Err(error) => {
                self.dictation_state = DictationState::Failed(format!("{error:#}"));
            }
        }
        cx.notify();
    }

    pub(crate) fn launch_transcription(&mut self, request: TranscriptionRequest, force_whisper_only: bool) {
        self.discard_last_result_refinement();
        if let Some(prev) = self.transcription_cancel.take() {
            prev.store(true, Ordering::Relaxed);
        }
        self.last_request = Some(request.clone());
        let cancel_flag = Arc::new(AtomicBool::new(false));
        self.transcription_cancel = Some(cancel_flag.clone());

        let ws_guard = self.whisper_state.lock().ok();
        let whisper_available = ws_guard.as_ref().map(|w| w.available).unwrap_or(false);
        let whisper_model = ws_guard.as_ref().and_then(|w| w.model);
        drop(ws_guard);

        let gemini_key = if self.prefs.provider == AiProvider::Gemini {
            self.api_key.clone()
        } else {
            secrets::load_api_key(AiProvider::Gemini)
        };

        let config = TranscriptionJobConfig {
            request,
            api_key: self.api_key.clone(),
            endpoint: self.prefs.endpoint.clone(),
            provider_enabled: self.prefs.provider_enabled,
            whisper_enabled: self.prefs.whisper_enabled,
            whisper_available,
            whisper_model,
            whisper_language: self.prefs.whisper_language,
            whisper_llm_refinement: self.prefs.whisper_llm_refinement,
            gemini_key,
            auto_inject: self.prefs.auto_inject,
            active_quota: self.quota_exhaustion.clone(),
            force_whisper_only,
        };
        coordinator::spawn_transcription(config, cancel_flag, self.coord_tx.clone());
    }

    pub(crate) fn cancel_dictation(&mut self, window: Option<&mut Window>, cx: &mut Context<Self>) {
        if self.active_dialog != ActiveDialog::None {
            self.active_dialog = ActiveDialog::None;
            if let Some(backdrop) = self.about_backdrop.take() {
                cx.drop_image(backdrop, window);
            }
            cx.notify();
            return;
        }
        if let Some(capture) = self.capture.take() {
            self.seconds = 0.0;
            self.peak = 0.0;
            let _ = capture.cancel();
            self.show_toast("Grabación cancelada");
        }
        if let Some(flag) = self.transcription_cancel.take() {
            flag.store(true, Ordering::Relaxed);
        }
        self.discard_last_result_refinement();
        self.dictation_state = DictationState::Idle;
        cx.notify();
    }

    pub(crate) fn handle_dropped_files(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let Some(target) = paths.first() else {
            return;
        };
        if !target.is_file() {
            return;
        }
        let ext = target
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();

        let (mime_type, is_image) = match ext.as_str() {
            "png" => ("image/png", true),
            "jpg" | "jpeg" => ("image/jpeg", true),
            "webp" => ("image/webp", true),
            "bmp" => ("image/bmp", true),
            "gif" => ("image/gif", true),
            "mp3" => ("audio/mp3", false),
            "m4a" => ("audio/m4a", false),
            "ogg" => ("audio/ogg", false),
            "flac" => ("audio/flac", false),
            "aac" => ("audio/aac", false),
            "wma" => ("audio/wma", false),
            "wav" => ("audio/wav", false),
            _ => {
                self.show_toast("Formato no compatible. Arrastra un audio o una imagen.");
                cx.notify();
                return;
            }
        };

        let Ok(bytes) = fs::read(target) else {
            self.show_toast("No se pudo leer el archivo arrastrado.");
            cx.notify();
            return;
        };

        let has_key = !self.api_key.trim().is_empty();
        let prompt = if is_image {
            include_str!("../../assets/prompts/ocr.md").trim_ascii_end().to_string()
        } else {
            self.prefs.effective_system_prompt(has_key).to_string()
        };

        let req = TranscriptionRequest {
            audio: bytes,
            mime_type: mime_type.into(),
            model: self.prefs.model.clone(),
            system_prompt: prompt,
            provider: self.prefs.provider,
        };
        self.launch_transcription(req, false);
        cx.notify();
    }

    pub(crate) fn scan_models(&mut self, auto_select_best: bool, key_override: Option<String>) {
        let key = key_override.unwrap_or_else(|| self.api_key.clone());
        if key.trim().is_empty() || self.is_scanning_models {
            return;
        }
        self.is_scanning_models = true;
        let provider = self.prefs.provider;
        let endpoint = self.prefs.endpoint.clone();
        let tx = self.scan_tx.clone();
        std::thread::Builder::new()
            .name("lyraflow-scan".into())
            .spawn(move || {
                let result = scanner::discover_models(provider, &key, &endpoint)
                    .map(|items| items.into_iter().map(|m| m.id).collect());
                let _ = tx.send(ScanOutcome {
                    provider,
                    auto_select_best,
                    result,
                });
            })
            .ok();
    }

    pub(crate) fn update_api_key(&mut self, new_key: String, cx: &mut Context<Self>) {
        let was_empty = self.api_key.trim().is_empty();
        let trimmed = new_key.trim().to_string();
        self.api_key = trimmed.clone();
        self.api_key_field.value = trimmed.clone();
        self.dialog_api_key_field.value = trimmed.clone();

        if let Err(err) = secrets::save_api_key(self.prefs.provider, &trimmed) {
            self.show_toast(err);
        }
        self.quota_exhaustion = None;

        if was_empty && !trimmed.is_empty() && self.prefs.prompt_mode == SystemPromptMode::Literal {
            self.prefs.prompt_mode = SystemPromptMode::Smart;
            self.prefs.system_prompt = preferences::DEFAULT_SYSTEM_PROMPT.to_string();
            self.prompt_field.value = self.prefs.system_prompt.clone();
            let _ = preferences::save_all(&self.prefs);
        }

        if !trimmed.is_empty() {
            self.scan_models(
                was_empty || self.prefs.model.trim().is_empty(),
                Some(trimmed),
            );
        }
        cx.notify();
    }

    pub(crate) fn select_provider(&mut self, provider: AiProvider, cx: &mut Context<Self>) {
        if self.prefs.provider == provider {
            return;
        }
        self.prefs.provider = provider;
        self.prefs.endpoint = provider.default_endpoint().to_string();
        self.endpoint_field.value = self.prefs.endpoint.clone();

        let saved_models = self
            .prefs
            .discovered_models
            .get(&provider)
            .cloned()
            .unwrap_or_default();
        self.prefs.model = saved_models.first().cloned().unwrap_or_else(|| {
            if provider == AiProvider::MiniMax {
                "asr-1.0".into()
            } else {
                String::new()
            }
        });
        self.model_field.value = self.prefs.model.clone();

        self.api_key = secrets::load_api_key(provider);
        self.api_key_field.value = self.api_key.clone();
        self.dialog_api_key_field.value = self.api_key.clone();

        self.save_prefs(cx);

        if !self.api_key.trim().is_empty() && saved_models.is_empty() {
            self.scan_models(self.prefs.model.trim().is_empty(), None);
        }
    }

    pub(crate) fn restart_global_shortcuts(&mut self) {
        self.global_shortcut = None;
        self.global_shortcut = Some(WindowsGlobalShortcut::start(
            self.prefs.shortcut.clone(),
            self.prefs.cancel_shortcut.clone(),
            self.hotkey_tx.clone(),
        ));
    }

    pub(crate) fn clear_result(&mut self, cx: &mut Context<Self>) {
        self.discard_last_result_refinement();
        self.dictation_state = DictationState::Idle;
        self.seconds = 0.0;
        self.peak = 0.0;
        cx.notify();
    }

    pub(crate) fn save_prefs(&mut self, cx: &mut Context<Self>) {
        if !self.history_enabled() && self.destination == Destination::History {
            self.destination = Destination::Home;
        }
        if let Err(error) = preferences::save_all(&self.prefs) {
            self.show_toast(error);
        }
        cx.notify();
    }

    pub(crate) fn set_theme(&mut self, theme: ThemeName, cx: &mut Context<Self>) {
        self.prefs.appearance.theme = theme;
        self.save_prefs(cx);
    }

    pub(crate) fn set_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        self.prefs.appearance.mode = mode;
        platform_win::apply_window_dark_mode(
            self.hwnd,
            self.prefs.appearance.resolved_dark(self.system_dark),
        );
        self.save_prefs(cx);
    }

    pub(crate) fn toggle_mode(&mut self, _: &ToggleMode, _: &mut Window, cx: &mut Context<Self>) {
        let dark = self.prefs.appearance.resolved_dark(self.system_dark);
        let mode = if dark {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        self.set_mode(mode, cx);
    }

    pub(crate) fn cycle_mode(&mut self, cx: &mut Context<Self>) {
        let mode = match self.prefs.appearance.mode {
            ThemeMode::System => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::System,
        };
        self.set_mode(mode, cx);
    }

    pub(crate) fn open_about(&mut self, _: &OpenAbout, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_dialog == ActiveDialog::About { return; }
        if let Some(old) = self.about_backdrop.take() {
            cx.drop_image(old, Some(window));
        }
        self.about_backdrop = modal_backdrop::capture(window);
        self.active_dialog = ActiveDialog::About;
        cx.notify();
    }

    pub(crate) fn check_updates(&mut self, cx: &mut Context<Self>) {
        if matches!(self.update_state, updates::State::Checking) { return; }
        let (tx, rx) = mpsc::channel();
        self.update_rx = Some(rx);
        self.update_state = updates::State::Checking;
        std::thread::spawn(move || { let _ = tx.send(updates::check(about::VERSION)); });
        cx.notify();
    }

    pub(crate) fn close_about(&mut self, _: &CloseAbout, window: &mut Window, cx: &mut Context<Self>) {
        self.active_dialog = ActiveDialog::None;
        if let Some(backdrop) = self.about_backdrop.take() {
            cx.drop_image(backdrop, Some(window));
        }
        cx.notify();
    }

    pub(crate) fn inject_last_result(&mut self, cx: &mut Context<Self>) {
        if let DictationState::Completed { refined_text, .. } = &self.dictation_state {
            let text = refined_text.clone();
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            let injector = std::mem::take(&mut self.text_injector);
            std::thread::spawn(move || {
                injector.inject(&text);
            });
            self.show_toast("Texto copiado e insertado");
            cx.notify();
        }
    }

    pub(crate) fn whisper_result_text(&self) -> Option<&str> {
        match &self.dictation_state {
            DictationState::Completed { provider, raw_text, .. }
                if provider == providers::WHISPER_LOCAL_PROVIDER && !raw_text.trim().is_empty() =>
            {
                Some(raw_text)
            }
            _ => None,
        }
    }

    pub(crate) fn refine_last_result(&mut self, cx: &mut Context<Self>) {
        let Some(text) = self.whisper_result_text().map(str::to_owned) else {
            return;
        };
        self.start_refinement(RefinementTarget::LastResult, text, cx);
    }

    pub(crate) fn refine_history_entry(&mut self, entry_id: &str, cx: &mut Context<Self>) {
        let Some(text) = self
            .history_entries
            .iter()
            .find(|entry| entry.id == entry_id)
            .and_then(TranscriptionHistoryEntry::whisper_text)
            .map(str::to_owned)
        else {
            return;
        };
        let target = RefinementTarget::History {
            entry_id: entry_id.to_owned(),
            provider: self.prefs.provider,
        };
        self.start_refinement(target, text, cx);
    }

    fn start_refinement(&mut self, target: RefinementTarget, text: String, cx: &mut Context<Self>) {
        if self.is_refining() {
            return;
        }
        let provider = self.prefs.provider;
        let key = self.api_key.clone();
        let endpoint = self.prefs.endpoint.clone();
        let model = self.prefs.model.clone();
        let prompt = self.prefs.effective_system_prompt(!key.trim().is_empty()).to_owned();
        let (sender, receiver) = mpsc::channel();
        match std::thread::Builder::new().name("lyraflow-refine".into()).spawn(move || {
            let result = providers::refine_cloud(provider, &key, &endpoint, &model, &prompt, &text)
                .map_err(|error| error.message().to_owned());
            let _ = sender.send(result);
        }) {
            Ok(_) => self.pending_refinement = Some(PendingRefinement { target, receiver }),
            Err(error) => self.show_toast(format!("No se pudo iniciar el refinamiento: {error}")),
        }
        cx.notify();
    }

    pub(crate) fn is_refining(&self) -> bool {
        self.pending_refinement.is_some()
    }

    pub(crate) fn is_refining_last_result(&self) -> bool {
        matches!(
            self.pending_refinement.as_ref().map(|refinement| &refinement.target),
            Some(RefinementTarget::LastResult)
        )
    }

    pub(crate) fn is_refining_history_entry(&self, entry_id: &str) -> bool {
        matches!(
            self.pending_refinement.as_ref().map(|refinement| &refinement.target),
            Some(RefinementTarget::History { entry_id: id, .. }) if id == entry_id
        )
    }

    fn discard_last_result_refinement(&mut self) {
        if self.is_refining_last_result() {
            self.pending_refinement = None;
        }
    }

    fn save_history_refinement(&mut self, entry_id: &str, provider: AiProvider, text: String) {
        if !self.history_enabled() {
            return;
        }
        let Some(entry) = history::refined_copy(
            &self.history_entries,
            entry_id,
            provider.label(),
            text,
            history::now_millis(),
        ) else {
            return;
        };
        let mut updated = self.history_entries.clone();
        updated.insert(0, entry);
        match history::save_history(&updated, self.prefs.history_retention.hours()) {
            Ok(saved) => {
                self.history_entries = saved;
                self.show_toast("Versión refinada guardada en el historial");
            }
            Err(error) => self.show_toast(format!("No se pudo guardar la versión refinada: {error}")),
        }
    }

    fn apply_refinement(&mut self, refined: String) {
        let DictationState::Completed { refined_text, history_id, .. } = &mut self.dictation_state
        else {
            return;
        };
        *refined_text = refined.clone();
        if self.prefs.history_retention != HistoryRetention::Disabled
            && let Some(id) = history_id
            && let Some(index) = self.history_entries.iter().position(|entry| &entry.id == id)
        {
            let mut updated = self.history_entries.clone();
            updated[index].refined_text = refined;
            match history::save_history(&updated, self.prefs.history_retention.hours()) {
                Ok(saved) => self.history_entries = saved,
                Err(error) => {
                    self.show_toast(format!("Texto refinado. Falló el guardado en el historial: {error}"));
                    return;
                }
            }
        }
        self.show_toast("Texto refinado");
    }

    pub(crate) fn history_enabled(&self) -> bool {
        self.prefs.history_retention != HistoryRetention::Disabled
    }

    pub(crate) fn visible_destinations(&self) -> Vec<Destination> {
        if self.history_enabled() {
            vec![
                Destination::Home,
                Destination::History,
                Destination::Settings,
            ]
        } else {
            vec![Destination::Home, Destination::Settings]
        }
    }

    pub(crate) fn is_aurora(&self) -> bool {
        self.prefs.appearance.theme == ThemeName::Aurora
    }

    pub(crate) fn platform_subtitle(&self) -> String {
        let hk_status = self
            .global_shortcut
            .as_ref()
            .map(|h| h.status.as_str())
            .unwrap_or("Pendiente");
        format!("Windows · {hk_status}")
    }
}

