//! GUI-side view of the agent: file reads for snapshots, CLI calls for actions.
//!
//! The GUI never spawns `serve` or `frpc` itself, never touches the firewall and
//! never elevates. It reads `%APPDATA%\ai-tool` and calls `ai-tool agent ...`,
//! so the daemon can outlive the window and one code path owns process control.

use std::path::PathBuf;
use std::process::Command;

pub const LOCAL_ADDR: &str = "127.0.0.1:8766";

pub struct AgentSnapshot {
    pub tunnel_configured: bool,
    pub public_url: String,
    pub autostart: bool,
    pub allow_shell: bool,
    pub token: String,
    pub token_file: String,
    pub data_dir: String,
}

fn data_dir() -> PathBuf {
    let base = std::env::var("APPDATA")
        .ok()
        .map(PathBuf::from)
        .or_else(|| std::env::var("USERPROFILE").ok().map(PathBuf::from))
        .unwrap_or_else(std::env::temp_dir);
    base.join("ai-tool")
}

fn token_path() -> PathBuf {
    data_dir().join("serve.token")
}

fn read_json(path: PathBuf) -> serde_json::Value {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(serde_json::Value::Null)
}

/// Cheap snapshot: only local files, safe to call on every frame tick.
pub fn read() -> AgentSnapshot {
    let state = read_json(data_dir().join("agent.json"));
    let token = std::fs::read_to_string(token_path())
        .map(|v| v.trim().to_string())
        .unwrap_or_default();
    let (tunnel_configured, public_url) = match tunnel_info() {
        Some((server, port)) => (true, format!("http://{server}:{port}")),
        None => (false, String::new()),
    };
    AgentSnapshot {
        tunnel_configured,
        public_url,
        autostart: state
            .get("autostart")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        allow_shell: state
            .get("allow_shell")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        token,
        token_file: token_path().to_string_lossy().to_string(),
        data_dir: data_dir().to_string_lossy().to_string(),
    }
}

fn tunnel_info() -> Option<(String, u16)> {
    let text = std::fs::read_to_string(data_dir().join("frpc.toml")).ok()?;
    let mut server = String::new();
    let mut port = 0u16;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("serverAddr") {
            server = rest
                .trim_start_matches(|c| c == ' ' || c == '=')
                .trim()
                .trim_matches('"')
                .to_string();
        }
        if let Some(rest) = line.strip_prefix("remotePort") {
            port = rest
                .trim_start_matches(|c| c == ' ' || c == '=')
                .trim()
                .trim_matches('"')
                .parse()
                .unwrap_or(0);
        }
    }
    if server.is_empty() || port == 0 {
        None
    } else {
        Some((server, port))
    }
}

pub fn probe_public(url: &str) -> bool {
    if url.is_empty() {
        return false;
    }
    ureq::get(&format!("{url}/health"))
        .timeout(std::time::Duration::from_millis(700))
        .call()
        .is_ok()
}

/// Locate the CLI next to the GUI binary. `AI_TOOL_CLI` overrides for development.
pub fn cli() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("AI_TOOL_CLI") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let exe = std::env::current_exe().ok()?;
    let sibling = exe.parent()?.join("ai-tool.exe");
    if sibling.is_file() {
        return Some(sibling);
    }
    None
}

/// Run `ai-tool agent ...` hidden. The child spawns serve/frpc, so we must use
/// `status()` with file-backed stdio: `output()` pipes would never close.
pub fn run_agent(args: &[&str]) -> Result<(), String> {
    let cli = cli().ok_or_else(|| "找不到同目录的 ai-tool.exe".to_string())?;
    let log = data_dir().join("logs").join("agent-ui.log");
    if let Some(dir) = log.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut command = Command::new(cli);
    command.arg("agent").args(args);
    if let Ok(file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
    {
        if let Ok(copy) = file.try_clone() {
            command.stdout(file).stderr(copy);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    match command.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!(
            "退出码 {}（详见 {}）",
            status.code().unwrap_or(-1),
            log.display()
        )),
        Err(error) => Err(format!("启动 ai-tool 失败：{error}")),
    }
}

/// The whole "console content" a user copies to an AI.
pub fn connection_text(snapshot: &AgentSnapshot) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "ai-tool 公网地址: {}\n",
        if snapshot.public_url.is_empty() {
            "（未配置隧道）"
        } else {
            &snapshot.public_url
        }
    ));
    out.push_str(&format!("ai-tool token: {}\n", snapshot.token));
    out.push_str("调用: POST /run  Authorization: Bearer <token>  {\"args\":[\"files\",\"stat\",\"C:\\\\path\"]}\n");
    out
}
