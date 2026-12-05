#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::{json, Value};

/// In-memory console: read the live event ring from a running `ai-tool serve`.
/// No local history, no database, no shell execution from the UI.
#[tauri::command]
fn snapshot() -> Value {
    let response = ureq::get("http://127.0.0.1:8766/events")
        .timeout(std::time::Duration::from_millis(700))
        .call();
    match response {
        Ok(response) => response
            .into_string()
            .ok()
            .and_then(|body| serde_json::from_str::<Value>(&body).ok())
            .unwrap_or_else(|| json!({"ok": true, "events": []})),
        Err(_) => json!({"ok": false, "events": [], "error": "serve offline"}),
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![snapshot])
        .run(tauri::generate_context!())
        .expect("failed to run ai-tool console");
}
