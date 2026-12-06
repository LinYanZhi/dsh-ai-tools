//! Shared contracts for ai-tool: tool metadata, JSON escaping, exit codes.
//! Keep this crate dependency-free so the CLI can build anywhere.

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitCode {
    Ok = 0,
    Usage = 2,
    NotFound = 3,
    Error = 1,
}

#[derive(Debug, Clone, Copy)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
}

pub const FILES: ToolSpec = ToolSpec {
    name: "files",
    description: "Find, stat and fingerprint local files.",
};

pub const DOWNLOAD: ToolSpec = ToolSpec {
    name: "download",
    description: "Download a URL atomically and verify SHA-256.",
};

pub const MEMORY: ToolSpec = ToolSpec {
    name: "memory",
    description: "Local SQLite memory with tags, search, list and archive.",
};

pub const OCR: ToolSpec = ToolSpec {
    name: "ocr",
    description: "Read text from a window or image (native Windows OCR for images).",
};

pub const DESKTOP: ToolSpec = ToolSpec {
    name: "desktop",
    description: "Native Windows windows, focus, screenshot, UIA snapshot/click and guarded click.",
};

pub const BROWSER: ToolSpec = ToolSpec {
    name: "browser",
    description: "CDP tabs, open, navigate, screenshot and guarded click.",
};

pub const ARCHIVE: ToolSpec = ToolSpec {
    name: "archive",
    description: "ZIP create and safe extract.",
};

pub fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn json_string(input: &str) -> String {
    format!("\"{}\"", json_escape(input))
}

pub fn usage() -> &'static str {
    "ai-tool 0.1.0\n\
     \n\
     Usage:\n\
       ai-tool describe\n\
       ai-tool files find --root <dir> --name <substring> [--limit N]\n\
       ai-tool files stat <path>\n\
       ai-tool files fingerprint <path>\n\
       ai-tool files search --root <dir> --text <substring> [--limit N]\n\
       ai-tool download start <url> --out <path> [--sha256 <hex>]\n\
       ai-tool download hash <path>\n\
       ai-tool memory add --title <title> --text-file <path> [--kind memo] [--scope global] [--tags a,b] [--db <path>]\n\
       ai-tool memory search --query <text> [--aud personal] [--limit N] [--db <path>]\n\
       ai-tool memory list [--limit N] [--include-archived] [--db <path>]\n\
       ai-tool memory archive <id> [--db <path>]\n\
       ai-tool ocr read --window <title> [--endpoint <url>] [--full]\n\
       ai-tool ocr read --image <path>\n\
       ai-tool desktop windows [--limit N]\n\
       ai-tool desktop click --x <n> --y <n> [--yes]\n\
       ai-tool desktop screenshot --window <title> --out <path>\n\
       ai-tool desktop focus --window <title>\n\
       ai-tool desktop uia --window <title> [--limit N]\n\
       ai-tool desktop uia-click --window <title> --name <element> [--yes]\n\
       ai-tool browser tabs --port <n>\n\
       ai-tool browser open --port <n> --url <url>\n\
       ai-tool browser navigate --port <n> --tab <id> --url <url>\n\
       ai-tool browser screenshot --port <n> --tab <id> --out <path>\n\
       ai-tool browser click --port <n> --tab <id> --x <n> --y <n> [--yes]\n\
       ai-tool dsh list [--home dsh0] [--web-port 3080]\n\
       ai-tool dsh rename --session <id> --title <text> [--home dsh0] [--yes]\n\
       ai-tool proxy status\n\
       ai-tool archive zip --root <dir> --out <zip>\n\
       ai-tool archive unzip --zip <zip> --out <dir>\n\
       ai-tool shell -- <command...> | --cmd <command>\n\
       ai-tool update --url <new-ai-tool.exe> --sha256 <hash> [--port 8766] [--allow-shell]\n\
       ai-tool serve --bind 127.0.0.1:8766 --token-file <path> [--allow-shell]\n\
       ai-tool agent up [--allow-shell] [--no-tunnel]\n\
       ai-tool agent down | restart | status\n\
       ai-tool agent autostart on|off|status\n\
     \n\
     All output is JSON. Errors go to stderr and use non-zero exit codes."
}
