//! agent: keep `serve` and the public frpc tunnel alive for a logged-in user.
//!
//! The GUI is a console, not the daemon owner: starting the GUI can bring the
//! agent up, but closing it must not take remote control down.
//!
//! Contract:
//!   ai-tool agent up [--allow-shell] [--no-tunnel]
//!   ai-tool agent down
//!   ai-tool agent restart [--allow-shell]
//!   ai-tool agent status
//!   ai-tool agent autostart on|off|status
//!
//! State lives in `%APPDATA%\ai-tool\agent.json`; the token is the same
//! `serve.token` file the GUI shows. Nothing here listens on a public
//! interface: `serve` binds loopback and frpc makes an outbound tunnel.

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode as ProcessExit, Stdio};
use std::time::Duration;

pub const LOCAL_ADDR: &str = "127.0.0.1:8766";

fn data_dir() -> PathBuf {
    let base = env::var("APPDATA")
        .ok()
        .map(PathBuf::from)
        .or_else(|| env::var("USERPROFILE").ok().map(PathBuf::from))
        .unwrap_or_else(env::temp_dir);
    base.join("ai-tool")
}

fn token_path() -> PathBuf {
    data_dir().join("serve.token")
}

fn state_path() -> PathBuf {
    data_dir().join("agent.json")
}

fn frpc_config_path() -> PathBuf {
    data_dir().join("frpc.toml")
}

fn log_dir() -> PathBuf {
    data_dir().join("logs")
}

fn random_token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut out = String::new();
    for i in 0..4u32 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
        );
        h.write_u32(i);
        h.write_u32(std::process::id());
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

pub fn ensure_token() -> std::io::Result<String> {
    let path = token_path();
    if let Ok(text) = fs::read_to_string(&path) {
        let token = text.trim().to_string();
        if token.len() >= 32 {
            return Ok(token);
        }
    }
    let token = random_token();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(&path, token.as_bytes())?;
    Ok(token)
}

fn read_token() -> String {
    fs::read_to_string(token_path())
        .map(|v| v.trim().to_string())
        .unwrap_or_default()
}

fn service_pid() -> Option<u32> {
    let mut stream =
        TcpStream::connect_timeout(&LOCAL_ADDR.parse().ok()?, Duration::from_millis(500)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
    let request =
        format!("GET /health HTTP/1.1\r\nHost: {LOCAL_ADDR}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).ok()?;
    let mut body = String::new();
    stream.read_to_string(&mut body).ok()?;
    let json = body.split("\r\n\r\n").nth(1).unwrap_or("");
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    value.get("pid")?.as_u64().map(|v| v as u32)
}

#[derive(Default)]
struct State {
    serve_pid: Option<u32>,
    frpc_pid: Option<u32>,
    allow_shell: bool,
    autostart: bool,
}

fn load_state() -> State {
    let text = fs::read_to_string(state_path()).unwrap_or_default();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    State {
        serve_pid: value
            .get("serve_pid")
            .and_then(|v| v.as_u64())
            .map(|v| v as u32),
        frpc_pid: value
            .get("frpc_pid")
            .and_then(|v| v.as_u64())
            .map(|v| v as u32),
        allow_shell: value
            .get("allow_shell")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        autostart: value
            .get("autostart")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
    }
}

fn save_state(state: &State) {
    let value = serde_json::json!({
        "serve_pid": state.serve_pid,
        "frpc_pid": state.frpc_pid,
        "allow_shell": state.allow_shell,
        "autostart": state.autostart,
    });
    let _ = fs::create_dir_all(data_dir());
    let _ = fs::write(state_path(), value.to_string());
}

/// Process liveness by image name: a reused PID must not be killed.
fn process_alive(pid: u32, expected: &str) -> bool {
    let mut command = Command::new("tasklist");
    command.args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]);
    hide(&mut command);
    match command.output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .to_ascii_lowercase()
            .contains(&expected.to_ascii_lowercase()),
        Err(_) => false,
    }
}

fn kill(pid: u32, expected: &str) -> bool {
    if !process_alive(pid, expected) {
        return false;
    }
    let mut command = Command::new("taskkill");
    command.args(["/PID", &pid.to_string(), "/F"]);
    hide(&mut command);
    command.status().map(|s| s.success()).unwrap_or(false)
}

/// Daemons must not inherit the agent's stdout/stderr pipes. If they do, a
/// caller that captures `agent up` output waits forever for EOF (the daemon
/// keeps the pipe open). Mark our stdio non-inheritable before spawning.
#[cfg(windows)]
fn detach_stdio_inheritance() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(which: u32) -> *mut core::ffi::c_void;
        fn SetHandleInformation(handle: *mut core::ffi::c_void, mask: u32, flags: u32) -> i32;
    }
    const HANDLE_FLAG_INHERIT: u32 = 0x1;
    // STD_INPUT/OUTPUT/ERROR = -10/-11/-12
    for which in [0xFFFF_FFF6u32, 0xFFFF_FFF5, 0xFFFF_FFF4] {
        let handle = unsafe { GetStdHandle(which) };
        if handle.is_null() || handle as isize == -1 {
            continue;
        }
        unsafe {
            SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0);
        }
    }
}

#[cfg(not(windows))]
fn detach_stdio_inheritance() {}

fn hide(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
}

fn spawn_hidden(command: &mut Command) -> std::io::Result<std::process::Child> {
    command.stdin(Stdio::null());
    hide(command);
    command.spawn()
}

fn cli_exe() -> std::io::Result<PathBuf> {
    env::current_exe()
}

fn log_file(name: &str) -> PathBuf {
    let dir = log_dir();
    let _ = fs::create_dir_all(&dir);
    dir.join(name)
}

struct TunnelInfo {
    server: String,
    remote_port: u16,
    /// Proxy name from `frpc.toml`; a stcp proxy has no public port to show.
    name: String,
    stcp: bool,
}

fn tunnel_info() -> Option<TunnelInfo> {
    let text = fs::read_to_string(frpc_config_path()).ok()?;
    let mut server = String::new();
    let mut port = 0u16;
    let mut name = String::new();
    let mut stcp = false;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("serverAddr") {
            server = rest
                .trim_start_matches([' ', '='])
                .trim()
                .trim_matches('"')
                .to_string();
        }
        if let Some(rest) = line.strip_prefix("remotePort") {
            port = rest
                .trim_start_matches([' ', '='])
                .trim()
                .trim_matches('"')
                .parse()
                .unwrap_or(0);
        }
        if let Some(rest) = line.strip_prefix("name") {
            let value = rest.trim_start_matches([' ', '=']).trim().trim_matches('"');
            if !value.is_empty() && !value.contains('{') {
                name = value.to_string();
            }
        }
        if let Some(rest) = line.strip_prefix("type") {
            if rest.trim().trim_matches('"').contains("stcp") {
                stcp = true;
            }
        }
    }
    if server.is_empty() {
        return None;
    }
    // tcp needs a remote port; stcp is reached through an frps-side visitor instead.
    if !stcp && port == 0 {
        return None;
    }
    Some(TunnelInfo {
        server,
        remote_port: port,
        name,
        stcp,
    })
}

fn start_serve(allow_shell: bool) -> Result<u32, String> {
    if let Some(pid) = service_pid() {
        let state = load_state();
        if !allow_shell || state.allow_shell {
            return Ok(pid);
        }
        // The running process was started without shell. `agent up --allow-shell`
        // used to report success without changing the live permission, so restart
        // our own serve process before starting it again.
        let _ = command_down();
        std::thread::sleep(Duration::from_millis(600));
    }
    ensure_token().map_err(|e| format!("token: {e}"))?;
    let exe = cli_exe().map_err(|e| format!("current_exe: {e}"))?;
    let log = log_file("serve.log");
    let mut command = Command::new(exe);
    command
        .args(["serve", "--bind", LOCAL_ADDR, "--token-file"])
        .arg(token_path())
        .stdout(Stdio::from(
            fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log)
                .map_err(|e| format!("log: {e}"))?,
        ))
        .stderr(Stdio::null());
    if allow_shell {
        command.arg("--allow-shell");
    }
    detach_stdio_inheritance();
    let child = spawn_hidden(&mut command).map_err(|e| format!("spawn serve: {e}"))?;
    // Dropping Child neither kills nor waits: remote control must outlive the GUI.
    drop(child);
    std::thread::sleep(Duration::from_millis(400));
    service_pid().ok_or_else(|| "serve did not answer /health".to_string())
}

fn start_tunnel() -> Result<Option<u32>, String> {
    let config = frpc_config_path();
    if !config.is_file() {
        return Ok(None);
    }
    if let Some(pid) = load_state().frpc_pid {
        if process_alive(pid, "ai-tool.exe") {
            return Ok(Some(pid));
        }
    }
    let exe = std::env::current_exe().map_err(|e| format!("exe: {e}"))?;
    let log = log_file("tunnel.log");
    let mut command = Command::new(exe);
    command.arg("tunnel").stdout(Stdio::from(
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log)
            .map_err(|e| format!("log: {e}"))?,
    ));
    command.stderr(Stdio::null());
    detach_stdio_inheritance();
    let child = spawn_hidden(&mut command).map_err(|e| format!("spawn tunnel: {e}"))?;
    let pid = child.id();
    drop(child);
    Ok(Some(pid))
}

fn command_up(args: &[String]) -> ProcessExit {
    let allow_shell = args.iter().any(|v| v == "--allow-shell");
    let no_tunnel = args.iter().any(|v| v == "--no-tunnel");
    let mut state = load_state();
    // `up` is idempotent: an already-running serve keeps the permission it was
    // started with, so the GUI must not report "shell 未开放" while it is open.
    let already_running = service_pid().is_some();
    state.allow_shell = allow_shell || (already_running && state.allow_shell);
    state.autostart = autostart_enabled();
    match start_serve(allow_shell) {
        Ok(pid) => state.serve_pid = Some(pid),
        Err(error) => {
            eprintln!("agent up failed: {error}");
            return ProcessExit::from(2);
        }
    }
    if !no_tunnel {
        match start_tunnel() {
            Ok(pid) => state.frpc_pid = pid,
            Err(error) => eprintln!("tunnel warning: {error}"),
        }
    }
    save_state(&state);
    status_json()
}

fn command_down() -> ProcessExit {
    let mut state = load_state();
    let mut stopped = Vec::new();
    if let Some(pid) = state.frpc_pid {
        if kill(pid, "ai-tool.exe") {
            stopped.push(format!("tunnel:{pid}"));
        }
    }
    let serve = service_pid().or(state.serve_pid);
    if let Some(pid) = serve {
        if kill(pid, "ai-tool.exe") {
            stopped.push(format!("serve:{pid}"));
        }
    }
    state.serve_pid = None;
    state.frpc_pid = None;
    save_state(&state);
    println!(
        "{{\"ok\":true,\"tool\":\"agent.down\",\"stopped\":[{}]}}",
        stopped
            .iter()
            .map(|v| format!("\"{v}\""))
            .collect::<Vec<_>>()
            .join(",")
    );
    ProcessExit::SUCCESS
}

fn status_json() -> ProcessExit {
    let token = read_token();
    let serve_pid = service_pid();
    let state = load_state();
    let frpc_pid = state
        .frpc_pid
        .filter(|pid| process_alive(*pid, "ai-tool.exe"));
    let tunnel = tunnel_info();
    let public = tunnel
        .as_ref()
        .filter(|t| !t.stcp)
        .map(|t| format!("http://{}:{}", t.server, t.remote_port))
        .unwrap_or_default();
    let tunnel_name = tunnel.as_ref().map(|t| t.name.clone()).unwrap_or_default();
    let autostart = state.autostart;
    let value = serde_json::json!({
        "ok": true,
        "tool": "agent.status",
        "serve": {
            "online": serve_pid.is_some(),
            "pid": serve_pid,
            "addr": LOCAL_ADDR,
        },
        "tunnel": {
            "running": frpc_pid.is_some(),
            "pid": frpc_pid,
            "public": public,
            "name": tunnel_name,
            "stcp": tunnel.as_ref().map(|t| t.stcp).unwrap_or(false),
            "configured": tunnel.is_some(),
        },
        "token_file": token_path().to_string_lossy(),
        "token_ready": token.len() >= 32,
        "allow_shell": state.allow_shell,
        "autostart": autostart,
        "data_dir": data_dir().to_string_lossy(),
    });
    println!("{value}");
    ProcessExit::SUCCESS
}

fn startup_dir() -> PathBuf {
    let base = env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| data_dir());
    base.join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("Startup")
}

/// Startup-folder launcher: no admin, no Task Scheduler, no console window.
fn autostart_path() -> PathBuf {
    startup_dir().join("ai-tool-agent.vbs")
}

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "ai-tool-agent";

fn run_key_installed() -> bool {
    let mut command = Command::new("reg.exe");
    command.args(["query", RUN_KEY, "/v", RUN_VALUE]);
    hide(&mut command);
    command
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

fn install_run_key(exe: &Path) -> Result<(), String> {
    let command_line = format!("{} agent up", vbs_quote(&exe.to_string_lossy()));
    let mut command = Command::new("reg.exe");
    command.args([
        "add",
        RUN_KEY,
        "/v",
        RUN_VALUE,
        "/t",
        "REG_SZ",
        "/d",
        &command_line,
        "/f",
    ]);
    hide(&mut command);
    let out = command.output().map_err(|e| format!("reg add: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn remove_run_key() {
    let mut command = Command::new("reg.exe");
    command.args(["delete", RUN_KEY, "/v", RUN_VALUE, "/f"]);
    hide(&mut command);
    let _ = command.output();
}

fn autostart_enabled() -> bool {
    autostart_path().is_file() || run_key_installed()
}

fn vbs_quote(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn write_autostart_vbs(exe: &Path) -> std::io::Result<PathBuf> {
    let path = autostart_path();
    let command = format!("{} agent up", vbs_quote(&exe.to_string_lossy()));
    let script = format!(
        "' ai-tool autostart: start serve + tunnel without a console window.\r\n\
         WScript.Sleep 15000\r\n\
         Set sh = CreateObject(\"WScript.Shell\")\r\n\
         sh.Run {}, 0, False\r\n",
        vbs_quote(&command)
    );
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(&path, script)?;
    Ok(path)
}

fn command_autostart(args: &[String]) -> ProcessExit {
    let action = args.first().map(String::as_str).unwrap_or("status");
    match action {
        "on" => {
            let exe = match cli_exe() {
                Ok(v) => v,
                Err(error) => {
                    eprintln!("current_exe: {error}");
                    return ProcessExit::from(1);
                }
            };
            let vbs = match write_autostart_vbs(&exe) {
                Ok(v) => v,
                Err(error) => {
                    // Some locked-down Windows profiles deny writing to the
                    // Startup folder. Fall back to the per-user Run key.
                    if let Err(key_error) = install_run_key(&exe) {
                        eprintln!("autostart failed: startup={error}; run_key={key_error}");
                        return ProcessExit::from(1);
                    }
                    autostart_path()
                }
            };
            let mut state = load_state();
            state.autostart = true;
            save_state(&state);
            println!(
                "{{\"ok\":true,\"tool\":\"agent.autostart\",\"state\":\"on\",\"script\":{}}}",
                ai_tool_core::json_string(&vbs.to_string_lossy())
            );
            ProcessExit::SUCCESS
        }
        "off" => {
            let _ = fs::remove_file(autostart_path());
            remove_run_key();
            let mut state = load_state();
            state.autostart = false;
            save_state(&state);
            println!("{{\"ok\":true,\"tool\":\"agent.autostart\",\"state\":\"off\"}}");
            ProcessExit::SUCCESS
        }
        _ => {
            println!(
                "{{\"ok\":true,\"tool\":\"agent.autostart\",\"state\":{},\"script\":{}}}",
                if autostart_enabled() {
                    "\"on\""
                } else {
                    "\"off\""
                },
                ai_tool_core::json_string(&autostart_path().to_string_lossy())
            );
            ProcessExit::SUCCESS
        }
    }
}
/// Hidden entry for the detached tunnel process: `ai-tool tunnel` keeps the
/// in-process frp client alive for as long as the process runs.
pub fn tunnel_run(_args: &[String]) -> ProcessExit {
    let config = frpc_config_path();
    if !config.is_file() {
        eprintln!("tunnel: missing {}", config.display());
        return ProcessExit::from(2);
    }
    if let Err(error) = frp_client::start(config) {
        eprintln!("tunnel: {error}");
        return ProcessExit::from(2);
    }
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}

pub fn run(args: &[String]) -> ProcessExit {
    let sub = args.first().map(String::as_str).unwrap_or("status");
    match sub {
        "up" => command_up(&args[1..]),
        "down" => command_down(),
        "restart" => {
            let _ = command_down();
            std::thread::sleep(Duration::from_millis(600));
            command_up(&args[1..])
        }
        "status" => status_json(),
        "autostart" => command_autostart(&args[1..]),
        other => {
            eprintln!("agent supports: up | down | restart | status | autostart on|off|status (got {other})");
            ProcessExit::from(2)
        }
    }
}
