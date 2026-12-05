//! Minimal CDP HTTP client: list tabs and open a tab.
//! No JavaScript evaluation; this is a safe, deterministic browser surface.

use base64::Engine;
use serde_json::{json, Value};
use std::time::Duration;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{connect, Message};

#[derive(Debug, Clone)]
pub struct Tab {
    pub id: String,
    pub title: String,
    pub url: String,
    pub ws: String,
}

pub fn tabs(port: u16) -> Result<Vec<Tab>, String> {
    let url = format!("http://127.0.0.1:{port}/json/list");
    let body = ureq::get(&url)
        .timeout(std::time::Duration::from_secs(10))
        .call()
        .map_err(|e| format!("CDP list failed: {e}"))?
        .into_string()
        .map_err(|e| format!("CDP read failed: {e}"))?;
    parse_tabs(&body)
}

pub fn open(port: u16, target_url: &str) -> Result<Tab, String> {
    let url = format!(
        "http://127.0.0.1:{port}/json/new?{}",
        encode_component(target_url)
    );
    let body = ureq::put(&url)
        .timeout(std::time::Duration::from_secs(15))
        .call()
        .map_err(|e| format!("CDP new tab failed: {e}"))?
        .into_string()
        .map_err(|e| format!("CDP read failed: {e}"))?;
    let value: Value = serde_json::from_str(&body).map_err(|e| format!("CDP json: {e}"))?;
    parse_tab(&value).ok_or_else(|| format!("CDP new tab returned no target: {body}"))
}

fn parse_tabs(body: &str) -> Result<Vec<Tab>, String> {
    let value: Value = serde_json::from_str(body).map_err(|e| format!("CDP json: {e}"))?;
    let array = value
        .as_array()
        .ok_or_else(|| "CDP list did not return an array".to_string())?;
    Ok(array.iter().filter_map(parse_tab).collect())
}

pub fn tab_by_id(port: u16, tab_id: &str) -> Result<Tab, String> {
    tabs(port)?
        .into_iter()
        .find(|t| t.id == tab_id)
        .ok_or_else(|| format!("tab not found: {tab_id}"))
}

fn cdp_call(ws_url: &str, method: &str, params: Value) -> Result<Value, String> {
    let (mut socket, _) = connect(ws_url).map_err(|e| format!("CDP connect: {e}"))?;
    if let MaybeTlsStream::Plain(stream) = socket.get_mut() {
        stream
            .set_read_timeout(Some(Duration::from_secs(15)))
            .map_err(|e| format!("CDP set timeout: {e}"))?;
        stream
            .set_write_timeout(Some(Duration::from_secs(15)))
            .map_err(|e| format!("CDP set timeout: {e}"))?;
    }
    let id = 1u64;
    let request = json!({"id": id, "method": method, "params": params});
    socket
        .send(Message::Text(request.to_string().into()))
        .map_err(|e| format!("CDP send: {e}"))?;
    loop {
        let msg = socket
            .read()
            .map_err(|e| format!("CDP read: {e}"))?;
        let text = match msg {
            Message::Text(t) => t.to_string(),
            Message::Binary(b) => String::from_utf8_lossy(&b).to_string(),
            Message::Close(_) => return Err("CDP socket closed".into()),
            _ => continue,
        };
        let value: Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if value.get("id").and_then(Value::as_u64) != Some(id) {
            continue;
        }
        if let Some(error) = value.get("error") {
            return Err(format!("CDP error: {error}"));
        }
        return Ok(value.get("result").cloned().unwrap_or(Value::Null));
    }
}

pub fn navigate(port: u16, tab_id: &str, url: &str) -> Result<String, String> {
    let tab = tab_by_id(port, tab_id)?;
    let result = cdp_call(&tab.ws, "Page.navigate", json!({"url": url}))?;
    Ok(result
        .get("frameId")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string())
}

pub fn screenshot(port: u16, tab_id: &str, out: &std::path::Path) -> Result<u64, String> {
    let tab = tab_by_id(port, tab_id)?;
    let result = cdp_call(&tab.ws, "Page.captureScreenshot", json!({"format": "png"}))?;
    let data = result
        .get("data")
        .and_then(Value::as_str)
        .ok_or_else(|| "CDP screenshot missing data".to_string())?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .map_err(|e| format!("screenshot decode: {e}"))?;
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create dir: {e}"))?;
        }
    }
    std::fs::write(out, &bytes).map_err(|e| format!("write screenshot: {e}"))?;
    Ok(bytes.len() as u64)
}

pub fn click(port: u16, tab_id: &str, x: f64, y: f64, execute: bool) -> Result<(), String> {
    let tab = tab_by_id(port, tab_id)?;
    if !execute {
        return Ok(());
    }
    cdp_call(
        &tab.ws,
        "Input.dispatchMouseEvent",
        json!({"type": "mousePressed", "x": x, "y": y, "button": "left", "clickCount": 1}),
    )?;
    cdp_call(
        &tab.ws,
        "Input.dispatchMouseEvent",
        json!({"type": "mouseReleased", "x": x, "y": y, "button": "left", "clickCount": 1}),
    )?;
    Ok(())
}

fn parse_tab(value: &Value) -> Option<Tab> {
    let id = value.get("id")?.as_str()?.to_string();
    let title = value
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let url = value
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let ws = value
        .get("webSocketDebuggerUrl")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    Some(Tab { id, title, url, ws })
}

fn encode_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_list() {
        let json = r#"[{"id":"a","title":"A","url":"https://a/","webSocketDebuggerUrl":"ws://x"}]"#;
        let tabs = parse_tabs(json).unwrap();
        assert_eq!(tabs.len(), 1);
        assert_eq!(tabs[0].title, "A");
    }

    #[test]
    fn encodes_url() {
        assert_eq!(
            encode_component("https://a/?q=你好"),
            "https%3A%2F%2Fa%2F%3Fq%3D%E4%BD%A0%E5%A5%BD"
        );
    }
}
