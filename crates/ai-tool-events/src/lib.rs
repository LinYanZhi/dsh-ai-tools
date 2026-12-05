//! Append-only local call log shared by `ai-tool` and `ai-tool-gui`.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const ENV_EVENTS: &str = "AI_TOOL_EVENTS";
const MAX_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallEvent {
    pub ts: String,
    pub tool: String,
    #[serde(default)]
    pub args: String,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub code: i32,
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub error_class: String,
}

pub fn events_path() -> PathBuf {
    if let Ok(v) = std::env::var(ENV_EVENTS) {
        if !v.trim().is_empty() {
            return PathBuf::from(v);
        }
    }
    let base = std::env::var("LOCALAPPDATA")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var("USERPROFILE").ok().map(PathBuf::from))
        .unwrap_or_else(std::env::temp_dir);
    base.join("ai-tool").join("events.jsonl")
}

pub fn now() -> String {
    chrono::Local::now().to_rfc3339()
}

pub fn record(event: &CallEvent) -> std::io::Result<()> {
    let path = events_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::metadata(&path)
        .map(|m| m.len() > MAX_BYTES)
        .unwrap_or(false)
    {
        let _ = fs::rename(&path, path.with_extension("jsonl.1"));
    }
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    let line = serde_json::to_string(event).unwrap_or_else(|_| "{}".into());
    writeln!(file, "{line}")?;
    Ok(())
}

pub fn load_recent(limit: usize) -> Vec<CallEvent> {
    let path = events_path();
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let mut items: Vec<CallEvent> = text
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    if items.len() > limit {
        items.drain(..items.len() - limit);
    }
    items
}
