//! FlClash read-only inspection. No config writes, no subscription URLs, no secrets.

use serde_json::{json, Value};
use std::fs;
use std::io::Read;
use std::net::TcpStream;
use std::path::{Path, PathBuf};

fn data_dir() -> Option<PathBuf> {
    let appdata = std::env::var("APPDATA").ok()?;
    let p = PathBuf::from(appdata).join("com.follow").join("clash");
    p.is_dir().then_some(p)
}

fn prefs(dir: &Path) -> Result<Value, String> {
    let file = dir.join("shared_preferences.json");
    let raw = fs::read_to_string(&file).map_err(|e| format!("read prefs: {e}"))?;
    let root: Value = serde_json::from_str(&raw).map_err(|e| format!("parse prefs: {e}"))?;
    let cfg = root
        .get("flutter.config")
        .and_then(Value::as_str)
        .ok_or("flutter.config missing")?;
    serde_json::from_str(cfg).map_err(|e| format!("parse flutter.config: {e}"))
}

fn profiles(cfg: &Value) -> Vec<Value> {
    cfg.get("profiles")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn current_profile(cfg: &Value) -> Option<Value> {
    let id = cfg.get("currentProfileId").and_then(Value::as_str)?;
    profiles(cfg)
        .into_iter()
        .find(|p| p.get("id").and_then(Value::as_str) == Some(id))
}

fn yaml_for_profile(dir: &Path, profile: &Value) -> Result<serde_yaml::Value, String> {
    let id = profile
        .get("id")
        .and_then(Value::as_str)
        .ok_or("profile id missing")?;
    let file = dir.join("profiles").join(format!("{id}.yaml"));
    let text = fs::read_to_string(&file).map_err(|e| format!("read profile: {e}"))?;
    serde_yaml::from_str(&text).map_err(|e| format!("parse profile: {e}"))
}

fn port_open(port: u16) -> bool {
    TcpStream::connect_timeout(
        &format!("127.0.0.1:{port}")
            .parse()
            .unwrap_or_else(|_| "127.0.0.1:7890".parse().unwrap()),
        std::time::Duration::from_millis(300),
    )
    .map(|mut s| {
        let mut buf = [0u8; 1];
        let _ = s.read(&mut buf);
        true
    })
    .unwrap_or(false)
}

fn mask_label(profile: &Value) -> String {
    profile
        .get("label")
        .or_else(|| profile.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("(unnamed)")
        .to_string()
}

pub fn status() -> Result<Value, String> {
    let dir = data_dir().ok_or("FlClash data directory not found")?;
    let cfg = prefs(&dir)?;
    let current = current_profile(&cfg);
    let sys = crate::proxy::status()?;
    Ok(json!({
        "ok": true,
        "tool": "proxy.flclash.status",
        "dataDir": dir.to_string_lossy(),
        "corePort7890": port_open(7890),
        "systemProxy": sys,
        "profiles": profiles(&cfg).len(),
        "currentProfile": current.as_ref().map(mask_label),
        "currentProfileId": cfg.get("currentProfileId").cloned().unwrap_or(Value::Null)
    }))
}

pub fn subscriptions() -> Result<Value, String> {
    let dir = data_dir().ok_or("FlClash data directory not found")?;
    let cfg = prefs(&dir)?;
    let current_id = cfg.get("currentProfileId").and_then(Value::as_str);
    let items: Vec<Value> = profiles(&cfg)
        .iter()
        .map(|p| {
            let id = p.get("id").and_then(Value::as_str).unwrap_or("");
            json!({
                "id": id,
                "label": mask_label(p),
                "current": current_id == Some(id),
                "hasUrl": p.get("url").and_then(Value::as_str).map(|u| !u.is_empty()).unwrap_or(false),
                "interval": p.get("interval").cloned().unwrap_or(Value::Null)
            })
        })
        .collect();
    Ok(json!({
        "ok": true,
        "tool": "proxy.flclash.subscriptions",
        "count": items.len(),
        "items": items
    }))
}

pub fn nodes(limit: usize) -> Result<Value, String> {
    let dir = data_dir().ok_or("FlClash data directory not found")?;
    let cfg = prefs(&dir)?;
    let profile = current_profile(&cfg).ok_or("no current profile")?;
    let yaml = yaml_for_profile(&dir, &profile)?;
    let mut nodes = Vec::new();
    if let Some(proxies) = yaml.get("proxies").and_then(serde_yaml::Value::as_sequence) {
        for p in proxies.iter().take(limit) {
            let name = p
                .get("name")
                .and_then(serde_yaml::Value::as_str)
                .unwrap_or("(unnamed)");
            let kind = p
                .get("type")
                .and_then(serde_yaml::Value::as_str)
                .unwrap_or("");
            nodes.push(json!({"name": name, "type": kind}));
        }
    }
    let mut groups = Vec::new();
    if let Some(gs) = yaml.get("proxy-groups").and_then(serde_yaml::Value::as_sequence) {
        for g in gs.iter().take(limit) {
            let name = g
                .get("name")
                .and_then(serde_yaml::Value::as_str)
                .unwrap_or("(unnamed)");
            let kind = g
                .get("type")
                .and_then(serde_yaml::Value::as_str)
                .unwrap_or("");
            groups.push(json!({"name": name, "type": kind}));
        }
    }
    Ok(json!({
        "ok": true,
        "tool": "proxy.flclash.nodes",
        "profile": mask_label(&profile),
        "nodeCount": nodes.len(),
        "groupCount": groups.len(),
        "nodes": nodes,
        "groups": groups
    }))
}
