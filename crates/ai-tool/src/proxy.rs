//! Windows WinINET proxy inspection. Read-only; never changes settings.

use serde_json::{json, Value};
use std::process::Command;

fn reg_value(name: &str) -> Option<String> {
    let mut command = Command::new("reg.exe");
    command.args([
        "query",
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings",
        "/v",
        name,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with(name))?;
    let mut parts = line.split_whitespace();
    parts.next()?;
    parts.next()?;
    Some(parts.collect::<Vec<_>>().join(" "))
}

pub fn status() -> Result<Value, String> {
    let enabled = reg_value("ProxyEnable")
        .map(|v| v.trim() == "0x1" || v.trim() == "1")
        .unwrap_or(false);
    let server = reg_value("ProxyServer").unwrap_or_default();
    let pac = reg_value("AutoConfigURL").unwrap_or_default();
    let mut warnings = Vec::new();
    if enabled && (server.contains("127.0.0.1") || server.to_lowercase().contains("localhost")) {
        warnings.push("proxy points at loopback; sandbox/remote hosts may not be able to reach it");
    }
    if enabled && server.is_empty() && pac.is_empty() {
        warnings.push("proxy is enabled but no server/PAC is set");
    }
    Ok(json!({
        "ok": true,
        "tool": "proxy.status",
        "enabled": enabled,
        "server": server,
        "pac": pac,
        "warnings": warnings
    }))
}
