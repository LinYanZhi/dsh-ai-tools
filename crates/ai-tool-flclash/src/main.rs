//! ai-tool-flclash: specialized FlClash read-only adapter.
//! Kept out of the generic ai-tool binary so only FlClash machines need it.

mod flclash;
mod proxy;

use std::process::ExitCode;

fn arg<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    args.iter()
        .position(|v| v == key)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("status");
    let result = match cmd {
        "status" => flclash::status(),
        "subscriptions" => flclash::subscriptions(),
        "nodes" => {
            let limit = arg(&args, "--limit")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(100)
                .min(2000);
            flclash::nodes(limit)
        }
        _ => {
            eprintln!("ai-tool-flclash supports: status | subscriptions | nodes [--limit N]");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("ai-tool-flclash failed: {error}");
            ExitCode::from(1)
        }
    }
}
