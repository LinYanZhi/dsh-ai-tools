//! Minimal CDP HTTP client: list tabs and open a tab.
//! No JavaScript evaluation; this is a safe, deterministic browser surface.

use serde_json::Value;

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
