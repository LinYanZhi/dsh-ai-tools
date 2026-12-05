//! ai-tool-setup: visible one-click sandbox bootstrap.
//! It copies ai-tool.exe, generates a local token, and starts `ai-tool serve`.
//! It does not hide, evade AV, steal credentials, or install a hidden service.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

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

fn default_target() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .or_else(|_| std::env::var("APPDATA"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join("ai-tool")
}

fn generate_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let pid = std::process::id() as u128;
    format!("{:032x}{:016x}", nanos, pid)
}

fn preflight() {
    let exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let program_files = std::env::var("ProgramFiles").unwrap_or_default();
    println!(
        "{{\"ok\":true,\"tool\":\"setup.preflight\",\"os\":{},\"arch\":{},\"admin\":{},\"current_exe\":{},\"program_files\":{},\"requires\":[\"uac-or-user-dir\",\"signed-or-pinned\",\"tls-enrollment\",\"uninstall\"]}}",
        jstr(std::env::consts::OS),
        jstr(std::env::consts::ARCH),
        is_admin(),
        jstr(&exe),
        jstr(&program_files)
    );
}

fn plan() {
    println!(
        "{{\"ok\":true,\"tool\":\"setup.plan\",\"binary\":\"ai-tool-setup.exe\",\"mode\":\"visible-sandbox-bootstrap\",\"steps\":[\
{{\"id\":\"preflight\",\"title\":\"check OS/arch/admin/disk/network\"}},\
{{\"id\":\"copy\",\"title\":\"copy ai-tool.exe to target dir\"}},\
{{\"id\":\"token\",\"title\":\"generate local serve token\"}},\
{{\"id\":\"start\",\"title\":\"start ai-tool serve\"}},\
{{\"id\":\"report\",\"title\":\"write install-result.json\"}}],\
\"next\":[\"service registration\",\"relay enrollment\",\"signed manifest\",\"uninstall\"],\
\"forbidden\":[\"hidden persistence\",\"av evasion\",\"credential theft\",\"unrestricted remote shell\"],\
\"status\":\"sandbox-install\"}}"
    );
}

fn stop_existing_ai_tool() {
    let mut command = Command::new("taskkill");
    command.args(["/F", "/IM", "ai-tool.exe"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let _ = command.status();
}

fn install(args: &[String]) -> ExitCode {
    if !args.iter().any(|v| v == "--yes") {
        eprintln!("install is a mutating action; pass --yes (or double-click start.cmd)");
        return ExitCode::from(2);
    }
    let target = arg_value(args, "--target-dir")
        .map(PathBuf::from)
        .unwrap_or_else(default_target);
    let port = arg_value(args, "--port")
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(8766);
    let no_start = args.iter().any(|v| v == "--no-start");
    let allow_shell = args.iter().any(|v| v == "--allow-shell");
    let keep_token = args.iter().any(|v| v == "--keep-token");
    let current = match std::env::current_exe() {
        Ok(v) => v,
        Err(error) => {
            eprintln!("current_exe failed: {error}");
            return ExitCode::from(1);
        }
    };
    let source = match current.parent() {
        Some(dir) => dir.join("ai-tool.exe"),
        None => {
            eprintln!("cannot locate setup directory");
            return ExitCode::from(1);
        }
    };
    if !source.exists() {
        eprintln!(
            "ai-tool.exe must be next to ai-tool-setup.exe: {}",
            source.display()
        );
        return ExitCode::from(1);
    }
    if let Err(error) = fs::create_dir_all(&target) {
        eprintln!("create target failed: {error}");
        return ExitCode::from(1);
    }
    let installed = target.join("ai-tool.exe");
    let mut copied = fs::copy(&source, &installed);
    if copied.is_err() && installed.exists() {
        stop_existing_ai_tool();
        std::thread::sleep(std::time::Duration::from_millis(800));
        copied = fs::copy(&source, &installed);
    }
    if let Err(error) = copied {
        eprintln!("copy ai-tool.exe failed: {error}");
        return ExitCode::from(1);
    }
    let token_file = target.join("serve-token.txt");
    let token = if keep_token && token_file.exists() {
        fs::read_to_string(&token_file)
            .map(|v| v.trim().to_string())
            .map_err(|e| format!("read existing token: {e}"))
            .unwrap_or_else(|_| generate_token())
    } else {
        generate_token()
    };
    if let Err(error) = fs::write(&token_file, token.as_bytes()) {
        eprintln!("write token failed: {error}");
        return ExitCode::from(1);
    }
    let setup_copy = target.join("ai-tool-setup.exe");
    let _ = fs::copy(&current, &setup_copy);

    let mut pid = 0u32;
    let mut started = false;
    if !no_start {
        let spawn = |flags: Option<u32>| -> std::io::Result<std::process::Child> {
            let mut serve_args = vec![
                "serve".to_string(),
                "--bind".to_string(),
                format!("0.0.0.0:{port}"),
                "--token-file".to_string(),
                token_file.to_string_lossy().to_string(),
            ];
            if allow_shell {
                serve_args.push("--allow-shell".to_string());
            }
            let mut command = Command::new(&installed);
            command
                .args(&serve_args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            #[cfg(windows)]
            if let Some(flags) = flags {
                use std::os::windows::process::CommandExt;
                command.creation_flags(flags);
            }
            command.spawn()
        };

        #[cfg(windows)]
        let child = spawn(Some(0x00000008 | 0x01000000))
            .or_else(|_| spawn(Some(0x00000008)))
            .or_else(|_| spawn(None));
        #[cfg(not(windows))]
        let child = spawn(None);

        match child {
            Ok(child) => {
                pid = child.id();
                started = true;
                let _ = fs::write(target.join("serve.pid"), pid.to_string());
            }
            Err(error) => {
                eprintln!("start serve failed: {error}");
                return ExitCode::from(1);
            }
        }
    }

    let result = format!(
        "{{\"ok\":true,\"tool\":\"setup.install\",\"target\":{},\"binary\":{},\"token_file\":{},\"token\":{},\"port\":{},\"allow_shell\":{},\"started\":{},\"pid\":{}}}",
        jstr(&target.to_string_lossy()),
        jstr(&installed.to_string_lossy()),
        jstr(&token_file.to_string_lossy()),
        jstr(&token),
        port,
        allow_shell,
        started,
        pid
    );
    let result_file = target.join("install-result.json");
    let _ = fs::write(&result_file, result.as_bytes());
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
            println!("usage: ai-tool-setup plan | preflight | install --yes [--target-dir DIR] [--port N] [--no-start]");
            ExitCode::SUCCESS
        }
    }
}
