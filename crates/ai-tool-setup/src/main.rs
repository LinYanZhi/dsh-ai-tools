//! ai-tool-setup: one-click install for a new Windows machine.
//!
//! Copies ai-tool.exe + ai-tool-gui.exe (frpc.exe only when an old install dir still
//! has one: the tunnel now runs inside ai-tool.exe, see decisions/0007), generates the
//! serve token, writes `%APPDATA%\ai-tool\frpc.toml`, starts the agent and
//! registers logon autostart. It never hides itself from the user, never evades
//! AV, never steals credentials and never opens an unrestricted shell.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn jstr(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn arg_value(args: &[String], key: &str) -> Option<String> {
    args.iter()
        .position(|a| a == key)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

#[cfg(windows)]
fn is_admin() -> bool {
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}

#[cfg(not(windows))]
fn is_admin() -> bool {
    false
}

fn app_data() -> PathBuf {
    let base = std::env::var("APPDATA")
        .ok()
        .or_else(|| std::env::var("LOCALAPPDATA").ok())
        .or_else(|| std::env::var("USERPROFILE").ok())
        .unwrap_or_else(|| ".".to_string());
    PathBuf::from(base).join("ai-tool")
}

fn default_target() -> PathBuf {
    app_data()
}

/// Binaries may live next to a shortcut; mutable state always lives here.
fn data_dir() -> PathBuf {
    app_data()
}

fn generate_token() -> String {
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

fn preflight() {
    let exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let program_files = std::env::var("ProgramFiles").unwrap_or_default();
    println!(
        "{{\"ok\":true,\"tool\":\"setup.preflight\",\"os\":{},\"arch\":{},\"admin\":{},\"current_exe\":{},\"program_files\":{},\"requires\":[\"uac-or-user-dir\",\"signed-or-pinned\",\"uninstall\"]}}",
        jstr(std::env::consts::OS),
        jstr(std::env::consts::ARCH),
        is_admin(),
        jstr(&exe),
        jstr(&program_files)
    );
}

fn plan() {
    println!(
        "{{\"ok\":true,\"tool\":\"setup.plan\",\"binary\":\"ai-tool-setup.exe\",\"mode\":\"visible-one-click\",\"steps\":[\
{{\"id\":\"preflight\",\"title\":\"check OS/arch/admin/disk/network\"}},\
{{\"id\":\"copy\",\"title\":\"copy ai-tool.exe + ai-tool-gui.exe + frpc.exe\"}},\
{{\"id\":\"token\",\"title\":\"generate local serve token\"}},\
{{\"id\":\"tunnel\",\"title\":\"write frpc.toml for the public relay\"}},\
{{\"id\":\"start\",\"title\":\"start serve + tunnel\"}},\
{{\"id\":\"autostart\",\"title\":\"register logon autostart (no console window)\"}},\
{{\"id\":\"report\",\"title\":\"write install-result.json\"}}],\
\"forbidden\":[\"hidden persistence\",\"av evasion\",\"credential theft\",\"unrestricted remote shell\"]}}"
    );
}

fn stop_existing_ai_tool() {
    let mut command = Command::new("taskkill");
    command.args(["/F", "/IM", "ai-tool.exe"]);
    hide(&mut command);
    let _ = command.status();
}

fn hide(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
}

fn copy_sidecar(source_dir: &Path, name: &str, target: &Path) -> Result<bool, String> {
    let source = source_dir.join(name);
    if !source.is_file() {
        return Ok(false);
    }
    let dest = target.join(name);
    fs::copy(&source, &dest).map_err(|e| format!("copy {name}: {e}"))?;
    Ok(true)
}

/// Rewrite the proxy block of an frpc config: unique name per host + remote port.
fn rewrite_frpc_config(text: &str, host: &str, remote_port: u16) -> String {
    let mut out = String::new();
    let mut in_proxies = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("[[proxies]]") {
            in_proxies = true;
            out.push_str(line);
            out.push('\n');
            continue;
        }
        if in_proxies && trimmed.starts_with("name") {
            out.push_str(&format!("name = \"ai-tool-{host}\"\n"));
            continue;
        }
        if in_proxies && trimmed.starts_with("remotePort") {
            out.push_str(&format!("remotePort = {remote_port}\n"));
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Run a child that itself spawns daemons. Never use `output()`: inherited pipe
/// handles would block setup until serve/frpc exit.
fn run_agent(exe: &Path, args: &[&str]) -> Result<(), String> {
    let log = app_data().join("logs");
    let _ = fs::create_dir_all(&log);
    let mut command = Command::new(exe);
    command.args(args);
    if let Ok(file) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log.join("setup.log"))
    {
        if let Ok(copy) = file.try_clone() {
            command.stdout(file).stderr(copy);
        }
    }
    hide(&mut command);
    match command.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("exit code {}", status.code().unwrap_or(-1))),
        Err(error) => Err(format!("{error}")),
    }
}

fn install(args: &[String]) -> ExitCode {
    if !args.iter().any(|v| v == "--yes") {
        eprintln!("install is a mutating action; pass --yes");
        return ExitCode::from(2);
    }
    let target = arg_value(args, "--target-dir")
        .map(PathBuf::from)
        .unwrap_or_else(default_target);
    let data = data_dir();
    let remote_port: u16 = arg_value(args, "--remote-port")
        .and_then(|v| v.parse().ok())
        .unwrap_or(7200);
    let allow_shell = args.iter().any(|v| v == "--allow-shell");
    let keep_token = args.iter().any(|v| v == "--keep-token");
    let no_start = args.iter().any(|v| v == "--no-start");
    let no_autostart = args.iter().any(|v| v == "--no-autostart");
    let current = match std::env::current_exe() {
        Ok(v) => v,
        Err(error) => {
            eprintln!("current_exe failed: {error}");
            return ExitCode::from(1);
        }
    };
    let source_dir = match current.parent() {
        Some(dir) => dir.to_path_buf(),
        None => {
            eprintln!("cannot locate setup directory");
            return ExitCode::from(1);
        }
    };
    if !source_dir.join("ai-tool.exe").is_file() {
        eprintln!(
            "ai-tool.exe must be next to ai-tool-setup.exe: {}",
            source_dir.display()
        );
        return ExitCode::from(1);
    }
    if let Err(error) = fs::create_dir_all(&target) {
        eprintln!("create target failed: {error}");
        return ExitCode::from(1);
    }
    let installed = target.join("ai-tool.exe");
    let mut copied = fs::copy(source_dir.join("ai-tool.exe"), &installed);
    if copied.is_err() && installed.exists() {
        stop_existing_ai_tool();
        std::thread::sleep(std::time::Duration::from_millis(800));
        copied = fs::copy(source_dir.join("ai-tool.exe"), &installed);
    }
    if let Err(error) = copied {
        eprintln!("copy ai-tool.exe failed: {error}");
        return ExitCode::from(1);
    }
    let mut copied_gui = false;
    let mut copied_frpc = false;
    match copy_sidecar(&source_dir, "ai-tool-gui.exe", &target) {
        Ok(v) => copied_gui = v,
        Err(error) => eprintln!("warning: {error}"),
    }
    match copy_sidecar(&source_dir, "frpc.exe", &target) {
        Ok(v) => copied_frpc = v,
        Err(error) => eprintln!("warning: {error}"),
    }
    let _ = fs::copy(&current, target.join("ai-tool-setup.exe"));

    let token_file = data.join("serve.token");
    let token = if keep_token && token_file.exists() {
        fs::read_to_string(&token_file)
            .map(|v| v.trim().to_string())
            .unwrap_or_else(|_| generate_token())
    } else {
        generate_token()
    };
    let _ = fs::write(&token_file, token.as_bytes());
    // Older builds used serve-token.txt; leave a copy for compatibility.
    let _ = fs::write(data.join("serve-token.txt"), token.as_bytes());

    let mut tunnel_written = false;
    if let Some(config_source) = arg_value(args, "--frpc-config").map(PathBuf::from) {
        match fs::read_to_string(&config_source) {
            Ok(text) => {
                let host = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "host".into());
                let rewritten = rewrite_frpc_config(&text, &host.to_ascii_lowercase(), remote_port);
                if let Err(error) = fs::write(data.join("frpc.toml"), rewritten) {
                    eprintln!("write frpc.toml failed: {error}");
                } else {
                    tunnel_written = true;
                }
            }
            Err(error) => eprintln!("read --frpc-config failed: {error}"),
        }
    }

    let mut started = false;
    let mut autostart = false;
    if !no_start {
        let mut up_args: Vec<&str> = vec!["agent", "up"];
        if allow_shell {
            up_args.push("--allow-shell");
        }
        match run_agent(&installed, &up_args) {
            Ok(_) => started = true,
            Err(error) => eprintln!("agent up failed: {error}"),
        }
    }
    if !no_autostart {
        match run_agent(&installed, &["agent", "autostart", "on"]) {
            Ok(_) => autostart = true,
            Err(error) => eprintln!("autostart failed: {error}"),
        }
    }

    let result = format!(
        "{{\"ok\":true,\"tool\":\"setup.install\",\"target\":{},\"binary\":{},\"gui\":{},\"frpc\":{},\"token_file\":{},\"port\":{},\"tunnel\":{},\"started\":{},\"autostart\":{}}}",
        jstr(&target.to_string_lossy()),
        jstr(&installed.to_string_lossy()),
        copied_gui,
        copied_frpc,
        jstr(&token_file.to_string_lossy()),
        remote_port,
        tunnel_written,
        started,
        autostart
    );
    let _ = fs::write(data.join("install-result.json"), result.as_bytes());
    println!("{result}");
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("plan") => {
            plan();
            ExitCode::SUCCESS
        }
        Some("preflight") => {
            preflight();
            ExitCode::SUCCESS
        }
        Some("install") => install(&args[1..]),
        _ => {
            println!("ai-tool-setup 0.1.0");
            println!("usage: ai-tool-setup plan | preflight | install --yes [--target-dir DIR] [--remote-port N] [--frpc-config FILE] [--allow-shell] [--no-start] [--no-autostart] [--keep-token]");
            ExitCode::SUCCESS
        }
    }
}
