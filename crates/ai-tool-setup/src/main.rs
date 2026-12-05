//! ai-tool-setup: one-time, visible, admin bootstrap skeleton.
//! This binary deliberately does not install or persist anything yet.
//! It only reports the plan and preflight facts so the installer can be reviewed.

use std::process::ExitCode;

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

#[cfg(windows)]
fn is_admin() -> bool {
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}

#[cfg(not(windows))]
fn is_admin() -> bool {
    false
}

fn preflight() {
    let exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let program_files = std::env::var("ProgramFiles").unwrap_or_default();
    println!(
        "{{\"ok\":true,\"tool\":\"setup.preflight\",\"os\":{},\"arch\":{},\"admin\":{},\"current_exe\":{},\"program_files\":{},\"requires\":[\"uac\",\"signed-or-pinned\",\"tls-enrollment\",\"uninstall\"]}}",
        jstr(std::env::consts::OS),
        jstr(std::env::consts::ARCH),
        is_admin(),
        jstr(&exe),
        jstr(&program_files)
    );
}

fn plan() {
    println!(
        "{{\"ok\":true,\"tool\":\"setup.plan\",\"binary\":\"ai-tool-setup.exe\",\"mode\":\"visible-admin-bootstrap\",\"steps\":[\
{{\"id\":\"preflight\",\"title\":\"check OS/arch/admin/disk/network\"}},\
{{\"id\":\"uac\",\"title\":\"request elevation once\"}},\
{{\"id\":\"fetch\",\"title\":\"download manifest and verify SHA-256\"}},\
{{\"id\":\"install\",\"title\":\"install ai-tool.exe and config\"}},\
{{\"id\":\"register\",\"title\":\"register service or scheduled task\"}},\
{{\"id\":\"enroll\",\"title\":\"enroll with relay using one-time token\"}},\
{{\"id\":\"selfcheck\",\"title\":\"self-check and report\"}},\
{{\"id\":\"uninstall\",\"title\":\"write uninstall entry\"}}],\
\"forbidden\":[\"hidden persistence\",\"av evasion\",\"credential theft\",\"unrestricted remote shell\"],\
\"status\":\"skeleton\"}}"
    );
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
        Some("install") => {
            eprintln!("install is not implemented yet; run `ai-tool-setup plan` and `preflight` first");
            ExitCode::from(2)
        }
        _ => {
            println!("ai-tool-setup 0.1.0");
            println!("usage: ai-tool-setup plan | preflight");
            println!("install: not implemented (requires signed manifest + relay)");
            ExitCode::SUCCESS
        }
    }
}
