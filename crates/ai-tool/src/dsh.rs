//! Native DSH local RPC client: session list and rename.
//! This replaces the .mjs path for these two operations. No Node required.

use base64::Engine;
use hmac::{Hmac, Mac};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

fn b64u(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn home_arg(args: &[String]) -> PathBuf {
    let name = args
        .iter()
        .position(|v| v == "--home")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .or_else(|| std::env::var("DSH_HOME").ok())
        .unwrap_or_else(|| "dsh0".to_string());
    if name.starts_with("dsh") && !name.contains('\\') && !name.contains('/') {
        let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(profile).join(format!(".{name}"))
    } else {
        PathBuf::from(name)
    }
}

fn web_port(home: &Path, args: &[String]) -> u16 {
    if let Some(i) = args.iter().position(|v| v == "--web-port") {
        if let Some(v) = args.get(i + 1).and_then(|v| v.parse::<u16>().ok()) {
            return v;
        }
    }
    let name = home.file_name().and_then(|v| v.to_str()).unwrap_or("");
    if let Some(digit) = name
        .strip_prefix(".dsh")
        .and_then(|v| v.parse::<u16>().ok())
    {
        3080 + digit
    } else {
        3080
    }
}

fn secret(home: &Path) -> Result<Vec<u8>, String> {
    let file = home.join(".credentials.yaml");
    let yaml = std::fs::read_to_string(&file).map_err(|e| format!("read credentials: {e}"))?;
    let marker = "client-connection/browser-session:";
    let idx = yaml
        .find(marker)
        .ok_or_else(|| format!("browser-session secret not found in {}", file.display()))?;
    let tail = &yaml[idx..];
    for line in tail.lines() {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("secret:") {
            return base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(value.trim())
                .map_err(|e| format!("decode secret: {e}"));
        }
    }
    Err("secret field not found".into())
}

fn auth_cookie(home: &Path, authority: &str) -> Result<String, String> {
    let secret = secret(home)?;
    let name = format!(
        "dsh-auth-{}",
        b64u(Sha256::digest(authority.as_bytes()).as_slice())
    );
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let body_value = json!({
        "version": 1,
        "authority": authority,
        "issuedAt": now,
        "expiresAt": now + 86_400_000u64
    });
    let body = b64u(body_value.to_string().as_bytes());
    let mut mac = HmacSha256::new_from_slice(&secret).map_err(|e| format!("hmac: {e}"))?;
    mac.update(body.as_bytes());
    let sig = b64u(&mac.finalize().into_bytes());
    Ok(format!("{name}=v1.{body}.{sig}"))
}

fn rpc(home: &Path, authority: &str, method: &str, args: Value) -> Result<Value, String> {
    let cookie = auth_cookie(home, authority)?;
    let body = json!({
        "type": "client-request",
        "rpcId": Uuid::new_v4().to_string(),
        "method": method,
        "payload": {"args": args}
    });
    let url = format!("http://{authority}/api/{method}");
    let response = ureq::post(&url)
        .set("Host", authority)
        .set("Cookie", &cookie)
        .set("Content-Type", "application/json")
        .timeout(std::time::Duration::from_secs(20))
        .send_string(&body.to_string())
        .map_err(|e| format!("DSH RPC {method} request failed: {e}"))?;
    let text = response
        .into_string()
        .map_err(|e| format!("DSH RPC {method} read: {e}"))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|e| format!("DSH RPC {method} json: {e}; body={text}"))?;
    let result = value
        .get("result")
        .ok_or_else(|| format!("DSH RPC {method} missing result: {text}"))?;
    if result.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(format!(
            "DSH RPC {method} failed: {}",
            result.get("error").unwrap_or(&value)
        ));
    }
    Ok(result.get("value").cloned().unwrap_or(Value::Null))
}

fn arg<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    args.iter()
        .position(|v| v == key)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

pub fn run(args: &[String]) -> Result<Value, String> {
    let home = home_arg(args);
    let port = web_port(&home, args);
    let authority = format!("127.0.0.1:{port}");
    match args.first().map(String::as_str) {
        Some("list") => {
            let value = rpc(&home, &authority, "session/list", json!({"_request": {}}))?;
            Ok(value)
        }
        Some("rename") => {
            let session_id = arg(args, "--session").ok_or("dsh rename requires --session <id>")?;
            let title = arg(args, "--title").ok_or("dsh rename requires --title <text>")?;
            let execute = args.iter().any(|v| v == "--yes");
            if !execute {
                return Ok(json!({
                    "ok": true,
                    "dry_run": true,
                    "home": home.to_string_lossy(),
                    "authority": authority,
                    "sessionId": session_id,
                    "title": title
                }));
            }
            let value = rpc(
                &home,
                &authority,
                "session/rename",
                json!({"request": {"sessionId": session_id, "title": title}}),
            )?;
            Ok(json!({
                "ok": true,
                "home": home.to_string_lossy(),
                "authority": authority,
                "sessionId": session_id,
                "title": title,
                "result": value
            }))
        }
        _ => Err("dsh supports: list | rename --session <id> --title <text> [--yes]".into()),
    }
}
