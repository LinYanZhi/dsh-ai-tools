use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::process::ExitCode as ProcessExit;

use ai_tool_core::{
    json_string, usage, ExitCode, ARCHIVE, BROWSER, DESKTOP, DOWNLOAD, FILES, MEMORY, OCR, VERSION,
};

mod agent;
mod dsh;
pub(crate) mod proxy;

fn arg_value(args: &[String], key: &str) -> Option<String> {
    args.iter()
        .position(|a| a == key)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn hide_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: never flash a console for shell children.
        command.creation_flags(0x08000000);
    }
}

fn print_error(message: &str) -> ProcessExit {
    eprintln!("{}", message);
    ProcessExit::from(ExitCode::Error as u8)
}

fn main() -> ProcessExit {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "help" || args[0] == "--help" {
        println!("{}", usage());
        return ProcessExit::SUCCESS;
    }

    match args[0].as_str() {
        "describe" => {
            let tools = [FILES, DOWNLOAD, MEMORY, OCR, DESKTOP, BROWSER, ARCHIVE];
            let rendered: Vec<String> = tools
                .iter()
                .map(|tool| {
                    format!(
                        "{{\"name\":{},\"description\":{}}}",
                        json_string(tool.name),
                        json_string(tool.description)
                    )
                })
                .collect();
            println!(
                "{{\"name\":\"ai-tool\",\"version\":{},\"tools\":[{}]}}",
                json_string(VERSION),
                rendered.join(",")
            );
            ProcessExit::SUCCESS
        }
        "files" => files_command(&args[1..]),
        "download" => download_command(&args[1..]),
        "memory" => memory_command(&args[1..]),
        "ocr" => ocr_command(&args[1..]),
        "desktop" => desktop_command(&args[1..]),
        "browser" => browser_command(&args[1..]),
        "archive" => archive_command(&args[1..]),
        "dsh" => match dsh::run(&args[1..]) {
            Ok(value) => {
                println!("{value}");
                ProcessExit::SUCCESS
            }
            Err(error) => print_error(&format!("dsh failed: {error}")),
        },
        "proxy" => proxy_command(&args[1..]),
        "shell" => shell_command(&args[1..]),
        "update" => update_command(&args[1..]),
        "agent" => agent::run(&args[1..]),
        "tunnel" => agent::tunnel_run(&args[1..]),
        "serve" => serve_command(&args[1..]),
        other => {
            eprintln!("unknown tool: {other}");
            ProcessExit::from(ExitCode::Usage as u8)
        }
    }
}

fn desktop_command(args: &[String]) -> ProcessExit {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    match sub {
        "windows" => {
            let limit = arg_value(args, "--limit")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(100);
            let items = ai_tool_desktop::list_windows(limit);
            let rows: Vec<String> = items
                .iter()
                .map(|w| {
                    format!(
                        "{{\"title\":{},\"left\":{},\"top\":{},\"width\":{},\"height\":{}}}",
                        json_string(&w.title),
                        w.left,
                        w.top,
                        w.width,
                        w.height
                    )
                })
                .collect();
            println!(
                "{{\"ok\":true,\"tool\":\"desktop.windows\",\"count\":{},\"items\":[{}]}}",
                rows.len(),
                rows.join(",")
            );
            ProcessExit::SUCCESS
        }
        "click" => {
            let x = match arg_value(args, "--x").and_then(|v| v.parse::<i32>().ok()) {
                Some(v) => v,
                None => {
                    eprintln!("desktop click requires --x <n> --y <n>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let y = match arg_value(args, "--y").and_then(|v| v.parse::<i32>().ok()) {
                Some(v) => v,
                None => {
                    eprintln!("desktop click requires --x <n> --y <n>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let execute = args.iter().any(|v| v == "--yes");
            match ai_tool_desktop::click_at(x, y, execute) {
                Ok(()) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"desktop.click\",\"x\":{},\"y\":{},\"executed\":{}}}",
                        x, y, execute
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("desktop.click failed: {error}")),
            }
        }
        "screenshot" => {
            let window = match arg_value(args, "--window") {
                Some(v) => v,
                None => {
                    eprintln!("desktop screenshot requires --window <title> --out <path>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let out = match arg_value(args, "--out") {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("desktop screenshot requires --out <path>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match ai_tool_desktop::screenshot_window(&window, &out) {
                Ok(info) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"desktop.screenshot\",\"window\":{},\"path\":{},\"width\":{},\"height\":{}}}",
                        json_string(&window),
                        json_string(&info.path),
                        info.width,
                        info.height
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("desktop.screenshot failed: {error}")),
            }
        }
        "focus" => {
            let window = match arg_value(args, "--window") {
                Some(v) => v,
                None => {
                    eprintln!("desktop focus requires --window <title>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match ai_tool_desktop::focus_window(&window) {
                Ok(()) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"desktop.focus\",\"window\":{}}}",
                        json_string(&window)
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("desktop.focus failed: {error}")),
            }
        }
        "uia" => {
            let window = match arg_value(args, "--window") {
                Some(v) => v,
                None => {
                    eprintln!("desktop uia requires --window <title> [--limit N]");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let limit = arg_value(args, "--limit")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(100)
                .min(1000);
            match ai_tool_desktop::uia_window(&window, limit) {
                Ok(items) => {
                    let rows: Vec<String> = items
                        .iter()
                        .map(|i| {
                            format!(
                                "{{\"name\":{},\"classname\":{},\"control_type\":{},\"automation_id\":{},\"enabled\":{},\"left\":{},\"top\":{},\"width\":{},\"height\":{},\"depth\":{}}}",
                                json_string(&i.name),
                                json_string(&i.classname),
                                json_string(&i.control_type),
                                json_string(&i.automation_id),
                                i.enabled,
                                i.left,
                                i.top,
                                i.width,
                                i.height,
                                i.depth
                            )
                        })
                        .collect();
                    println!(
                        "{{\"ok\":true,\"tool\":\"desktop.uia\",\"window\":{},\"count\":{},\"items\":[{}]}}",
                        json_string(&window),
                        rows.len(),
                        rows.join(",")
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("desktop.uia failed: {error}")),
            }
        }
        "uia-click" => {
            let window = match arg_value(args, "--window") {
                Some(v) => v,
                None => {
                    eprintln!(
                        "desktop uia-click requires --window <title> --name <element> [--yes]"
                    );
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let name = match arg_value(args, "--name") {
                Some(v) => v,
                None => {
                    eprintln!("desktop uia-click requires --name <element>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let execute = args.iter().any(|v| v == "--yes");
            match ai_tool_desktop::uia_click(&window, &name, execute) {
                Ok(i) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"desktop.uia-click\",\"window\":{},\"name\":{},\"control_type\":{},\"automation_id\":{},\"executed\":{}}}",
                        json_string(&window),
                        json_string(&i.name),
                        json_string(&i.control_type),
                        json_string(&i.automation_id),
                        execute
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("desktop.uia-click failed: {error}")),
            }
        }
        _ => {
            eprintln!("desktop supports: windows [--limit N], click --x <n> --y <n> [--yes], screenshot --window <title> --out <path>, focus --window <title>, uia --window <title> [--limit N], uia-click --window <title> --name <element> [--yes]");
            ProcessExit::from(ExitCode::Usage as u8)
        }
    }
}

fn shell_command(args: &[String]) -> ProcessExit {
    let command = if let Some(pos) = args.iter().position(|v| v == "--") {
        args.get(pos + 1..).unwrap_or(&[]).to_vec()
    } else if let Some(cmd) = arg_value(args, "--cmd") {
        vec![cmd]
    } else {
        eprintln!("shell requires -- <command...> or --cmd <command>");
        return ProcessExit::from(ExitCode::Usage as u8);
    };
    if command.is_empty() {
        eprintln!("shell command is empty");
        return ProcessExit::from(ExitCode::Usage as u8);
    }
    let mut process = Command::new("cmd.exe");
    process.arg("/C").args(&command);
    hide_console(&mut process);
    let output = process.output();
    match output {
        Ok(out) => {
            let value = serde_json::json!({
                "ok": out.status.success(),
                "tool": "shell",
                "code": out.status.code().unwrap_or(-1),
                "stdout": String::from_utf8_lossy(&out.stdout),
                "stderr": String::from_utf8_lossy(&out.stderr)
            });
            println!("{value}");
            if out.status.success() {
                ProcessExit::SUCCESS
            } else {
                ProcessExit::from(ExitCode::Error as u8)
            }
        }
        Err(error) => print_error(&format!("shell failed: {error}")),
    }
}

fn update_command(args: &[String]) -> ProcessExit {
    let url = match arg_value(args, "--url") {
        Some(v) => v,
        None => {
            eprintln!("update requires --url <new-ai-tool.exe> --sha256 <hash>");
            return ProcessExit::from(ExitCode::Usage as u8);
        }
    };
    let sha = match arg_value(args, "--sha256") {
        Some(v) => v,
        None => {
            eprintln!("update requires --sha256 <hash> (refusing unverified update)");
            return ProcessExit::from(ExitCode::Usage as u8);
        }
    };
    let port = arg_value(args, "--port").unwrap_or_else(|| "8766".to_string());
    let allow_shell = args.iter().any(|v| v == "--allow-shell");
    let current = match env::current_exe() {
        Ok(v) => v,
        Err(error) => return print_error(&format!("current_exe: {error}")),
    };
    let target = match current.parent() {
        Some(v) => v.to_path_buf(),
        None => return print_error("cannot locate install directory"),
    };
    let setup = target.join("ai-tool-setup.exe");
    if !setup.exists() {
        return print_error("ai-tool-setup.exe is not installed; run setup once first");
    }
    let staging = target.join("update-staging");
    if let Err(error) = fs::create_dir_all(&staging) {
        return print_error(&format!("create staging: {error}"));
    }
    let new_exe = staging.join("ai-tool.exe");
    if let Err(error) = ai_tool_download::download(&url, &new_exe, Some(&sha)) {
        return print_error(&format!("download update: {error}"));
    }
    let staging_setup = staging.join("ai-tool-setup.exe");
    if let Err(error) = fs::copy(&setup, &staging_setup) {
        return print_error(&format!("stage setup: {error}"));
    }

    let spawn = |flags: Option<u32>| -> std::io::Result<std::process::Child> {
        let mut command = std::process::Command::new(&staging_setup);
        command
            .args([
                "install",
                "--yes",
                "--target-dir",
                &target.to_string_lossy(),
                "--port",
                &port,
                "--keep-token",
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        if allow_shell {
            command.arg("--allow-shell");
        }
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
            println!(
                "{{\"ok\":true,\"tool\":\"update\",\"staged\":{},\"setup_pid\":{},\"restart\":true}}",
                json_string(&new_exe.to_string_lossy()),
                child.id()
            );
            ProcessExit::SUCCESS
        }
        Err(error) => print_error(&format!("start update helper failed: {error}")),
    }
}

fn serve_command(args: &[String]) -> ProcessExit {
    let bind = arg_value(args, "--bind").unwrap_or_else(|| "127.0.0.1:8766".to_string());
    let token = match arg_value(args, "--token-file") {
        Some(path) => match fs::read_to_string(&path) {
            Ok(v) => v.trim().to_string(),
            Err(error) => {
                return print_error(&format!("read token-file failed: {error}"));
            }
        },
        None => env::var("AI_TOOL_TOKEN").unwrap_or_default(),
    };
    if token.len() < 16 {
        return print_error("serve requires --token-file or AI_TOOL_TOKEN (min 16 chars)");
    }
    let allow_shell = args.iter().any(|v| v == "--allow-shell");
    let persist_events = !args.iter().any(|v| v == "--no-event-file");
    let events = std::sync::Arc::new(std::sync::Mutex::new(std::collections::VecDeque::new()));
    let listener = match TcpListener::bind(&bind) {
        Ok(v) => v,
        Err(error) => return print_error(&format!("serve bind {bind} failed: {error}")),
    };
    println!(
        "{{\"ok\":true,\"tool\":\"serve\",\"bind\":{},\"allow_shell\":{},\"state\":\"listening\"}}",
        json_string(&bind),
        allow_shell
    );
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // One connection per thread: a long-running /run must never block
                // /health, /events or a second control request.
                let token = token.clone();
                let events = events.clone();
                std::thread::spawn(move || {
                    let mut stream = stream;
                    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(30)));
                    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(30)));
                    let response =
                        handle_http(&mut stream, &token, allow_shell, persist_events, &events);
                    let _ = write_http(&mut stream, &response);
                });
            }
            Err(_) => continue,
        }
    }
    ProcessExit::SUCCESS
}

struct HttpResponse {
    status: u16,
    body: String,
}

fn write_http(stream: &mut std::net::TcpStream, response: &HttpResponse) -> std::io::Result<()> {
    let reason = match response.status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        _ => "Error",
    };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        response.status,
        reason,
        response.body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(response.body.as_bytes())?;
    stream.flush()
}

fn handle_http(
    stream: &mut std::net::TcpStream,
    token: &str,
    allow_shell: bool,
    persist_events: bool,
    events: &std::sync::Arc<
        std::sync::Mutex<std::collections::VecDeque<ai_tool_events::CallEvent>>,
    >,
) -> HttpResponse {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    let header_end;
    loop {
        match stream.read(&mut buf) {
            Ok(0) => {
                return HttpResponse {
                    status: 400,
                    body: "{\"ok\":false,\"error\":\"empty request\"}".into(),
                }
            }
            Ok(n) => {
                raw.extend_from_slice(&buf[..n]);
                if let Some(pos) = find_bytes(&raw, b"\r\n\r\n") {
                    header_end = pos + 4;
                    break;
                }
                if raw.len() > 64 * 1024 {
                    return HttpResponse {
                        status: 400,
                        body: "{\"ok\":false,\"error\":\"headers too large\"}".into(),
                    };
                }
            }
            Err(_) => {
                return HttpResponse {
                    status: 400,
                    body: "{\"ok\":false,\"error\":\"read failed\"}".into(),
                }
            }
        }
    }
    let head = String::from_utf8_lossy(&raw[..header_end - 4]).to_string();
    let mut lines = head.split("\r\n");
    let request_line = lines.next().unwrap_or_default();
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or_default();
    let mut content_length = 0usize;
    let mut auth = String::new();
    for line in lines {
        let mut kv = line.splitn(2, ':');
        let k = kv.next().unwrap_or_default().trim().to_ascii_lowercase();
        let v = kv.next().unwrap_or_default().trim().to_string();
        if k == "content-length" {
            content_length = v.parse().unwrap_or(0);
        }
        if k == "authorization" {
            auth = v;
        }
    }
    if content_length > 1_048_576 {
        return HttpResponse {
            status: 400,
            body: "{\"ok\":false,\"error\":\"body too large\"}".into(),
        };
    }
    while raw.len() < header_end + content_length {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => raw.extend_from_slice(&buf[..n]),
            Err(_) => break,
        }
    }
    let body = &raw[header_end..std::cmp::min(raw.len(), header_end + content_length)];

    if method == "GET" && path == "/health" {
        return HttpResponse {
            status: 200,
            body: format!(
                "{{\"ok\":true,\"tool\":\"serve\",\"pid\":{}}}",
                std::process::id()
            ),
        };
    }
    if method == "GET" && path == "/events" {
        let list: Vec<_> = events
            .lock()
            .map(|queue| queue.iter().cloned().collect())
            .unwrap_or_default();
        return HttpResponse {
            status: 200,
            body: serde_json::json!({"ok": true, "events": list}).to_string(),
        };
    }
    if method != "POST" || path != "/run" {
        return HttpResponse {
            status: 404,
            body: "{\"ok\":false,\"error\":\"not found\"}".into(),
        };
    }
    if auth != format!("Bearer {token}") {
        return HttpResponse {
            status: 401,
            body: "{\"ok\":false,\"error\":\"unauthorized\"}".into(),
        };
    }
    let value: serde_json::Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(error) => {
            return HttpResponse {
                status: 400,
                body: format!("{{\"ok\":false,\"error\":\"invalid json: {error}\"}}"),
            };
        }
    };
    let args: Vec<String> = match value.get("args").and_then(|v| v.as_array()) {
        Some(array) => array
            .iter()
            .map(|v| v.as_str().unwrap_or_default().to_string())
            .collect(),
        None => {
            return HttpResponse {
                status: 400,
                body: "{\"ok\":false,\"error\":\"args must be an array of strings\"}".into(),
            };
        }
    };
    let started = std::time::Instant::now();
    if !serve_allowed(&args, allow_shell) {
        record_event(events, persist_events, &args, started, 2, false, "denied");
        return HttpResponse {
            status: 400,
            body: "{\"ok\":false,\"error\":\"command not allowed\"}".into(),
        };
    }
    let exe = match env::current_exe() {
        Ok(v) => v,
        Err(error) => {
            record_event(
                events,
                persist_events,
                &args,
                started,
                1,
                false,
                "current_exe",
            );
            return HttpResponse {
                status: 500,
                body: format!("{{\"ok\":false,\"error\":\"current_exe: {error}\"}}"),
            };
        }
    };
    let mut child = Command::new(exe);
    child.args(&args);
    hide_console(&mut child);
    match child.output() {
        Ok(out) => {
            let code = out.status.code().unwrap_or(-1);
            record_event(
                events,
                persist_events,
                &args,
                started,
                code,
                out.status.success(),
                if out.status.success() {
                    ""
                } else {
                    "child_failed"
                },
            );
            let response = serde_json::json!({
                "ok": out.status.success(),
                "code": code,
                "stdout": String::from_utf8_lossy(&out.stdout),
                "stderr": String::from_utf8_lossy(&out.stderr),
            });
            HttpResponse {
                status: 200,
                body: response.to_string(),
            }
        }
        Err(error) => {
            record_event(
                events,
                persist_events,
                &args,
                started,
                1,
                false,
                "spawn_failed",
            );
            HttpResponse {
                status: 500,
                body: format!("{{\"ok\":false,\"error\":\"run: {error}\"}}"),
            }
        }
    }
}

fn record_event(
    events: &std::sync::Arc<
        std::sync::Mutex<std::collections::VecDeque<ai_tool_events::CallEvent>>,
    >,
    persist_events: bool,
    args: &[String],
    started: std::time::Instant,
    code: i32,
    ok: bool,
    error_class: &str,
) {
    let event = ai_tool_events::CallEvent {
        ts: ai_tool_events::now(),
        tool: args.first().cloned().unwrap_or_else(|| "unknown".into()),
        args: args_preview(args),
        duration_ms: started.elapsed().as_millis().min(u64::MAX as u128) as u64,
        code,
        ok,
        error_class: error_class.to_string(),
    };
    if let Ok(mut queue) = events.lock() {
        queue.push_back(event.clone());
        while queue.len() > 2000 {
            queue.pop_front();
        }
    }
    if persist_events {
        let _ = ai_tool_events::record(&event);
    }
}

fn args_preview(args: &[String]) -> String {
    let mut out = Vec::new();
    let mut hide_next = false;
    for arg in args {
        if hide_next {
            out.push("<redacted>".to_string());
            hide_next = false;
            continue;
        }
        let lower = arg.to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "--token" | "--password" | "--secret" | "--key"
        ) {
            out.push(arg.clone());
            hide_next = true;
            continue;
        }
        if lower.starts_with("--token=")
            || lower.starts_with("--password=")
            || lower.starts_with("--secret=")
            || lower.starts_with("--key=")
        {
            let name = arg.split('=').next().unwrap_or("--secret");
            out.push(format!("{name}=<redacted>"));
            continue;
        }
        out.push(arg.clone());
    }
    let text = out.join(" ");
    if text.chars().count() > 180 {
        format!("{}…", text.chars().take(180).collect::<String>())
    } else {
        text
    }
}

fn serve_allowed(args: &[String], allow_shell: bool) -> bool {
    let Some(first) = args.first().map(String::as_str) else {
        return false;
    };
    if args.len() > 128 {
        return false;
    }
    if first == "shell" {
        return allow_shell;
    }
    matches!(
        first,
        "describe"
            | "files"
            | "download"
            | "memory"
            | "ocr"
            | "desktop"
            | "browser"
            | "dsh"
            | "update"
            | "proxy"
            | "archive"
    )
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn proxy_command(args: &[String]) -> ProcessExit {
    let sub = args.first().map(String::as_str).unwrap_or("status");
    match sub {
        "status" => match proxy::status() {
            Ok(value) => {
                println!("{value}");
                ProcessExit::SUCCESS
            }
            Err(error) => print_error(&format!("proxy.status failed: {error}")),
        },
        _ => {
            eprintln!("proxy supports: status");
            ProcessExit::from(ExitCode::Usage as u8)
        }
    }
}

fn archive_command(args: &[String]) -> ProcessExit {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    match sub {
        "zip" => {
            let root = match arg_value(args, "--root") {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("archive zip requires --root <dir> --out <zip>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let out = match arg_value(args, "--out") {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("archive zip requires --out <zip>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match ai_tool_archive::zip_dir(&root, &out) {
                Ok(report) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"archive.zip\",\"path\":{},\"files\":{},\"bytes\":{}}}",
                        json_string(&ai_tool_files::normalize(&report.path)),
                        report.files,
                        report.bytes
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("archive.zip failed: {error}")),
            }
        }
        "unzip" => {
            let zip = match arg_value(args, "--zip") {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("archive unzip requires --zip <zip> --out <dir>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let out = match arg_value(args, "--out") {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("archive unzip requires --out <dir>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match ai_tool_archive::unzip(&zip, &out) {
                Ok(report) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"archive.unzip\",\"path\":{},\"files\":{},\"bytes\":{}}}",
                        json_string(&ai_tool_files::normalize(&report.path)),
                        report.files,
                        report.bytes
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("archive.unzip failed: {error}")),
            }
        }
        _ => {
            eprintln!(
                "archive supports: zip --root <dir> --out <zip>, unzip --zip <zip> --out <dir>"
            );
            ProcessExit::from(ExitCode::Usage as u8)
        }
    }
}

fn browser_command(args: &[String]) -> ProcessExit {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    let port = match arg_value(args, "--port").and_then(|v| v.parse::<u16>().ok()) {
        Some(v) => v,
        None => {
            eprintln!("browser requires --port <cdp-port>");
            return ProcessExit::from(ExitCode::Usage as u8);
        }
    };
    match sub {
        "tabs" => match ai_tool_browser::tabs(port) {
            Ok(tabs) => {
                let rows: Vec<String> = tabs
                    .iter()
                    .map(|t| {
                        format!(
                            "{{\"id\":{},\"title\":{},\"url\":{},\"ws\":{}}}",
                            json_string(&t.id),
                            json_string(&t.title),
                            json_string(&t.url),
                            json_string(&t.ws)
                        )
                    })
                    .collect();
                println!(
                    "{{\"ok\":true,\"tool\":\"browser.tabs\",\"port\":{},\"count\":{},\"items\":[{}]}}",
                    port,
                    rows.len(),
                    rows.join(",")
                );
                ProcessExit::SUCCESS
            }
            Err(error) => print_error(&format!("browser.tabs failed: {error}")),
        },
        "open" => {
            let url = match arg_value(args, "--url") {
                Some(v) => v,
                None => {
                    eprintln!("browser open requires --url <url>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match ai_tool_browser::open(port, &url) {
                Ok(t) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"browser.open\",\"port\":{},\"id\":{},\"title\":{},\"url\":{}}}",
                        port,
                        json_string(&t.id),
                        json_string(&t.title),
                        json_string(&t.url)
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("browser.open failed: {error}")),
            }
        }
        "navigate" => {
            let tab = match arg_value(args, "--tab") {
                Some(v) => v,
                None => {
                    eprintln!("browser navigate requires --tab <id> --url <url>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let url = match arg_value(args, "--url") {
                Some(v) => v,
                None => {
                    eprintln!("browser navigate requires --url <url>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match ai_tool_browser::navigate(port, &tab, &url) {
                Ok(frame) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"browser.navigate\",\"port\":{},\"tab\":{},\"url\":{},\"frame\":{}}}",
                        port,
                        json_string(&tab),
                        json_string(&url),
                        json_string(&frame)
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("browser.navigate failed: {error}")),
            }
        }
        "screenshot" => {
            let tab = match arg_value(args, "--tab") {
                Some(v) => v,
                None => {
                    eprintln!("browser screenshot requires --tab <id> --out <path>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let out = match arg_value(args, "--out") {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("browser screenshot requires --out <path>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match ai_tool_browser::screenshot(port, &tab, &out) {
                Ok(bytes) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"browser.screenshot\",\"port\":{},\"tab\":{},\"path\":{},\"bytes\":{}}}",
                        port,
                        json_string(&tab),
                        json_string(&ai_tool_files::normalize(&out)),
                        bytes
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("browser.screenshot failed: {error}")),
            }
        }
        "click" => {
            let tab = match arg_value(args, "--tab") {
                Some(v) => v,
                None => {
                    eprintln!("browser click requires --tab <id> --x <n> --y <n> [--yes]");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let x = arg_value(args, "--x").and_then(|v| v.parse::<f64>().ok());
            let y = arg_value(args, "--y").and_then(|v| v.parse::<f64>().ok());
            let (x, y) = match (x, y) {
                (Some(x), Some(y)) => (x, y),
                _ => {
                    eprintln!("browser click requires --x <n> --y <n>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let execute = args.iter().any(|v| v == "--yes");
            match ai_tool_browser::click(port, &tab, x, y, execute) {
                Ok(()) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"browser.click\",\"port\":{},\"tab\":{},\"x\":{},\"y\":{},\"executed\":{}}}",
                        port,
                        json_string(&tab),
                        x,
                        y,
                        execute
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("browser.click failed: {error}")),
            }
        }
        _ => {
            eprintln!("browser supports: tabs, open, navigate, screenshot, click");
            ProcessExit::from(ExitCode::Usage as u8)
        }
    }
}

fn ocr_command(args: &[String]) -> ProcessExit {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    if sub != "read" {
        eprintln!("ocr supports: read --window <title> | read --image <path>");
        return ProcessExit::from(ExitCode::Usage as u8);
    }
    let image = arg_value(args, "--image");
    let result = if let Some(path) = image {
        ai_tool_ocr::read_image(&path).map(|items| (format!("image:{path}"), items))
    } else {
        match arg_value(args, "--window") {
            Some(window) => {
                let endpoint = arg_value(args, "--endpoint")
                    .unwrap_or_else(|| "http://127.0.0.1:8765".to_string());
                let full = args.iter().any(|v| v == "--full");
                ai_tool_ocr::read_window(&endpoint, &window, full).map(|items| (window, items))
            }
            None => {
                eprintln!("ocr read requires --window <title> or --image <path>");
                return ProcessExit::from(ExitCode::Usage as u8);
            }
        }
    };
    match result {
        Ok((source, items)) => {
            let rows: Vec<String> = items
                .iter()
                .map(|i| {
                    format!(
                        "{{\"text\":{},\"x\":{},\"y\":{}}}",
                        json_string(&i.text),
                        i.x,
                        i.y
                    )
                })
                .collect();
            println!(
                "{{\"ok\":true,\"tool\":\"ocr.read\",\"source\":{},\"count\":{},\"items\":[{}]}}",
                json_string(&source),
                rows.len(),
                rows.join(",")
            );
            ProcessExit::SUCCESS
        }
        Err(error) => print_error(&format!("ocr.read failed: {error}")),
    }
}

fn default_db() -> PathBuf {
    let home = env::var("USERPROFILE")
        .or_else(|_| env::var("HOME"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".ai-tool").join("memory.db")
}

fn memory_json(record: &ai_tool_memory::MemoryRecord) -> String {
    let tags: Vec<String> = record.tags.iter().map(|t| json_string(t)).collect();
    format!(
        "{{\"id\":{},\"title\":{},\"text\":{},\"kind\":{},\"scope\":{},\"tags\":[{}],\"status\":{},\"created_at\":{},\"updated_at\":{}}}",
        json_string(&record.id),
        json_string(&record.title),
        json_string(&record.text),
        json_string(&record.kind),
        json_string(&record.scope),
        tags.join(","),
        json_string(&record.status),
        record.created_at,
        record.updated_at
    )
}

fn memory_command(args: &[String]) -> ProcessExit {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    let db = arg_value(args, "--db")
        .map(PathBuf::from)
        .unwrap_or_else(default_db);
    let store = match ai_tool_memory::Store::open(&db) {
        Ok(v) => v,
        Err(error) => return print_error(&format!("memory db failed: {error}")),
    };

    match sub {
        "add" => {
            let title = arg_value(args, "--title").unwrap_or_default();
            let text = match arg_value(args, "--text-file") {
                Some(path) => match fs::read_to_string(&path) {
                    Ok(v) => v,
                    Err(error) => return print_error(&format!("read text-file failed: {error}")),
                },
                None => match arg_value(args, "--text") {
                    Some(v) => v,
                    None => {
                        eprintln!("memory add requires --text or --text-file");
                        return ProcessExit::from(ExitCode::Usage as u8);
                    }
                },
            };
            let kind = arg_value(args, "--kind").unwrap_or_else(|| "memo".to_string());
            let scope = arg_value(args, "--scope").unwrap_or_else(|| "global".to_string());
            let mut tags: Vec<String> = arg_value(args, "--tags")
                .unwrap_or_default()
                .split(',')
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .collect();
            if let Some(aud) = arg_value(args, "--aud") {
                let tag = format!("aud:{}", aud);
                if !tags.iter().any(|v| v == &tag) {
                    tags.push(tag);
                }
            }
            match store.add(&title, &text, &kind, &scope, &tags) {
                Ok(record) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"memory.add\",\"record\":{}}}",
                        memory_json(&record)
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("memory.add failed: {error}")),
            }
        }
        "search" => {
            let query = match arg_value(args, "--query") {
                Some(v) => v,
                None => {
                    eprintln!("memory search requires --query");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let aud = arg_value(args, "--aud");
            let limit = arg_value(args, "--limit")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(50);
            match store.search(&query, aud.as_deref(), limit) {
                Ok(records) => {
                    let items: Vec<String> = records.iter().map(memory_json).collect();
                    println!(
                        "{{\"ok\":true,\"tool\":\"memory.search\",\"count\":{},\"items\":[{}]}}",
                        items.len(),
                        items.join(",")
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("memory.search failed: {error}")),
            }
        }
        "list" => {
            let limit = arg_value(args, "--limit")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(50);
            let include_archived = args.iter().any(|v| v == "--include-archived");
            match store.list(limit, include_archived) {
                Ok(records) => {
                    let items: Vec<String> = records.iter().map(memory_json).collect();
                    println!(
                        "{{\"ok\":true,\"tool\":\"memory.list\",\"count\":{},\"items\":[{}]}}",
                        items.len(),
                        items.join(",")
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("memory.list failed: {error}")),
            }
        }
        "archive" => {
            let id = match args.get(1) {
                Some(v) => v,
                None => {
                    eprintln!("memory archive requires <id>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match store.archive(id) {
                Ok(()) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"memory.archive\",\"id\":{}}}",
                        json_string(id)
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("memory.archive failed: {error}")),
            }
        }
        _ => {
            eprintln!("memory supports: add, search, list, archive");
            ProcessExit::from(ExitCode::Usage as u8)
        }
    }
}

fn download_command(args: &[String]) -> ProcessExit {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    match sub {
        "start" => {
            let url = match args.get(1) {
                Some(v) => v,
                None => {
                    eprintln!("download start requires <url> --out <path>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let out = match arg_value(args, "--out") {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("download start requires --out <path>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let expected = arg_value(args, "--sha256");
            match ai_tool_download::download(url, &out, expected.as_deref()) {
                Ok(report) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"download.start\",\"path\":{},\"bytes\":{},\"sha256\":{}}}",
                        json_string(&ai_tool_files::normalize(&report.path)),
                        report.bytes,
                        json_string(&report.sha256)
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("download.start failed: {error}")),
            }
        }
        "hash" => {
            let path = match args.get(1) {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("download hash requires <path>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match ai_tool_download::sha256_file(&path) {
                Ok(hash) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"download.hash\",\"path\":{},\"algorithm\":\"sha256\",\"value\":{}}}",
                        json_string(&ai_tool_files::normalize(&path)),
                        json_string(&hash)
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("download.hash failed: {error}")),
            }
        }
        _ => {
            eprintln!("download supports: start, hash");
            ProcessExit::from(ExitCode::Usage as u8)
        }
    }
}

fn files_command(args: &[String]) -> ProcessExit {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    match sub {
        "find" => {
            let root = match arg_value(args, "--root") {
                Some(v) => v,
                None => {
                    eprintln!("files find requires --root <dir>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let needle = arg_value(args, "--name").unwrap_or_default();
            let limit = arg_value(args, "--limit")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(200)
                .min(10_000);
            match ai_tool_files::find(&PathBuf::from(&root), &needle, limit) {
                Ok(paths) => {
                    let items: Vec<String> = paths
                        .iter()
                        .map(|p| format!("\"{}\"", ai_tool_files::normalize(p)))
                        .collect();
                    println!(
                        "{{\"ok\":true,\"tool\":\"files.find\",\"count\":{},\"items\":[{}]}}",
                        items.len(),
                        items.join(",")
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("files.find failed: {error}")),
            }
        }
        "stat" => {
            let path = match args.get(1) {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("files stat requires <path>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match fs::metadata(&path) {
                Ok(meta) => {
                    let modified = meta.modified().ok().and_then(|t| {
                        t.duration_since(std::time::UNIX_EPOCH)
                            .ok()
                            .map(|d| ai_tool_files::iso_utc(d.as_secs()))
                    });
                    println!(
                        "{{\"ok\":true,\"tool\":\"files.stat\",\"path\":{},\"size\":{},\"is_dir\":{},\"modified\":{}}}",
                        json_string(&ai_tool_files::normalize(&path)),
                        meta.len(),
                        meta.is_dir(),
                        modified
                            .as_deref()
                            .map(json_string)
                            .unwrap_or_else(|| "null".to_string())
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("files.stat failed: {error}")),
            }
        }
        "fingerprint" => {
            let path = match args.get(1) {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("files fingerprint requires <path>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            match ai_tool_files::fingerprint(&path) {
                Ok(hash) => {
                    println!(
                        "{{\"ok\":true,\"tool\":\"files.fingerprint\",\"path\":{},\"algorithm\":\"fnv1a64\",\"value\":\"{:016x}\"}}",
                        json_string(&ai_tool_files::normalize(&path)),
                        hash
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("files.fingerprint failed: {error}")),
            }
        }
        "search" => {
            let root = match arg_value(args, "--root") {
                Some(v) => PathBuf::from(v),
                None => {
                    eprintln!("files search requires --root <dir> --text <substring>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let needle = match arg_value(args, "--text") {
                Some(v) => v,
                None => {
                    eprintln!("files search requires --text <substring>");
                    return ProcessExit::from(ExitCode::Usage as u8);
                }
            };
            let limit = arg_value(args, "--limit")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(100)
                .min(1000);
            match ai_tool_files::search_text(&root, &needle, limit) {
                Ok(hits) => {
                    let items: Vec<String> = hits
                        .iter()
                        .map(|h| {
                            format!(
                                "{{\"path\":{},\"line\":{},\"text\":{}}}",
                                json_string(&ai_tool_files::normalize(&h.path)),
                                h.line,
                                json_string(&h.text)
                            )
                        })
                        .collect();
                    println!(
                        "{{\"ok\":true,\"tool\":\"files.search\",\"count\":{},\"items\":[{}]}}",
                        items.len(),
                        items.join(",")
                    );
                    ProcessExit::SUCCESS
                }
                Err(error) => print_error(&format!("files.search failed: {error}")),
            }
        }
        _ => {
            eprintln!("files supports: find, stat, fingerprint, search");
            ProcessExit::from(ExitCode::Usage as u8)
        }
    }
}
