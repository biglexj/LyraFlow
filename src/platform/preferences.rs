//! Preferencias locales de la aplicación nativa de LyraFlow.
//!
//! Guarda su propia configuración en `%LOCALAPPDATA%\LyraFlow-gpui-demo\appearance.txt`
//! sin leer ni escribir las preferencias de la instalación de Compose.

use crate::platform::win::KeyboardShortcut;
use crate::ui::theme::{Appearance, ThemeMode, ThemeName};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

/// Nombre del archivo de preferencias.
pub const FILE_NAME: &str = "appearance.txt";

pub const DEFAULT_SYSTEM_PROMPT: &str = include_str!("../../assets/prompts/smart.md").trim_ascii_end();

pub const LITERAL_SYSTEM_PROMPT: &str =
    include_str!("../../assets/prompts/literal.md").trim_ascii_end();

pub const CUSTOM_SYSTEM_PROMPT_EXAMPLE: &str =
    include_str!("../../assets/prompts/custom-example.md").trim_ascii_end();

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HistoryRetention {
    Disabled,
    Hours24,
    Hours48,
    Hours72,
}

impl HistoryRetention {
    pub fn hours(self) -> u64 {
        match self {
            HistoryRetention::Disabled => 0,
            HistoryRetention::Hours24 => 24,
            HistoryRetention::Hours48 => 48,
            HistoryRetention::Hours72 => 72,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            HistoryRetention::Disabled => "Desactivado",
            HistoryRetention::Hours24 => "24 horas",
            HistoryRetention::Hours48 => "48 horas",
            HistoryRetention::Hours72 => "72 horas",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            HistoryRetention::Disabled => "disabled",
            HistoryRetention::Hours24 => "24h",
            HistoryRetention::Hours48 => "48h",
            HistoryRetention::Hours72 => "72h",
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        match value {
            "disabled" => Some(HistoryRetention::Disabled),
            "24h" => Some(HistoryRetention::Hours24),
            "48h" => Some(HistoryRetention::Hours48),
            "72h" => Some(HistoryRetention::Hours72),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum AiProvider {
    Gemini,
    OpenAiCompatible,
    MiniMax,
}

impl AiProvider {
    pub fn label(self) -> &'static str {
        match self {
            AiProvider::Gemini => "Gemini",
            AiProvider::OpenAiCompatible => "OpenAI",
            AiProvider::MiniMax => "MiniMax",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            AiProvider::Gemini => "gemini",
            AiProvider::OpenAiCompatible => "openai",
            AiProvider::MiniMax => "minimax",
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        match value {
            "gemini" => Some(AiProvider::Gemini),
            "openai" => Some(AiProvider::OpenAiCompatible),
            "minimax" => Some(AiProvider::MiniMax),
            _ => None,
        }
    }

    pub fn default_endpoint(self) -> &'static str {
        match self {
            AiProvider::Gemini => "https://generativelanguage.googleapis.com/v1beta",
            AiProvider::OpenAiCompatible => "https://api.openai.com/v1/chat/completions",
            AiProvider::MiniMax => "https://api.minimax.io/v1",
        }
    }

    pub fn api_key_env_var(self) -> &'static str {
        match self {
            AiProvider::Gemini => "GEMINI_API_KEY",
            AiProvider::OpenAiCompatible => "OPENAI_API_KEY",
            AiProvider::MiniMax => "MINIMAX_API_KEY",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SystemPromptMode {
    Smart,
    Literal,
    Custom,
}

impl SystemPromptMode {
    pub fn label(self) -> &'static str {
        match self {
            SystemPromptMode::Smart => "Inteligente",
            SystemPromptMode::Literal => "Voz original",
            SystemPromptMode::Custom => "Personalizado",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            SystemPromptMode::Smart => "Refina puntuación, formato y corrige muletillas",
            SystemPromptMode::Literal => {
                "Conserva tus palabras, con puntuación y párrafos para facilitar la lectura"
            }
            SystemPromptMode::Custom => {
                "Define cómo quieres que la IA edite y dé formato a tu dictado"
            }
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            SystemPromptMode::Smart => "smart",
            SystemPromptMode::Literal => "literal",
            SystemPromptMode::Custom => "custom",
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        match value {
            "smart" => Some(SystemPromptMode::Smart),
            "literal" => Some(SystemPromptMode::Literal),
            "custom" => Some(SystemPromptMode::Custom),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WhisperLanguage {
    Auto,
    Spanish,
    English,
    Portuguese,
    German,
    French,
    Italian,
    Russian,
    Japanese,
    Chinese,
}

impl WhisperLanguage {
    pub const ALL: &'static [WhisperLanguage] = &[
        WhisperLanguage::Auto,
        WhisperLanguage::Spanish,
        WhisperLanguage::English,
        WhisperLanguage::Portuguese,
        WhisperLanguage::German,
        WhisperLanguage::French,
        WhisperLanguage::Italian,
        WhisperLanguage::Russian,
        WhisperLanguage::Japanese,
        WhisperLanguage::Chinese,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WhisperLanguage::Auto => "Automático (Idioma del sistema)",
            WhisperLanguage::Spanish => "Español",
            WhisperLanguage::English => "Inglés",
            WhisperLanguage::Portuguese => "Portugués",
            WhisperLanguage::German => "Alemán",
            WhisperLanguage::French => "Francés",
            WhisperLanguage::Italian => "Italiano",
            WhisperLanguage::Russian => "Ruso",
            WhisperLanguage::Japanese => "Japonés",
            WhisperLanguage::Chinese => "Chino",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            WhisperLanguage::Auto => "auto",
            WhisperLanguage::Spanish => "es",
            WhisperLanguage::English => "en",
            WhisperLanguage::Portuguese => "pt",
            WhisperLanguage::German => "de",
            WhisperLanguage::French => "fr",
            WhisperLanguage::Italian => "it",
            WhisperLanguage::Russian => "ru",
            WhisperLanguage::Japanese => "ja",
            WhisperLanguage::Chinese => "zh",
        }
    }

    pub fn from_code(value: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|lang| lang.code() == value)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AppPreferences {
    pub appearance: Appearance,
    pub auto_inject: bool,
    pub launch_at_startup: bool,
    pub history_retention: HistoryRetention,
    pub provider: AiProvider,
    pub provider_enabled: bool,
    pub whisper_enabled: bool,
    pub model: String,
    pub endpoint: String,
    pub prompt_mode: SystemPromptMode,
    pub system_prompt: String,
    pub whisper_language: WhisperLanguage,
    pub whisper_llm_refinement: bool,
    pub shortcut: KeyboardShortcut,
    pub cancel_shortcut: KeyboardShortcut,
    pub discovered_models: BTreeMap<AiProvider, Vec<String>>,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            appearance: Appearance::default(),
            auto_inject: true,
            launch_at_startup: true,
            history_retention: HistoryRetention::Hours24,
            provider: AiProvider::Gemini,
            provider_enabled: true,
            whisper_enabled: true,
            model: String::new(),
            endpoint: AiProvider::Gemini.default_endpoint().to_string(),
            prompt_mode: SystemPromptMode::Smart,
            system_prompt: DEFAULT_SYSTEM_PROMPT.to_string(),
            whisper_language: WhisperLanguage::Auto,
            whisper_llm_refinement: false,
            shortcut: KeyboardShortcut::default_primary(),
            cancel_shortcut: KeyboardShortcut::default_cancel(),
            discovered_models: BTreeMap::new(),
        }
    }
}

impl AppPreferences {
    pub fn available_models(&self, provider: AiProvider) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(list) = self.discovered_models.get(&provider) {
            for item in list {
                let trimmed = item.trim();
                if !trimmed.is_empty() && !out.iter().any(|existing| existing == trimmed) {
                    out.push(trimmed.to_string());
                }
            }
        }
        let current = self.model.trim();
        if provider == self.provider
            && !current.is_empty()
            && !out.iter().any(|existing| existing == current)
        {
            out.insert(0, current.to_string());
        }
        out
    }

    pub fn effective_system_prompt(&self, has_api_key: bool) -> &str {
        if !has_api_key {
            return LITERAL_SYSTEM_PROMPT;
        }
        match self.prompt_mode {
            SystemPromptMode::Smart => DEFAULT_SYSTEM_PROMPT,
            SystemPromptMode::Literal => LITERAL_SYSTEM_PROMPT,
            SystemPromptMode::Custom => {
                if self.system_prompt.trim().is_empty() {
                    DEFAULT_SYSTEM_PROMPT
                } else {
                    &self.system_prompt
                }
            }
        }
    }
}

/// Carpeta de configuración del sistema (con respaldo de compatibilidad `LyraFlow-gpui-demo`).
fn app_dir_for(win_name: &str, unix_name: &str) -> Option<PathBuf> {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return Some(PathBuf::from(local).join(win_name));
    }
    if let Ok(config) = std::env::var("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(config).join(unix_name));
    }
    if let Ok(home) = std::env::var("HOME") {
        return Some(PathBuf::from(home).join(".config").join(unix_name));
    }
    None
}

fn preferences_dir() -> Option<PathBuf> {
    let (win_name, unix_name) = crate::platform::single_instance::data_dir_names();
    app_dir_for(win_name, unix_name)
}

fn legacy_preferences_dir() -> Option<PathBuf> {
    app_dir_for("LyraFlow-gpui-demo", "lyraflow-gpui-demo")
}

/// Ruta del archivo de preferencias, si el sistema expone una carpeta de usuario.
pub fn preferences_path() -> Option<PathBuf> {
    preferences_dir().map(|directory| directory.join(FILE_NAME))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SavedWindowBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

fn window_state_path() -> Option<PathBuf> {
    preferences_dir().map(|directory| directory.join("window_state.txt"))
}

pub fn load_window_bounds() -> Option<SavedWindowBounds> {
    let path = window_state_path()?;
    let raw = fs::read_to_string(path).ok()?;
    let mut x = None;
    let mut y = None;
    let mut width = None;
    let mut height = None;
    let mut maximized = false;
    for line in raw.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let v = v.trim();
        match k.trim() {
            "x" => x = v.parse::<f32>().ok(),
            "y" => y = v.parse::<f32>().ok(),
            "width" => width = v.parse::<f32>().ok(),
            "height" => height = v.parse::<f32>().ok(),
            "maximized" => maximized = v == "true",
            _ => {}
        }
    }
    Some(SavedWindowBounds {
        x: x?,
        y: y?,
        width: width?,
        height: height?,
        maximized,
    })
}

const WINDOW_ASPECT: f32 = 4.0 / 3.0;

pub fn tamano_inicial_4_3(
    alto_pantalla: gpui::Pixels,
    area: gpui::Size<gpui::Pixels>,
    minimo: gpui::Size<gpui::Pixels>,
) -> gpui::Size<gpui::Pixels> {
    let alto_preferido = alto_pantalla * (2.0 / 3.0);
    let alto_minimo = minimo.height.max(minimo.width / WINDOW_ASPECT);
    let alto_maximo = area.height.min(area.width / WINDOW_ASPECT);
    let alto = alto_preferido.max(alto_minimo).min(alto_maximo);
    gpui::size(
        (alto * WINDOW_ASPECT).max(minimo.width),
        alto.max(minimo.height),
    )
    .min(&area)
}

pub fn resolve_window_bounds(cx: &gpui::App) -> (gpui::WindowBounds, bool) {
    use gpui::{Bounds, WindowBounds, point, px, size};
    let minimo = size(px(480.0), px(520.0));
    let default_bounds = cx.primary_display().map_or_else(
        || Bounds::centered(None, size(px(960.0), px(720.0)), cx),
        |monitor| {
            let db = monitor.bounds();
            let area = size(db.size.width, (db.size.height - px(48.0)).max(db.size.height * 0.88));
            let tamano = tamano_inicial_4_3(db.size.width.min(db.size.height), area, minimo);
            Bounds::centered(None, tamano, cx)
        },
    );
    let Some(saved) = load_window_bounds() else {
        return (WindowBounds::Windowed(default_bounds), true);
    };
    let w = saved.width.max(480.0);
    let h = saved.height.max(520.0);
    let restored = cx
        .displays()
        .into_iter()
        .find_map(|d| {
            let db = d.bounds();
            let dx = f32::from(db.origin.x);
            let dy = f32::from(db.origin.y);
            let dw = f32::from(db.size.width);
            let dh = f32::from(db.size.height);
            let ix0 = saved.x.max(dx);
            let iy0 = saved.y.max(dy);
            let ix1 = (saved.x + w).min(dx + dw);
            let iy1 = (saved.y + h).min(dy + dh);
            if saved.y >= dy && (ix1 - ix0) >= 120.0 && (iy1 - iy0) >= 80.0 {
                Some(Bounds {
                    origin: point(px(saved.x), px(saved.y)),
                    size: size(px(w.min(dw).max(480.0)), px(h.min(dh).max(520.0))),
                })
            } else {
                None
            }
        });

    if saved.maximized {
        (WindowBounds::Maximized(restored.unwrap_or(default_bounds)), false)
    } else {
        match restored {
            Some(bounds) => (WindowBounds::Windowed(bounds), false),
            None => (WindowBounds::Windowed(default_bounds), true),
        }
    }
}

#[cfg(windows)]
pub fn ajustar_marco_inicial(
    window: &gpui::Window,
    cx: &gpui::App,
    min_w: f32,
    min_h: f32,
) {
    use gpui::{px, size};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    if window.is_maximized() {
        return;
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        dw_flags: u32,
    }
    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MonitorFromWindow(hwnd: isize, dw_flags: u32) -> isize;
        fn GetMonitorInfoW(hmonitor: isize, lpmi: *mut MonitorInfo) -> i32;
        fn GetWindowRect(hwnd: isize, lp_rect: *mut Rect) -> i32;
        fn GetClientRect(hwnd: isize, lp_rect: *mut Rect) -> i32;
        fn SetWindowPos(hwnd: isize, insert_after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    }
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmGetWindowAttribute(hwnd: isize, dw_attribute: u32, pv_attribute: *mut Rect, cb_attribute: u32) -> i32;
    }

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let hwnd = handle.hwnd.get();
    let mut monitor = MonitorInfo {
        cb_size: std::mem::size_of::<MonitorInfo>() as u32,
        rc_monitor: Rect::default(),
        rc_work: Rect::default(),
        dw_flags: 0,
    };
    let mut exterior = Rect::default();
    let mut marco = Rect::default();
    let mut cliente = Rect::default();
    let escala = window.scale_factor();
    unsafe {
        let pantalla = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if pantalla == 0
            || GetMonitorInfoW(pantalla, &mut monitor) == 0
            || GetWindowRect(hwnd, &mut exterior) == 0
            || GetClientRect(hwnd, &mut cliente) == 0
            || DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                &mut marco,
                std::mem::size_of::<Rect>() as u32,
            ) != 0
        {
            return;
        }
        let area = monitor.rc_work;
        let ancho_area = area.right - area.left;
        let alto_area = area.bottom - area.top;
        let ancho_marco = marco.right - marco.left;
        let alto_marco = marco.bottom - marco.top;
        let mon_w = monitor.rc_monitor.right - monitor.rc_monitor.left;
        let mon_h = monitor.rc_monitor.bottom - monitor.rc_monitor.top;
        let tamano = tamano_inicial_4_3(
            px(mon_w.min(mon_h) as f32),
            size(px(ancho_area as f32), px(alto_area as f32)),
            size(
                px(min_w) * escala + px((ancho_marco - cliente.right) as f32),
                px(min_h) * escala + px((alto_marco - cliente.bottom) as f32),
            ),
        );
        let ancho = f32::from(tamano.width).round() as i32;
        let alto = f32::from(tamano.height).round() as i32;
        let win_x = area.left + (ancho_area - ancho) / 2 + exterior.left - marco.left;
        let win_y = area.top + (alto_area - alto) / 2 + exterior.top - marco.top;
        let win_w = ancho + (exterior.right - exterior.left) - ancho_marco;
        let win_h = alto + (exterior.bottom - exterior.top) - alto_marco;
        cx.foreground_executor()
            .spawn(async move {
                let _ = SetWindowPos(
                    hwnd,
                    0,
                    win_x,
                    win_y,
                    win_w,
                    win_h,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
            })
            .detach();
    }
}

pub fn save_window_bounds(window: &gpui::Window) {
    let Some(path) = window_state_path() else {
        return;
    };
    let maximized = window.is_maximized();
    let prev = load_window_bounds();
    let state = if maximized {
        if let Some(mut p) = prev {
            p.maximized = true;
            p
        } else {
            SavedWindowBounds {
                x: 0.0,
                y: 0.0,
                width: 1080.0,
                height: 760.0,
                maximized: true,
            }
        }
    } else {
        let b = window.bounds();
        SavedWindowBounds {
            x: f32::from(b.origin.x),
            y: f32::from(b.origin.y),
            width: f32::from(b.size.width).max(480.0),
            height: f32::from(b.size.height).max(520.0),
            maximized: false,
        }
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let body = format!(
        "x={}\ny={}\nwidth={}\nheight={}\nmaximized={}\n",
        state.x, state.y, state.width, state.height, state.maximized
    );
    let _ = fs::write(path, body);
}

#[allow(dead_code)]
pub fn load() -> Appearance {
    load_all().appearance
}

pub fn load_all() -> AppPreferences {
    if let Some(path) = preferences_path()
        && path.is_file()
    {
        return load_all_from(&path);
    }
    if !crate::platform::single_instance::is_dev_mode()
        && let Some(legacy_dir) = legacy_preferences_dir()
    {
        let legacy_path = legacy_dir.join(FILE_NAME);
        if legacy_path.is_file() {
            return load_all_from(&legacy_path);
        }
    }
    AppPreferences::default()
}

#[allow(dead_code)]
pub fn load_from(path: &Path) -> Appearance {
    load_all_from(path).appearance
}

pub fn load_all_from(path: &Path) -> AppPreferences {
    match fs::read_to_string(path) {
        Ok(content) => parse_all(&content),
        Err(_) => AppPreferences::default(),
    }
}

#[allow(dead_code)]
pub fn parse(content: &str) -> Appearance {
    parse_all(content).appearance
}

pub fn parse_all(content: &str) -> AppPreferences {
    let mut prefs = AppPreferences::default();
    for line in content.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "theme" => {
                if let Some(theme) = ThemeName::from_id(value) {
                    prefs.appearance.theme = theme;
                }
            }
            "mode" => {
                if let Some(mode) = ThemeMode::from_id(value) {
                    prefs.appearance.mode = mode;
                }
            }
            "auto_inject" => {
                if let Ok(flag) = value.parse() {
                    prefs.auto_inject = flag;
                }
            }
            "launch_at_startup" => {
                if let Ok(flag) = value.parse() {
                    prefs.launch_at_startup = flag;
                }
            }
            "history_retention" => {
                if let Some(retention) = HistoryRetention::from_id(value) {
                    prefs.history_retention = retention;
                }
            }
            "provider" => {
                if let Some(provider) = AiProvider::from_id(value) {
                    prefs.provider = provider;
                }
            }
            "provider_enabled" => {
                if let Ok(flag) = value.parse() {
                    prefs.provider_enabled = flag;
                }
            }
            "whisper_enabled" => {
                if let Ok(flag) = value.parse() {
                    prefs.whisper_enabled = flag;
                }
            }
            "model" => {
                prefs.model = value.to_string();
            }
            "endpoint" => {
                if !value.is_empty() {
                    prefs.endpoint = value.to_string();
                }
            }
            "prompt_mode" => {
                if let Some(mode) = SystemPromptMode::from_id(value) {
                    prefs.prompt_mode = mode;
                }
            }
            "system_prompt_b64" => {
                use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
                if let Ok(bytes) = BASE64.decode(value)
                    && let Ok(decoded) = String::from_utf8(bytes)
                {
                    prefs.system_prompt = decoded;
                }
            }
            "whisper_language" => {
                if let Some(lang) = WhisperLanguage::from_code(value) {
                    prefs.whisper_language = lang;
                }
            }
            "whisper_llm_refinement" => {
                if let Ok(flag) = value.parse() {
                    prefs.whisper_llm_refinement = flag;
                }
            }
            "shortcut" => {
                if let Some(sc) = KeyboardShortcut::parse(value) {
                    prefs.shortcut = sc;
                }
            }
            "cancel_shortcut" => {
                if let Some(sc) = KeyboardShortcut::parse(value) {
                    prefs.cancel_shortcut = sc;
                }
            }
            key_name if key_name.starts_with("discovered.") => {
                if let Some(prov_id) = key_name.strip_prefix("discovered.")
                    && let Some(provider) = AiProvider::from_id(prov_id)
                {
                    let models: Vec<String> = value
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if !models.is_empty() {
                        prefs.discovered_models.insert(provider, models);
                    }
                }
            }
            _ => {}
        }
    }
    if prefs.cancel_shortcut.conflicts_with(&prefs.shortcut) {
        prefs.cancel_shortcut = KeyboardShortcut::default_cancel();
    }
    if prefs.endpoint.trim().is_empty() {
        prefs.endpoint = prefs.provider.default_endpoint().to_string();
    }
    prefs
}

#[allow(dead_code)]
pub fn save(appearance: Appearance) -> Result<(), String> {
    let mut prefs = load_all();
    prefs.appearance = appearance;
    save_all(&prefs)
}

pub fn save_all(prefs: &AppPreferences) -> Result<(), String> {
    let path =
        preferences_path().ok_or("No se encontró la carpeta de preferencias del sistema.")?;
    save_all_to(&path, prefs)
}

#[allow(dead_code)]
pub fn save_to(path: &Path, appearance: Appearance) -> Result<(), String> {
    let mut prefs = load_all_from(path);
    prefs.appearance = appearance;
    save_all_to(path, &prefs)
}

pub fn save_all_to(path: &Path, prefs: &AppPreferences) -> Result<(), String> {
    use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("No se pudo crear la carpeta de preferencias: {error}"))?;
    }
    let prompt_b64 = BASE64.encode(prefs.system_prompt.as_bytes());
    let mut content = format!(
        "theme={}\nmode={}\nauto_inject={}\nlaunch_at_startup={}\nhistory_retention={}\nprovider={}\nprovider_enabled={}\nwhisper_enabled={}\nmodel={}\nendpoint={}\nprompt_mode={}\nsystem_prompt_b64={}\nwhisper_language={}\nwhisper_llm_refinement={}\nshortcut={}\ncancel_shortcut={}\n",
        prefs.appearance.theme.id(),
        prefs.appearance.mode.id(),
        prefs.auto_inject,
        prefs.launch_at_startup,
        prefs.history_retention.id(),
        prefs.provider.id(),
        prefs.provider_enabled,
        prefs.whisper_enabled,
        prefs.model,
        prefs.endpoint,
        prefs.prompt_mode.id(),
        prompt_b64,
        prefs.whisper_language.code(),
        prefs.whisper_llm_refinement,
        prefs.shortcut.serialize(),
        prefs.cancel_shortcut.serialize(),
    );
    for (provider, models) in &prefs.discovered_models {
        if !models.is_empty() {
            content.push_str(&format!(
                "discovered.{}={}\n",
                provider.id(),
                models.join(",")
            ));
        }
    }
    fs::write(path, content)
        .map_err(|error| format!("No se pudo guardar la preferencia de apariencia: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_file(label: &str) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("lyraflow-gpui-{label}-{timestamp}.txt"))
    }

    #[test]
    fn the_preference_survives_a_restart() {
        let path = temporary_file("appearance");
        let appearance = Appearance {
            theme: ThemeName::Classic,
            mode: ThemeMode::Dark,
        };
        save_to(&path, appearance).unwrap();
        assert_eq!(load_from(&path), appearance);
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn full_preferences_survive_a_restart() {
        let path = temporary_file("full");
        let mut discovered = BTreeMap::new();
        discovered.insert(
            AiProvider::OpenAiCompatible,
            vec!["custom-model-a".into(), "custom-model-b".into()],
        );
        let prefs = AppPreferences {
            appearance: Appearance {
                theme: ThemeName::Classic,
                mode: ThemeMode::Light,
            },
            auto_inject: false,
            launch_at_startup: false,
            history_retention: HistoryRetention::Hours72,
            provider: AiProvider::OpenAiCompatible,
            provider_enabled: true,
            whisper_enabled: false,
            model: "custom-model-a".into(),
            endpoint: "http://localhost:8080/v1/chat/completions".into(),
            prompt_mode: SystemPromptMode::Literal,
            system_prompt: "Mi prompt".into(),
            whisper_language: WhisperLanguage::Spanish,
            whisper_llm_refinement: true,
            shortcut: KeyboardShortcut::default_primary(),
            cancel_shortcut: KeyboardShortcut::default_cancel(),
            discovered_models: discovered,
        };
        save_all_to(&path, &prefs).unwrap();
        assert_eq!(load_all_from(&path), prefs);
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_missing_file_keeps_the_default_appearance() {
        let path = temporary_file("missing");
        assert_eq!(load_from(&path), Appearance::default());
    }

    #[test]
    fn unknown_values_fall_back_to_the_default() {
        let content = "theme=neon\nmode=sepia\n";
        assert_eq!(parse(content), Appearance::default());
        let partial = "theme=classic\n";
        let parsed = parse(partial);
        assert_eq!(parsed.theme, ThemeName::Classic);
        assert_eq!(parsed.mode, ThemeMode::System);
    }

    #[test]
    fn a_broken_file_does_not_block_the_demo() {
        let path = temporary_file("broken");
        fs::write(&path, "no se parece a una preferencia").unwrap();
        assert_eq!(load_from(&path), Appearance::default());
        fs::remove_file(&path).unwrap();
    }
}
