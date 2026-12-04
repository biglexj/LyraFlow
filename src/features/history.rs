//! Repositorio persistente de historial de transcripciones con retención configurable.

use crate::features::providers::WHISPER_LOCAL_PROVIDER;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptionHistoryEntry {
    pub id: String,
    pub timestamp_ms: u64,
    pub raw_transcript: String,
    pub refined_text: String,
    pub provider_name: String,
    pub audio_duration_ms: u64,
}

impl TranscriptionHistoryEntry {
    pub fn display_text(&self) -> &str {
        if self.refined_text.trim().is_empty() {
            &self.raw_transcript
        } else {
            &self.refined_text
        }
    }

    pub fn whisper_text(&self) -> Option<&str> {
        (self.provider_name == WHISPER_LOCAL_PROVIDER && !self.raw_transcript.trim().is_empty())
            .then_some(self.raw_transcript.as_str())
    }
}

pub fn refined_copy(
    entries: &[TranscriptionHistoryEntry],
    source_id: &str,
    provider: &str,
    refined_text: String,
    timestamp_ms: u64,
) -> Option<TranscriptionHistoryEntry> {
    let source = entries.iter().find(|entry| entry.id == source_id)?;
    let raw_transcript = source.whisper_text()?.to_owned();
    let mut id = format!("refined-{timestamp_ms}-{source_id}");
    while entries.iter().any(|entry| entry.id == id) {
        id.push('-');
    }
    Some(TranscriptionHistoryEntry {
        id,
        timestamp_ms,
        raw_transcript,
        refined_text,
        provider_name: format!("Refinado con {provider}"),
        audio_duration_ms: source.audio_duration_ms,
    })
}

fn history_path_for(win_name: &str, unix_name: &str) -> Option<PathBuf> {
    if let Ok(local) = std::env::var("LOCALAPPDATA")
        && !local.trim().is_empty()
    {
        return Some(PathBuf::from(local).join(win_name).join("history.json"));
    }
    if let Ok(home) = std::env::var("HOME") {
        return Some(
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join(unix_name)
                .join("history.json"),
        );
    }
    None
}

pub fn default_history_path() -> Option<PathBuf> {
    let (win_name, unix_name) = crate::platform::single_instance::data_dir_names();
    history_path_for(win_name, unix_name)
}

fn legacy_history_path() -> Option<PathBuf> {
    history_path_for("LyraFlow-gpui-demo", "lyraflow-gpui-demo")
}

pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn load_history(retention_hours: u64) -> Vec<TranscriptionHistoryEntry> {
    if let Some(path) = default_history_path()
        && path.is_file()
    {
        return load_history_from(&path, retention_hours, now_millis());
    }
    if !crate::platform::single_instance::is_dev_mode()
        && let Some(legacy_path) = legacy_history_path()
        && legacy_path.is_file()
    {
        return load_history_from(&legacy_path, retention_hours, now_millis());
    }
    Vec::new()
}

pub fn save_history(
    entries: &[TranscriptionHistoryEntry],
    retention_hours: u64,
) -> Result<Vec<TranscriptionHistoryEntry>, String> {
    let retained = retain_entries(entries.to_vec(), retention_hours, now_millis());
    let Some(path) = default_history_path() else {
        return Ok(retained);
    };
    persist_history_to(&path, &retained)?;
    Ok(retained)
}

pub fn retain_entries(
    entries: Vec<TranscriptionHistoryEntry>,
    retention_hours: u64,
    now_ms: u64,
) -> Vec<TranscriptionHistoryEntry> {
    if retention_hours == 0 {
        return Vec::new();
    }
    let cutoff = now_ms.saturating_sub(retention_hours * 3_600_000);
    let mut filtered: Vec<TranscriptionHistoryEntry> = entries
        .into_iter()
        .filter(|e| e.timestamp_ms >= cutoff)
        .collect();
    filtered.sort_by(|a, b| b.timestamp_ms.cmp(&a.timestamp_ms));
    let mut seen = std::collections::HashSet::new();
    filtered.retain(|e| seen.insert(e.id.clone()));
    filtered
}

pub fn load_history_from(
    path: &Path,
    retention_hours: u64,
    now_ms: u64,
) -> Vec<TranscriptionHistoryEntry> {
    if !path.is_file() {
        return Vec::new();
    }
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(entries) = serde_json::from_str::<Vec<TranscriptionHistoryEntry>>(&raw) else {
        return Vec::new();
    };
    let retained = retain_entries(entries, retention_hours, now_ms);
    let _ = persist_history_to(path, &retained);
    retained
}

pub fn persist_history_to(
    path: &Path,
    entries: &[TranscriptionHistoryEntry],
) -> Result<(), String> {
    if entries.is_empty() {
        if path.exists() {
            let _ = fs::remove_file(path);
        }
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear la carpeta del historial: {e}"))?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(entries)
        .map_err(|e| format!("No se pudo serializar el historial: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("No se pudo escribir el historial: {e}"))?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("No se pudo actualizar el historial: {e}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_history(label: &str) -> PathBuf {
        let ts = now_millis();
        std::env::temp_dir().join(format!("lyra-history-{label}-{ts}.json"))
    }

    #[test]
    fn saves_refinement_as_a_separate_entry_from_saved_whisper_text() {
        let path = temp_history("refinement");
        let now = 100 * 3_600_000;
        let original: TranscriptionHistoryEntry = serde_json::from_value(serde_json::json!({
            "id": "whisper-1",
            "timestampMs": now - 1000,
            "rawTranscript": "hola el jueves perdón el viernes",
            "refinedText": "Hola, el jueves, perdón, el viernes.",
            "providerName": "Whisper local",
            "audioDurationMs": 420
        }))
        .unwrap();
        let refined = refined_copy(
            std::slice::from_ref(&original),
            &original.id,
            "Gemini",
            "Hola, el viernes.".into(),
            now,
        )
        .unwrap();
        assert_ne!(refined.id, original.id);
        assert_eq!(refined.raw_transcript, original.raw_transcript);
        assert_eq!(refined.provider_name, "Refinado con Gemini");
        assert_eq!(refined.display_text(), "Hola, el viernes.");
        assert!(refined.whisper_text().is_none());

        persist_history_to(&path, &[original.clone(), refined.clone()]).unwrap();
        let loaded = load_history_from(&path, 24, now);
        assert_eq!(loaded, vec![refined, original]);
        assert!(refined_copy(&loaded[..1], "whisper-1", "Gemini", "Texto".into(), now).is_none());
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn retains_only_entries_within_window_and_persists_atomically() {
        let path = temp_history("retain");
        let now = 100 * 3_600_000;
        let fresh = TranscriptionHistoryEntry {
            id: "1".into(),
            timestamp_ms: now - 1_000,
            raw_transcript: "hola".into(),
            refined_text: "Hola.".into(),
            provider_name: "Gemini".into(),
            audio_duration_ms: 420,
        };
        let expired = TranscriptionHistoryEntry {
            id: "2".into(),
            timestamp_ms: now - 30 * 3_600_000,
            raw_transcript: "viejo".into(),
            refined_text: "Viejo.".into(),
            provider_name: "Gemini".into(),
            audio_duration_ms: 300,
        };
        persist_history_to(&path, &[fresh.clone(), expired]).unwrap();
        let loaded = load_history_from(&path, 24, now);
        assert_eq!(loaded, vec![fresh]);

        let cleared = retain_entries(loaded, 0, now);
        assert!(cleared.is_empty());
        persist_history_to(&path, &cleared).unwrap();
        assert!(!path.exists());
    }
}
