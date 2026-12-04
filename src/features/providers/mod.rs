//! Proveedores de transcripción en la nube (Gemini, OpenAI-compatible, MiniMax)
//! y motor local Whisper por sidecar.

use crate::platform::preferences::{AiProvider, WhisperLanguage};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const FALLBACK_TRANSCRIPTION_PROMPT: &str =
    include_str!("../../../assets/prompts/fallback.md").trim_ascii_end();

#[derive(Clone, Debug)]
pub struct TranscriptionRequest {
    pub audio: Vec<u8>,
    pub mime_type: String,
    pub model: String,
    pub system_prompt: String,
    pub provider: AiProvider,
}

#[derive(Clone, Debug)]
pub struct TranscriptionResult {
    pub raw_text: String,
    pub provider: String,
    #[allow(dead_code)]
    pub model: String,
    pub elapsed_millis: u64,
}

#[derive(Clone, Debug)]
pub enum ProviderError {
    QuotaExhausted(String),
    Other(String),
}

impl ProviderError {
    pub fn message(&self) -> &str {
        match self {
            ProviderError::QuotaExhausted(msg) | ProviderError::Other(msg) => msg,
        }
    }
}

pub(super) fn http_client(timeout_secs: u64) -> Result<zed_reqwest::blocking::Client, ProviderError> {
    zed_reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| ProviderError::Other(format!("No se pudo crear el cliente HTTP: {e}")))
}

// ============================================================================
// Gemini
// ============================================================================

#[derive(Serialize)]
pub(super) struct GeminiRequest<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    system_instruction: Option<GeminiContent<'a>>,
    contents: Vec<GeminiContent<'a>>,
}

impl<'a> GeminiRequest<'a> {
    fn text_refinement(prompt: Option<&'a str>, text: &'a str) -> Self {
        let text_content = |value| GeminiContent {
            parts: vec![GeminiPart {
                text: Some(value),
                inline_data: None,
            }],
        };
        Self {
            system_instruction: prompt.map(text_content),
            contents: vec![text_content(text)],
        }
    }
}

#[derive(Serialize)]
pub(super) struct GeminiContent<'a> {
    parts: Vec<GeminiPart<'a>>,
}

#[derive(Serialize)]
pub(super) struct GeminiPart<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inline_data: Option<GeminiInlineData<'a>>,
}

#[derive(Serialize)]
pub(super) struct GeminiInlineData<'a> {
    mime_type: &'a str,
    data: &'a str,
}

#[derive(Deserialize)]
pub(super) struct GeminiResponse {
    #[serde(default)]
    candidates: Vec<GeminiCandidate>,
}

impl GeminiResponse {
    fn into_text(self) -> String {
        self.candidates
            .into_iter()
            .next()
            .and_then(|candidate| candidate.content)
            .map(|content| {
                content
                    .parts
                    .into_iter()
                    .filter_map(|part| part.text)
                    .collect::<String>()
            })
            .unwrap_or_default()
            .trim()
            .to_string()
    }
}

#[derive(Deserialize)]
pub(super) struct GeminiCandidate {
    #[serde(default)]
    content: Option<GeminiResponseContent>,
}

#[derive(Deserialize)]
pub(super) struct GeminiResponseContent {
    #[serde(default)]
    parts: Vec<GeminiResponsePart>,
}

#[derive(Deserialize)]
pub(super) struct GeminiResponsePart {
    #[serde(default)]
    text: Option<String>,
}

pub fn transcribe_gemini(
    api_key: &str,
    request: &TranscriptionRequest,
) -> Result<TranscriptionResult, ProviderError> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err(ProviderError::Other(
            "Configura GEMINI_API_KEY para transcribir.".into(),
        ));
    }
    let model = request.model.trim();
    if model.is_empty() {
        return Err(ProviderError::Other(
            "Escanea o configura un modelo de Gemini para transcribir.".into(),
        ));
    }

    let prompt = if request.system_prompt.trim().is_empty() {
        FALLBACK_TRANSCRIPTION_PROMPT
    } else {
        request.system_prompt.trim()
    };

    let encoded_audio = BASE64.encode(&request.audio);
    let body = GeminiRequest {
        system_instruction: None,
        contents: vec![GeminiContent {
            parts: vec![
                GeminiPart {
                    text: None,
                    inline_data: Some(GeminiInlineData {
                        mime_type: &request.mime_type,
                        data: &encoded_audio,
                    }),
                },
                GeminiPart {
                    text: Some(prompt),
                    inline_data: None,
                },
            ],
        }],
    };

    let started = Instant::now();
    let url =
        format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");
    let client = http_client(90)?;
    let response = client
        .post(&url)
        .header("x-goog-api-key", key)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .map_err(|e| ProviderError::Other(format!("Error de red con Gemini: {e}")))?;

    let status = response.status();
    if status.as_u16() == 429 {
        return Err(ProviderError::QuotaExhausted(
            "⚠️ Has alcanzado el límite de uso o cuota de la API de Gemini. Espera un momento o cambia la API Key / modelo."
                .into(),
        ));
    }
    if !status.is_success() {
        let detail = response.text().unwrap_or_default();
        let snippet: String = detail.trim().chars().take(240).collect();
        return Err(ProviderError::Other(if snippet.is_empty() {
            format!("Gemini respondió HTTP {}.", status.as_u16())
        } else {
            format!("Gemini respondió HTTP {}: {snippet}", status.as_u16())
        }));
    }

    let parsed: GeminiResponse = response
        .json()
        .map_err(|e| ProviderError::Other(format!("Respuesta inválida de Gemini: {e}")))?;
    Ok(TranscriptionResult {
        raw_text: parsed.into_text(),
        provider: "Gemini".into(),
        model: model.to_string(),
        elapsed_millis: started.elapsed().as_millis() as u64,
    })
}

// ============================================================================
// OpenAI / compatible
// ============================================================================

#[derive(Serialize)]
pub(super) struct OpenAiChatRequest<'a> {
    model: &'a str,
    messages: Vec<OpenAiMessage<'a>>,
}

#[derive(Serialize)]
pub(super) struct OpenAiMessage<'a> {
    role: &'a str,
    content: Vec<OpenAiContentPart<'a>>,
}

#[derive(Serialize)]
pub(super) struct OpenAiContentPart<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    input_audio: Option<OpenAiInputAudio<'a>>,
}

#[derive(Serialize)]
pub(super) struct OpenAiInputAudio<'a> {
    data: &'a str,
    format: &'a str,
}

#[derive(Deserialize)]
pub(super) struct OpenAiChatResponse {
    #[serde(default)]
    choices: Vec<OpenAiChoice>,
}

#[derive(Deserialize)]
pub(super) struct OpenAiChoice {
    #[serde(default)]
    message: Option<OpenAiResponseMessage>,
}

#[derive(Deserialize)]
pub(super) struct OpenAiResponseMessage {
    #[serde(default)]
    content: Option<Value>,
}

pub(super) fn json_value_as_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| json_value_as_text(Some(item)))
            .collect::<String>(),
        Some(Value::Object(map)) => map
            .get("text")
            .or_else(|| map.get("content"))
            .or_else(|| map.get("output_text"))
            .map(|v| json_value_as_text(Some(v)))
            .unwrap_or_default(),
        _ => String::new(),
    }
}

pub fn transcribe_openai_compatible(
    api_key: &str,
    endpoint: &str,
    request: &TranscriptionRequest,
) -> Result<TranscriptionResult, ProviderError> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err(ProviderError::Other(
            "Configura una clave de API para transcribir.".into(),
        ));
    }
    let model = request.model.trim();
    if model.is_empty() {
        return Err(ProviderError::Other(
            "Escanea o configura un modelo de OpenAI para transcribir.".into(),
        ));
    }
    let url = endpoint.trim();
    if url.is_empty() {
        return Err(ProviderError::Other(
            "Configura el endpoint de OpenAI.".into(),
        ));
    }

    let mime_lower = request.mime_type.to_lowercase();
    let format = if mime_lower.contains("wav") {
        "wav"
    } else if mime_lower.contains("mp3") || mime_lower.contains("mpeg") {
        "mp3"
    } else {
        return Err(ProviderError::Other(
            "El protocolo OpenAI solo acepta audio WAV o MP3 en esta versión.".into(),
        ));
    };

    let prompt = if request.system_prompt.trim().is_empty() {
        FALLBACK_TRANSCRIPTION_PROMPT
    } else {
        request.system_prompt.trim()
    };

    let encoded_audio = BASE64.encode(&request.audio);
    let body = OpenAiChatRequest {
        model,
        messages: vec![OpenAiMessage {
            role: "user",
            content: vec![
                OpenAiContentPart {
                    kind: "text",
                    text: Some(prompt),
                    input_audio: None,
                },
                OpenAiContentPart {
                    kind: "input_audio",
                    text: None,
                    input_audio: Some(OpenAiInputAudio {
                        data: &encoded_audio,
                        format,
                    }),
                },
            ],
        }],
    };

    let started = Instant::now();
    let client = http_client(90)?;
    let response = client
        .post(url)
        .header("Authorization", format!("Bearer {key}"))
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .map_err(|e| ProviderError::Other(format!("Error de red en OpenAI: {e}")))?;

    let status = response.status();
    if status.as_u16() == 429 {
        return Err(ProviderError::QuotaExhausted(
            "Has alcanzado el límite de uso o cuota del servicio OpenAI. Revisa tu saldo o intenta más tarde."
                .into(),
        ));
    }
    if !status.is_success() {
        let detail = response.text().unwrap_or_default();
        let snippet: String = detail.trim().chars().take(240).collect();
        return Err(ProviderError::Other(if snippet.is_empty() {
            format!("El endpoint de OpenAI respondió HTTP {}.", status.as_u16())
        } else {
            format!(
                "El endpoint de OpenAI respondió HTTP {}. Detalle: {snippet}",
                status.as_u16()
            )
        }));
    }

    let parsed: OpenAiChatResponse = response
        .json()
        .map_err(|e| ProviderError::Other(format!("Respuesta inválida de OpenAI: {e}")))?;
    let text = parsed
        .choices
        .into_iter()
        .next()
        .and_then(|c| c.message)
        .map(|m| json_value_as_text(m.content.as_ref()))
        .unwrap_or_default()
        .trim()
        .to_string();

    if text.is_empty() {
        return Err(ProviderError::Other(
            "El endpoint no devolvió texto transcrito.".into(),
        ));
    }

    Ok(TranscriptionResult {
        raw_text: text,
        provider: "OpenAI".into(),
        model: model.to_string(),
        elapsed_millis: started.elapsed().as_millis() as u64,
    })
}

// ============================================================================
// MiniMax (speech_to_text + refinamiento posterior)
// ============================================================================

const MINIMAX_DEFAULT_ASR_MODEL: &str = "asr-1.0";
const MINIMAX_REFINEMENT_MODEL: &str = "MiniMax-M3.1-Flash";

#[derive(Deserialize)]
pub(super) struct MiniMaxSpeechToTextResponse {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    base_resp: Option<MiniMaxBaseResp>,
}

#[derive(Deserialize)]
pub(super) struct MiniMaxBaseResp {
    #[serde(default)]
    status_code: Option<i64>,
    #[serde(default)]
    status_msg: Option<String>,
}

#[derive(Serialize)]
struct TextChatRequest<'a> {
    model: &'a str,
    messages: Vec<TextChatMessage<'a>>,
}

#[derive(Serialize)]
struct TextChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

pub(super) fn normalize_minimax_base_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return String::new();
    }
    trimmed
        .strip_suffix("/speech_to_text")
        .or_else(|| trimmed.strip_suffix("/chat/completions"))
        .unwrap_or(trimmed)
        .to_string()
}

pub fn transcribe_minimax(
    api_key: &str,
    endpoint: &str,
    request: &TranscriptionRequest,
) -> Result<TranscriptionResult, ProviderError> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err(ProviderError::Other(
            "Configura MINIMAX_API_KEY para transcribir.".into(),
        ));
    }
    let model = if request.model.trim().is_empty() {
        MINIMAX_DEFAULT_ASR_MODEL
    } else {
        request.model.trim()
    };
    let base = normalize_minimax_base_url(endpoint);
    if base.is_empty() {
        return Err(ProviderError::Other(
            "Configura el endpoint de MiniMax.".into(),
        ));
    }

    let started = Instant::now();
    let client = http_client(120)?;

    let file_part = zed_reqwest::blocking::multipart::Part::bytes(request.audio.clone())
        .file_name("lyraflow-dictado.wav")
        .mime_str(&request.mime_type)
        .map_err(|e| ProviderError::Other(format!("MIME inválido para MiniMax: {e}")))?;

    let form = zed_reqwest::blocking::multipart::Form::new()
        .text("model", model.to_string())
        .text("response_format", "json")
        .part("file", file_part);

    let response = client
        .post(format!("{base}/speech_to_text"))
        .header("Authorization", format!("Bearer {key}"))
        .header("Accept", "application/json")
        .multipart(form)
        .send()
        .map_err(|e| ProviderError::Other(format!("Error de red con MiniMax: {e}")))?;

    let status = response.status();
    if status.as_u16() == 429 {
        return Err(ProviderError::QuotaExhausted(
            "Has alcanzado el límite de uso o saldo de MiniMax. Revisa tu cuenta en MiniMax o espera un momento."
                .into(),
        ));
    }
    if !status.is_success() {
        let code = status.as_u16();
        let detail = response.text().unwrap_or_default();
        let snippet: String = detail.trim().chars().take(240).collect();
        let hint = match code {
            400 => {
                " Revisa el formato del audio: MiniMax acepta WAV, MP3, FLAC, M4A, AAC, OGG y Opus. Los audios de más de 500 segundos también se rechazan con HTTP 400."
            }
            413 => " El audio supera el máximo de 50 MB por solicitud de MiniMax.",
            _ => "",
        };
        let detail_part = if snippet.is_empty() {
            String::new()
        } else {
            format!(" Detalle: {snippet}")
        };
        return Err(ProviderError::Other(format!(
            "MiniMax respondió HTTP {code} al transcribir.{detail_part}{hint}"
        )));
    }

    let parsed: MiniMaxSpeechToTextResponse = response
        .json()
        .map_err(|e| ProviderError::Other(format!("Respuesta inválida de MiniMax: {e}")))?;
    if let Some(base_resp) = parsed.base_resp
        && base_resp.status_code.unwrap_or(0) != 0
    {
        let reason = base_resp
            .status_msg
            .unwrap_or_else(|| format!("código {}", base_resp.status_code.unwrap_or(0)));
        return Err(ProviderError::Other(format!(
            "MiniMax rechazó la transcripción: {reason}"
        )));
    }

    let raw_text = parsed.text.unwrap_or_default().trim().to_string();
    let prompt = request.system_prompt.trim();
    let refined = if raw_text.is_empty() || prompt.is_empty() {
        None
    } else {
        refine_chat(
            &client,
            &format!("{base}/chat/completions"),
            key,
            MINIMAX_REFINEMENT_MODEL,
            &raw_text,
            prompt,
            AiProvider::MiniMax.label(),
        )
        .ok()
    };

    let (final_text, provider_label) = match refined {
        Some(text) if !text.is_empty() => {
            (text, format!("MiniMax ASR + {MINIMAX_REFINEMENT_MODEL}"))
        }
        _ => (raw_text, "MiniMax ASR".to_string()),
    };

    Ok(TranscriptionResult {
        raw_text: final_text,
        provider: provider_label,
        model: model.to_string(),
        elapsed_millis: started.elapsed().as_millis() as u64,
    })
}

fn refine_chat(
    client: &zed_reqwest::blocking::Client,
    endpoint: &str,
    key: &str,
    model: &str,
    text: &str,
    prompt: &str,
    provider: &str,
) -> Result<String, ProviderError> {
    let body = TextChatRequest {
        model,
        messages: vec![
            TextChatMessage {
                role: "system",
                content: prompt,
            },
            TextChatMessage {
                role: "user",
                content: text,
            },
        ],
    };
    let response = client
        .post(endpoint)
        .header("Authorization", format!("Bearer {key}"))
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .map_err(|e| ProviderError::Other(format!("Error de red con {provider}: {e}")))?;
    let parsed: OpenAiChatResponse = refinement_response(response, provider)?
        .json()
        .map_err(|e| ProviderError::Other(format!("Respuesta inválida de {provider}: {e}")))?;
    let refined = parsed
        .choices
        .into_iter()
        .next()
        .and_then(|c| c.message)
        .map(|m| json_value_as_text(m.content.as_ref()))
        .unwrap_or_default()
        .trim()
        .to_string();
    nonempty_refinement(refined, provider)
}

fn refinement_response(
    response: zed_reqwest::blocking::Response,
    provider: &str,
) -> Result<zed_reqwest::blocking::Response, ProviderError> {
    match response.status().as_u16() {
        200..=299 => Ok(response),
        429 => Err(ProviderError::QuotaExhausted(format!(
            "{provider} alcanzó un límite de uso (HTTP 429)."
        ))),
        503 => Err(ProviderError::Other(format!(
            "{provider} no está disponible temporalmente (HTTP 503)."
        ))),
        code => Err(ProviderError::Other(format!("{provider} respondió HTTP {code}."))),
    }
}

fn nonempty_refinement(refined: String, provider: &str) -> Result<String, ProviderError> {
    if refined.is_empty() {
        return Err(ProviderError::Other(format!("{provider} devolvió un resultado vacío.")));
    }
    Ok(refined)
}

pub fn refine_cloud(
    provider: AiProvider,
    api_key: &str,
    endpoint: &str,
    model: &str,
    system_prompt: &str,
    text: &str,
) -> Result<String, ProviderError> {
    let key = api_key.trim();
    let model = model.trim();
    if key.is_empty() {
        return Err(ProviderError::Other(format!(
            "Configura la clave de {} en Ajustes para refinar.",
            provider.label()
        )));
    }
    if model.is_empty() && provider != AiProvider::MiniMax {
        return Err(ProviderError::Other(format!(
            "Selecciona un modelo de {} en Ajustes para refinar.",
            provider.label()
        )));
    }

    let prompt = format!(
        "Edita la transcripción de texto que recibes según estas instrucciones.\n\n{system_prompt}"
    );
    let endpoint = endpoint.trim();
    match provider {
        AiProvider::Gemini => refine_text_with_gemini(text, Some(&prompt), key, model),
        _ if endpoint.is_empty() => Err(ProviderError::Other(format!(
            "Configura el endpoint de {} en Ajustes para refinar.",
            provider.label()
        ))),
        AiProvider::OpenAiCompatible => {
            refine_chat(&http_client(45)?, endpoint, key, model, text, &prompt, provider.label())
        }
        AiProvider::MiniMax => refine_chat(
            &http_client(45)?,
            &format!("{}/chat/completions", normalize_minimax_base_url(endpoint)),
            key,
            MINIMAX_REFINEMENT_MODEL,
            text,
            &prompt,
            provider.label(),
        ),
    }
}

pub fn transcribe_cloud(
    api_key: &str,
    endpoint: &str,
    request: &TranscriptionRequest,
) -> Result<TranscriptionResult, ProviderError> {
    match request.provider {
        AiProvider::Gemini => transcribe_gemini(api_key, request),
        AiProvider::OpenAiCompatible => transcribe_openai_compatible(api_key, endpoint, request),
        AiProvider::MiniMax => transcribe_minimax(api_key, endpoint, request),
    }
}


mod whisper;
pub use whisper::*;

#[cfg(test)]
mod refinement_tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
    };

    #[test]
    fn gemini_refinement_payload_contains_only_text() {
        let body = serde_json::to_value(GeminiRequest::text_refinement(Some("Edita"), "Texto local"))
            .unwrap();
        assert_eq!(
            body,
            serde_json::json!({
                "system_instruction": {"parts": [{"text": "Edita"}]},
                "contents": [{"parts": [{"text": "Texto local"}]}]
            })
        );
    }

    #[test]
    fn text_refinement_can_be_retried_after_service_errors() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let endpoint = format!("http://{}/chat/completions", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            for (status, response) in [
                ("429 Too Many Requests", "{}"),
                ("503 Service Unavailable", "{}"),
                ("200 OK", r#"{"choices":[{"message":{"content":""}}]}"#),
                ("200 OK", r#"{"choices":[{"message":{"content":"Texto local."}}]}"#),
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                assert_eq!(line.trim(), "POST /chat/completions HTTP/1.1");
                let mut length = None;
                loop {
                    line.clear();
                    assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                    if line.trim().is_empty() {
                        break;
                    }
                    if let Some((name, value)) = line.split_once(':')
                        && name.eq_ignore_ascii_case("content-length")
                    {
                        length = Some(value.trim().parse().unwrap());
                    }
                }
                let mut body = vec![0; length.unwrap()];
                reader.read_exact(&mut body).unwrap();
                let body: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(body["model"], "modelo-de-prueba");
                assert_eq!(
                    body["messages"][1],
                    serde_json::json!({"role": "user", "content": "Texto local"})
                );
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",
                    response.len()
                )
                .unwrap();
            }
        });

        let refine = || {
            refine_cloud(
                AiProvider::OpenAiCompatible,
                "clave-de-prueba",
                &endpoint,
                "modelo-de-prueba",
                "Edita",
                "Texto local",
            )
        };
        assert!(matches!(refine(), Err(ProviderError::QuotaExhausted(_))));
        assert!(matches!(refine(), Err(ProviderError::Other(message)) if message.contains("503")));
        assert!(matches!(refine(), Err(ProviderError::Other(message)) if message.contains("vacío")));
        assert_eq!(refine().unwrap(), "Texto local.");
        server.join().unwrap();
    }
}
