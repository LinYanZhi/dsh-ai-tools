use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode as ProcessExit;

use ai_tool_core::{json_string, usage, ExitCode, FILES, VERSION};
use ai_tool_files;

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
                "{{\"name\":\"ai-tool\",\"version\":{},\"tools\":[{{\"name\":{},\"description\":{}}}]}}",
                json_string(VERSION),
                json_string(FILES.name),
                json_string(FILES.description)
            );
            ProcessExit::SUCCESS
        }
        "files" => files_command(&args[1..]),
        other => {
            eprintln!("unknown tool: {other}");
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
        _ => {
            eprintln!("files supports: find, stat, fingerprint");
            ProcessExit::from(ExitCode::Usage as u8)
        }
    }
}
