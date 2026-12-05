use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode as ProcessExit;

use ai_tool_core::{json_string, usage, ExitCode, BROWSER, DESKTOP, DOWNLOAD, FILES, MEMORY, OCR, VERSION};
use ai_tool_browser;
use ai_tool_desktop;
use ai_tool_download;
use ai_tool_files;
use ai_tool_memory;
use ai_tool_ocr;

fn arg_value(args: &[String], key: &str) -> Option<String> {
    args.iter()
        .position(|a| a == key)
        .and_then(|i| args.get(i + 1))
        .cloned()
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
            println!(
                "{{\"name\":\"ai-tool\",\"version\":{},\"tools\":[{{\"name\":{},\"description\":{}}},{{\"name\":{},\"description\":{}}},{{\"name\":{},\"description\":{}}},{{\"name\":{},\"description\":{}}},{{\"name\":{},\"description\":{}}},{{\"name\":{},\"description\":{}}}]}}",
                json_string(VERSION),
                json_string(FILES.name),
                json_string(FILES.description),
                json_string(DOWNLOAD.name),
                json_string(DOWNLOAD.description),
                json_string(MEMORY.name),
                json_string(MEMORY.description),
                json_string(OCR.name),
                json_string(OCR.description),
                json_string(DESKTOP.name),
                json_string(DESKTOP.description),
                json_string(BROWSER.name),
                json_string(BROWSER.description)
            );
            ProcessExit::SUCCESS
        }
        "files" => files_command(&args[1..]),
        "download" => download_command(&args[1..]),
        "memory" => memory_command(&args[1..]),
        "ocr" => ocr_command(&args[1..]),
        "desktop" => desktop_command(&args[1..]),
        "browser" => browser_command(&args[1..]),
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
                    eprintln!("desktop uia-click requires --window <title> --name <element> [--yes]");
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
                ai_tool_ocr::read_window(&endpoint, &window, full)
                    .map(|items| (window, items))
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
                    println!("{{\"ok\":true,\"tool\":\"memory.add\",\"record\":{}}}", memory_json(&record));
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
                    println!("{{\"ok\":true,\"tool\":\"memory.archive\",\"id\":{}}}", json_string(id));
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
