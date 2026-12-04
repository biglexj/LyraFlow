use super::*;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
#[cfg(target_os = "windows")]
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

// ============================================================================
// Whisper local (sidecar + instalador + refinamiento opcional con LLM)
// ============================================================================

pub const WHISPER_LOCAL_PROVIDER: &str = "Whisper local";

fn background_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[cfg(target_os = "windows")]
    {
        let mut command = Command::new(program);
        command.creation_flags(CREATE_NO_WINDOW.0);
        command
    }
    #[cfg(not(target_os = "windows"))]
    Command::new(program)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WhisperModel {
    Tiny,
    Base,
    Small,
    Medium,
    Large,
}

impl WhisperModel {
    pub const ALL: &'static [WhisperModel] = &[
        WhisperModel::Tiny,
        WhisperModel::Base,
        WhisperModel::Small,
        WhisperModel::Medium,
        WhisperModel::Large,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WhisperModel::Tiny => "Tiny",
            WhisperModel::Base => "Base",
            WhisperModel::Small => "Small",
            WhisperModel::Medium => "Medium",
            WhisperModel::Large => "Large",
        }
    }

    pub fn file_name(self) -> &'static str {
        match self {
            WhisperModel::Tiny => "ggml-tiny.bin",
            WhisperModel::Base => "ggml-base.bin",
            WhisperModel::Small => "ggml-small.bin",
            WhisperModel::Medium => "ggml-medium.bin",
            WhisperModel::Large => "ggml-large-v3.bin",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            WhisperModel::Tiny => "Ultra ligero y rápido (~75 MB).",
            WhisperModel::Base => "Dictado estándar rápido (~140 MB).",
            WhisperModel::Small => "Equilibrio entre precisión y velocidad (~460 MB).",
            WhisperModel::Medium => "Alta precisión para vocabulario amplio (~1.5 GB).",
            WhisperModel::Large => "Máxima precisión disponible (~3.1 GB).",
        }
    }
}

#[derive(Clone, Debug)]
pub struct WhisperSetupState {
    pub detail: String,
    pub available: bool,
    pub downloading: bool,
    pub progress: Option<f32>,
    pub model: Option<WhisperModel>,
}

pub fn whisper_root() -> PathBuf {
    let (win_name, unix_name) = crate::platform::single_instance::data_dir_names();
    if let Ok(local) = std::env::var("LOCALAPPDATA")
        && !local.trim().is_empty()
    {
        return PathBuf::from(local).join(win_name).join("whisper");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home)
        .join(".local")
        .join("share")
        .join(unix_name)
        .join("whisper")
}

pub fn whisper_model_path(model: WhisperModel) -> PathBuf {
    whisper_root().join("models").join(model.file_name())
}

pub fn whisper_executable() -> Option<PathBuf> {
    if let Ok(configured) = std::env::var("LYRAFLOW_WHISPER_BIN")
        && !configured.trim().is_empty()
    {
        let p = PathBuf::from(configured.trim());
        if p.is_file() {
            return Some(p);
        }
    }
    let root = whisper_root();
    if !root.exists() {
        return None;
    }
    let target = if cfg!(target_os = "windows") {
        "whisper-cli.exe"
    } else {
        "whisper-cli"
    };
    find_file_recursive(&root, target)
}

fn find_file_recursive(dir: &Path, target: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.file_name().and_then(|n| n.to_str()) == Some(target) {
            return Some(path);
        }
        if path.is_dir()
            && let Some(found) = find_file_recursive(&path, target)
        {
            return Some(found);
        }
    }
    None
}

pub fn current_whisper_state(preferred: Option<WhisperModel>) -> WhisperSetupState {
    let active_model = preferred
        .filter(|m| whisper_model_path(*m).is_file())
        .or_else(|| {
            WhisperModel::ALL
                .iter()
                .copied()
                .find(|m| whisper_model_path(*m).is_file())
        });
    if whisper_executable().is_some()
        && let Some(model) = active_model
    {
        WhisperSetupState {
            detail: format!("Whisper {} listo", model.label()),
            available: true,
            downloading: false,
            progress: None,
            model: Some(model),
        }
    } else {
        WhisperSetupState {
            detail: "Clic para instalar Whisper local".into(),
            available: false,
            downloading: false,
            progress: None,
            model: active_model,
        }
    }
}

pub fn transcribe_whisper(
    audio: &[u8],
    model: Option<WhisperModel>,
    language: WhisperLanguage,
    llm_refinement: bool,
    gemini_key: &str,
    gemini_model: &str,
    system_prompt: &str,
) -> Result<TranscriptionResult, ProviderError> {
    let model = model.ok_or_else(|| {
        ProviderError::Other("No hay un modelo de Whisper seleccionado o instalado.".into())
    })?;
    let model_path = whisper_model_path(model);
    if !model_path.is_file() {
        return Err(ProviderError::Other(format!(
            "El archivo del modelo de Whisper no existe: {}",
            model_path.display()
        )));
    }
    let binary = whisper_executable()
        .ok_or_else(|| ProviderError::Other("No se encontró whisper-cli.".into()))?;

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let temp_dir = std::env::temp_dir();
    let wav_path = temp_dir.join(format!(
        "lyraflow-whisper-in-{}-{ts}.wav",
        std::process::id()
    ));
    let out_prefix = temp_dir.join(format!("lyraflow-whisper-out-{}-{ts}", std::process::id()));
    let txt_path = PathBuf::from(format!("{}.txt", out_prefix.display()));

    fs::write(&wav_path, audio)
        .map_err(|e| ProviderError::Other(format!("No se pudo escribir WAV temporal: {e}")))?;

    let target_lang = if language == WhisperLanguage::Auto {
        "es"
    } else {
        language.code()
    };

    let threads = std::thread::available_parallelism()
        .map(|n| n.get().clamp(2, 8))
        .unwrap_or(4)
        .to_string();

    let started = Instant::now();
    let output = background_command(&binary)
        .arg("-m")
        .arg(&model_path)
        .arg("-f")
        .arg(&wav_path)
        .arg("-l")
        .arg(target_lang)
        .arg("-nt")
        .arg("-np")
        .arg("-t")
        .arg(&threads)
        .arg("-otxt")
        .arg("-of")
        .arg(&out_prefix)
        .output();

    let _ = fs::remove_file(&wav_path);

    let output =
        output.map_err(|e| ProviderError::Other(format!("Error al ejecutar whisper-cli: {e}")))?;
    if !output.status.success() {
        let _ = fs::remove_file(&txt_path);
        let log = String::from_utf8_lossy(&output.stdout);
        let err = String::from_utf8_lossy(&output.stderr);
        let combined = format!("{log}{err}");
        let tail: String = combined
            .chars()
            .rev()
            .take(500)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        return Err(ProviderError::Other(format!("whisper-cli falló: {tail}")));
    }

    let raw_text = fs::read_to_string(&txt_path)
        .unwrap_or_default()
        .trim()
        .to_string();
    let _ = fs::remove_file(&txt_path);

    let mut provider_label = WHISPER_LOCAL_PROVIDER.to_string();
    let mut final_text = raw_text.clone();
    if llm_refinement
        && !raw_text.is_empty()
        && !gemini_key.trim().is_empty()
        && !gemini_model.trim().is_empty()
    {
        let prompt = format!(
            "{}\n\nTexto transcrito a refinar:\n\"{raw_text}\"",
            system_prompt.trim()
        );
        if let Ok(refined) = refine_text_with_gemini(
            &prompt,
            None,
            gemini_key.trim(),
            gemini_model.trim(),
        ) {
            final_text = refined;
            provider_label = "Whisper local + LLM Refiner (Exp)".into();
        }
    }

    Ok(TranscriptionResult {
        raw_text: final_text,
        provider: provider_label,
        model: model.label().to_string(),
        elapsed_millis: started.elapsed().as_millis() as u64,
    })
}

pub(super) fn refine_text_with_gemini(
    text: &str,
    system_prompt: Option<&str>,
    key: &str,
    model_name: &str,
) -> Result<String, ProviderError> {
    let client = http_client(45)?;
    let body = GeminiRequest::text_refinement(system_prompt, text);
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{model_name}:generateContent"
    );
    let response = client
        .post(&url)
        .header("x-goog-api-key", key)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .map_err(|e| ProviderError::Other(format!("Error de red con Gemini: {e}")))?;
    let parsed: GeminiResponse = refinement_response(response, "Gemini")?
        .json()
        .map_err(|e| ProviderError::Other(format!("Respuesta inválida de Gemini: {e}")))?;
    nonempty_refinement(parsed.into_text(), "Gemini")
}

pub fn install_whisper_blocking(model: WhisperModel, shared_state: Arc<Mutex<WhisperSetupState>>) {
    let set_state = |state: WhisperSetupState| {
        if let Ok(mut guard) = shared_state.lock() {
            *guard = state;
        }
    };

    set_state(WhisperSetupState {
        detail: "Preparando Whisper".into(),
        available: false,
        downloading: true,
        progress: Some(0.0),
        model: Some(model),
    });

    if let Err(err) = install_whisper_files(model, &shared_state) {
        set_state(WhisperSetupState {
            detail: format!("Error: {err}"),
            available: false,
            downloading: false,
            progress: None,
            model: Some(model),
        });
        return;
    }

    set_state(current_whisper_state(Some(model)));
}

fn install_whisper_files(
    model: WhisperModel,
    shared_state: &Arc<Mutex<WhisperSetupState>>,
) -> Result<(), String> {
    let root = whisper_root();
    fs::create_dir_all(&root).map_err(|e| format!("No se pudo crear carpeta Whisper: {e}"))?;

    let client = zed_reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(1800))
        .build()
        .map_err(|e| format!("Error al crear cliente HTTP: {e}"))?;

    let has_exec = whisper_executable().is_some();
    if !has_exec {
        let pkg_url = resolve_windows_whisper_package(&client)?;
        let archive = root.join("whisper-bin-x64.zip.part");
        download_with_progress(
            &client,
            &pkg_url,
            &archive,
            0.0,
            0.35,
            "Descargando Whisper",
            shared_state,
        )?;
        let runtime_dir = root.join("runtime");
        fs::create_dir_all(&runtime_dir)
            .map_err(|e| format!("No se pudo crear carpeta runtime: {e}"))?;
        let status = background_command("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!(
                    "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                    archive.display(),
                    runtime_dir.display()
                ),
            ])
            .status()
            .map_err(|e| format!("No se pudo descomprimir Whisper: {e}"))?;
        let _ = fs::remove_file(&archive);
        if !status.success() {
            return Err("Falló la extracción del paquete de Whisper.".into());
        }
    }

    let model_dest = whisper_model_path(model);
    if !model_dest.is_file() {
        let start = if has_exec { 0.0 } else { 0.35 };
        let url = format!(
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}",
            model.file_name()
        );
        download_with_progress(
            &client,
            &url,
            &model_dest,
            start,
            1.0,
            &format!("Descargando modelo {}", model.label()),
            shared_state,
        )?;
    }

    if whisper_executable().is_none() {
        return Err("El paquete no incluyó whisper-cli.exe".into());
    }
    Ok(())
}

fn resolve_windows_whisper_package(
    client: &zed_reqwest::blocking::Client,
) -> Result<String, String> {
    if let Ok(resp) = client
        .get("https://api.github.com/repos/ggml-org/whisper.cpp/releases?per_page=30")
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "LyraFlow")
        .send()
        && resp.status().is_success()
        && let Ok(releases) = resp.json::<Vec<Value>>()
    {
        for release in releases {
            if let Some(assets) = release.get("assets").and_then(|a| a.as_array()) {
                for asset in assets {
                    if asset.get("name").and_then(|n| n.as_str()) == Some("whisper-bin-x64.zip")
                        && let Some(url) =
                            asset.get("browser_download_url").and_then(|u| u.as_str())
                        && !url.is_empty()
                    {
                        return Ok(url.to_string());
                    }
                }
            }
        }
    }

    for fallback in [
        "https://github.com/ggml-org/whisper.cpp/releases/download/b5454/whisper-bin-x64.zip",
        "https://github.com/ggml-org/whisper.cpp/releases/download/v1.9.0/whisper-bin-x64.zip",
    ] {
        if let Ok(resp) = client
            .head(fallback)
            .header("User-Agent", "LyraFlow")
            .send()
            && resp.status().as_u16() < 400
        {
            return Ok(fallback.to_string());
        }
    }

    Err("No se encontró el paquete de Whisper para Windows.".into())
}

fn download_with_progress(
    client: &zed_reqwest::blocking::Client,
    url: &str,
    dest: &Path,
    start: f32,
    end: f32,
    label: &str,
    shared_state: &Arc<Mutex<WhisperSetupState>>,
) -> Result<(), String> {
    use std::io::{Read, Write};
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("No se pudo crear carpeta destino: {e}"))?;
    }
    let mut resp = client
        .get(url)
        .header("User-Agent", "LyraFlow")
        .send()
        .map_err(|e| format!("Error al descargar {label}: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "Descarga respondió HTTP {}",
            resp.status().as_u16()
        ));
    }
    let total = resp.content_length().unwrap_or(0);
    let tmp = dest.with_extension("part");
    let mut file =
        fs::File::create(&tmp).map_err(|e| format!("No se pudo crear archivo temporal: {e}"))?;
    let mut buf = [0u8; 64 * 1024];
    let mut received = 0u64;
    loop {
        let n = resp
            .read(&mut buf)
            .map_err(|e| format!("Error leyendo descarga: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Error escribiendo descarga: {e}"))?;
        received += n as u64;
        let fraction = if total > 0 {
            received as f32 / total as f32
        } else {
            0.0
        };
        if let Ok(mut guard) = shared_state.lock() {
            guard.detail = label.to_string();
            guard.downloading = true;
            guard.progress = Some(start + (end - start) * fraction);
        }
    }
    drop(file);
    if total > 0 && received != total {
        let _ = fs::remove_file(&tmp);
        return Err("La descarga quedó incompleta. Inténtalo de nuevo.".into());
    }
    fs::rename(&tmp, dest).map_err(|e| format!("No se pudo mover archivo descargado: {e}"))
}
