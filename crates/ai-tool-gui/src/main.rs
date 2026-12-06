#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::*;
use gpui_kit::assets::IconName as AssetIcon;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Icon, IconName, Sizable};
use gpui_kit::*;

const SERVE_BIND: &str = "0.0.0.0:8766";
const TAB_W: f32 = 96.0;
const FIREWALL_RULE: &str = "ai-tool serve";

fn app_dir() -> PathBuf {
    let base = std::env::var("APPDATA")
        .ok()
        .map(PathBuf::from)
        .or_else(|| std::env::var("USERPROFILE").ok().map(PathBuf::from))
        .unwrap_or_else(std::env::temp_dir);
    base.join("ai-tool")
}

fn token_path() -> PathBuf {
    app_dir().join("serve.token")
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

fn load_or_create_token() -> String {
    let path = token_path();
    if let Ok(text) = std::fs::read_to_string(&path) {
        let token = text.trim().to_string();
        if token.len() >= 16 {
            return token;
        }
    }
    let token = random_token();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, &token);
    token
}

fn health_ok(addr: &str) -> bool {
    ureq::get(&format!("http://{addr}/health"))
        .timeout(Duration::from_millis(400))
        .call()
        .is_ok()
}

fn find_cli() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let sibling = exe.parent()?.join("ai-tool.exe");
    if sibling.is_file() {
        return Some(sibling);
    }
    for dev in [
        r"C:\Users\Administrator\Code\dsh-ai-tools\target\debug\ai-tool.exe",
        r"C:\Users\Administrator\Code\dsh-ai-tools\target\release\ai-tool.exe",
    ] {
        let path = PathBuf::from(dev);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn spawn_serve(allow_shell: bool) -> Option<Child> {
    let cli = find_cli()?;
    let mut cmd = Command::new(cli);
    cmd.args(["serve", "--bind", SERVE_BIND, "--token-file"])
        .arg(token_path());
    if allow_shell {
        cmd.arg("--allow-shell");
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.spawn().ok()
}

fn firewall_allowed() -> bool {
    let rule = format!("name={FIREWALL_RULE}");
    let mut cmd = Command::new("netsh");
    cmd.args([
        "advfirewall",
        "firewall",
        "show",
        "rule",
        rule.as_str(),
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    match cmd.output() {
        Ok(out) => {
            out.status.success() && String::from_utf8_lossy(&out.stdout).contains(FIREWALL_RULE)
        }
        Err(_) => false,
    }
}

fn add_firewall_rule() {
    let rule = format!("name={FIREWALL_RULE}");
    let mut cmd = Command::new("netsh");
    cmd.args([
        "advfirewall",
        "firewall",
        "add",
        "rule",
        rule.as_str(),
        "dir=in",
        "action=allow",
        "protocol=TCP",
        "localport=8766",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let _ = cmd.status();
}

fn relaunch_elevated() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let script = format!(
        "Start-Process -FilePath '{}' -ArgumentList '--fix-firewall' -Verb RunAs",
        exe.display()
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let _ = cmd.spawn();
}

#[derive(Clone, Copy)]
struct Palette {
    bg: u32,
    panel: u32,
    header: u32,
    inspector: u32,
    ink: u32,
    muted: u32,
    dim: u32,
    accent: u32,
    green: u32,
    amber: u32,
    coral: u32,
    stroke: u32,
    stroke_soft: u32,
    hover: u32,
    code: u32,
    pin_bg: u32,
}

const DARK_PALETTE: Palette = Palette {
    bg: 0x202020B4,
    panel: 0x262626D0,
    header: 0x1c1c1cC8,
    inspector: 0x232323C8,
    ink: 0xf1f2f6,
    muted: 0xa9adbb,
    dim: 0x6f7384,
    accent: 0x4cc2ff,
    green: 0x4fd18b,
    amber: 0xf4b446,
    coral: 0xff6a5c,
    stroke: 0x343434,
    stroke_soft: 0x2c2c2c,
    hover: 0x2b2b2b,
    code: 0x1b1b1b,
    pin_bg: 0x2d3a44,
};

const LIGHT_PALETTE: Palette = Palette {
    bg: 0xf2f4f7F0,
    panel: 0xffffffF2,
    header: 0xe9ecf1F2,
    inspector: 0xf6f8fbF2,
    ink: 0x1b1d22,
    muted: 0x535a66,
    dim: 0x8a919c,
    accent: 0x0a84c8,
    green: 0x1f8a4c,
    amber: 0xa86500,
    coral: 0xc62828,
    stroke: 0xd6dae1,
    stroke_soft: 0xe4e7ec,
    hover: 0xeceff4,
    code: 0xf3f5f8,
    pin_bg: 0xdce9f3,
};

static LIGHT_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn set_light(light: bool) {
    LIGHT_MODE.store(light, std::sync::atomic::Ordering::Relaxed);
}

fn p() -> Palette {
    if LIGHT_MODE.load(std::sync::atomic::Ordering::Relaxed) {
        LIGHT_PALETTE
    } else {
        DARK_PALETTE
    }
}

const BG: u32 = 0x202020;
const BG_T: u32 = 0x202020B4;
const HEADER_T: u32 = 0x1c1c1cC8;
const PANEL_T: u32 = 0x262626D0;
const PANEL: u32 = 0x262626;
const HEADER: u32 = 0x1c1c1c;
const INK: u32 = 0xf1f2f6;
const MUTED: u32 = 0xa9adbb;
const DIM: u32 = 0x6f7384;
const ACCENT: u32 = 0x4cc2ff;
const GREEN: u32 = 0x4fd18b;
const AMBER: u32 = 0xf4b446;
const CORAL: u32 = 0xff6a5c;

#[derive(Clone)]
struct Call {
    ts: String,
    tool: String,
    args: String,
    ok: bool,
    code: i32,
    ms: u64,
    error: String,
}

#[derive(Clone, Copy)]
struct Feature {
    name: &'static str,
    title: &'static str,
    kind: &'static str,
    sub: &'static str,
    desc: &'static str,
    example: &'static str,
}

const FEATURES: &[Feature] = &[
    Feature {
        name: "files",
        title: "文件与目录",
        kind: "read",
        sub: "find --root <dir> --name <s> · stat <path> · fingerprint <path> · search --root <dir> --text <s>",
        desc: "查找文件、读取详情、计算指纹、按内容搜索文本。",
        example: "ai-tool files find --root C:\\workspace --name .md",
    },
    Feature {
        name: "download",
        title: "下载与校验",
        kind: "write",
        sub: "start <url> --out <path> [--sha256 <hex>] · hash <path>",
        desc: "把 URL 下载到指定路径（原子落盘），可校验 SHA-256；也可单独算文件哈希。",
        example: "ai-tool download start https://example.com/a.zip --out C:\\tmp\\a.zip",
    },
    Feature {
        name: "memory",
        title: "记忆库",
        kind: "write",
        sub: "add --title --text-file · search --query · list · archive <id>",
        desc: "本地 SQLite 记忆：写入、检索、列出、归档，支持标签与作用域。",
        example: "ai-tool memory search --query <text>",
    },
    Feature {
        name: "ocr",
        title: "文字识别",
        kind: "read",
        sub: "read --window <title> · read --image <path>",
        desc: "从窗口或图片识别文字（图片走原生 Windows OCR），可返回坐标。",
        example: "ai-tool ocr read --image C:\\tmp\\shot.png",
    },
    Feature {
        name: "desktop",
        title: "桌面控制",
        kind: "danger",
        sub: "windows · focus --window · screenshot --window --out · uia --window · uia-click --yes · click --x --y --yes",
        desc: "原生窗口操作：枚举、聚焦、截图、读 UIA 控件树，点击需 --yes。",
        example: "ai-tool desktop windows",
    },
    Feature {
        name: "browser",
        title: "浏览器控制",
        kind: "danger",
        sub: "tabs --port · open --port --url · navigate --port --tab --url · screenshot --port --tab --out · click --port --tab --x --y --yes",
        desc: "通过 CDP 操作已有浏览器：标签页、导航、截图、受保护点击。",
        example: "ai-tool browser tabs --port 9222",
    },
    Feature {
        name: "archive",
        title: "压缩与解压",
        kind: "write",
        sub: "zip --root <dir> --out <zip> · unzip --zip <zip> --out <dir>",
        desc: "创建 ZIP，或安全解压到指定目录。",
        example: "ai-tool archive zip --root C:\\work --out C:\\work.zip",
    },
    Feature {
        name: "proxy",
        title: "系统代理",
        kind: "read",
        sub: "status",
        desc: "读取 Windows 系统代理开关、地址和 PAC（只读，不修改）。",
        example: "ai-tool proxy status",
    },
    Feature {
        name: "dsh",
        title: "DSH 会话",
        kind: "write",
        sub: "list --home <dshN> · rename --session <id> --title <t> --yes",
        desc: "列出本机 DSH 会话，或重命名指定会话。",
        example: "ai-tool dsh list --home dsh0",
    },
    Feature {
        name: "shell",
        title: "原生命令",
        kind: "danger",
        sub: "--cmd <command>（serve 需 --allow-shell）",
        desc: "通过 cmd.exe 执行命令；serve 默认不开放，必须显式加 --allow-shell。",
        example: "ai-tool shell --cmd \"echo hi\"",
    },
    Feature {
        name: "serve",
        title: "本地服务",
        kind: "read",
        sub: "--bind <addr> --token-file <file> [--allow-shell] [--no-event-file]",
        desc: "给 AI 的本地 HTTP 桥：/health 存活、/events 事件环、/run 才是执行入口（token + 白名单）。",
        example: "ai-tool serve --bind 127.0.0.1:8766 --token-file .\\token.txt",
    },
    Feature {
        name: "update",
        title: "自更新",
        kind: "danger",
        sub: "--url <exe> --sha256 <hash> [--port 8766] [--allow-shell]",
        desc: "下载新版本、校验 SHA-256 后替换自身，由 setup 完成替换。",
        example: "ai-tool update --url <exe> --sha256 <hash>",
    },
    Feature {
        name: "ai-tool-flclash",
        title: "FlClash 适配器",
        kind: "adapter",
        sub: "status（独立适配器，不并入核心）",
        desc: "独立只读适配器：读取 FlClash 订阅与节点状态。",
        example: "ai-tool-flclash status",
    },
];

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Settings {
    serve_addr: String,
    refresh_ms: u64,
    start_pinned: bool,
    transparent_bg: bool,
    light: bool,
    compact_rows: bool,
    win_w: f32,
    win_h: f32,
    center: bool,
    remember: bool,
    last_x: f32,
    last_y: f32,
    event_file: String,
    read_event_file: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            serve_addr: std::env::var("AI_TOOL_SERVE_ADDR")
                .unwrap_or_else(|_| "127.0.0.1:8766".into()),
            refresh_ms: 900,
            start_pinned: false,
            transparent_bg: true,
            light: false,
            compact_rows: false,
            win_w: 1100.0,
            win_h: 760.0,
            center: true,
            remember: false,
            last_x: 0.0,
            last_y: 0.0,
            event_file: default_event_file(),
            read_event_file: true,
        }
    }
}

fn default_event_file() -> String {
    let base = std::env::var("LOCALAPPDATA")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var("USERPROFILE").ok().map(std::path::PathBuf::from))
        .unwrap_or_else(std::env::temp_dir);
    base.join("ai-tool")
        .join("events.jsonl")
        .to_string_lossy()
        .to_string()
}

fn settings_path() -> std::path::PathBuf {
    let base = std::env::var("APPDATA")
        .ok()
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var("USERPROFILE").ok().map(std::path::PathBuf::from))
        .unwrap_or_else(std::env::temp_dir);
    base.join("ai-tool").join("gui.json")
}

fn load_settings() -> Settings {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_settings(settings: &Settings) {
    let path = settings_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(settings) {
        let _ = std::fs::write(path, text);
    }
}

#[derive(Clone)]
struct Shared {
    serve_addr: String,
    refresh_ms: u64,
    event_file: String,
    read_event_file: bool,
}

struct Console {
    tab: usize,
    calls: Vec<Call>,
    online: bool,
    pid: Option<u32>,
    latency_ms: Option<u64>,
    selected: Option<usize>,
    pinned: bool,
    pending_pin: bool,
    pending_bg: bool,
    settings: Settings,
    shared: Arc<Mutex<Shared>>,
    serve_token: String,
    serve_managed: bool,
    serve_child: Option<Child>,
    firewall_ok: bool,
    show_token: bool,
    pin_anim: Option<std::time::Instant>,
    tab_from: f32,
    tab_to: f32,
    tab_anim: Option<std::time::Instant>,
    pin_pressed: bool,
    tab_pressed: Option<usize>,
    filter: u8,
    sort: u8,
    sort_desc: bool,
    bounds_saved: Option<std::time::Instant>,
    show_guide: bool,
    local_ip: String,
}

impl Drop for Console {
    fn drop(&mut self) {
        if let Some(mut child) = self.serve_child.take() {
            let _ = child.kill();
        }
    }
}

impl Console {
    fn new(cx: &mut Context<Self>) -> Self {
        let settings = load_settings();
        set_light(settings.light);
        let serve_token = load_or_create_token();
        let serve_managed = !health_ok("127.0.0.1:8766");
        let serve_child = if serve_managed {
            spawn_serve(false)
        } else {
            None
        };
        let firewall_ok = firewall_allowed();
        let shared = Arc::new(Mutex::new(Shared {
            serve_addr: "127.0.0.1:8766".to_string(),
            refresh_ms: settings.refresh_ms,
            event_file: settings.event_file.clone(),
            read_event_file: settings.read_event_file,
        }));
        let shared_loop = shared.clone();
        cx.spawn(async move |this, cx| loop {
            let (addr, refresh_ms, read_file, event_file) = {
                let s = shared_loop.lock().unwrap();
                (
                    s.serve_addr.clone(),
                    s.refresh_ms,
                    s.read_event_file,
                    s.event_file.clone(),
                )
            };
            cx.background_executor()
                .timer(Duration::from_millis(refresh_ms))
                .await;
            let fetched = {
                let addr = addr.clone();
                cx.background_executor()
                    .spawn(async move { (fetch_events(&addr), fetch_health(&addr)) })
                    .await
            };
            let (mut calls, online) = fetched.0.unwrap_or((Vec::new(), false));
            if !online && read_file {
                calls = read_event_file(&event_file);
            }
            if this
                .update(cx, |this, cx| {
                    let next_pid = fetched.1.map(|(pid, _)| pid);
                    let same_calls = this.calls.len() == calls.len()
                        && this.calls.last().map(|c| &c.ts) == calls.last().map(|c| &c.ts);
                    let changed = !same_calls
                        || this.online != online
                        || this.pid != next_pid;
                    this.calls = calls;
                    this.online = online;
                    if let Some((pid, latency_ms)) = fetched.1 {
                        this.pid = Some(pid);
                        this.latency_ms = Some(latency_ms);
                    } else {
                        this.pid = None;
                        this.latency_ms = None;
                    }
                    if changed {
                        cx.notify();
                    }
                })
                .is_err()
            {
                break;
            }
        })
        .detach();
        Self {
            tab: std::env::var("AI_TOOL_GUI_TAB")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0)
                .min(5),
            calls: Vec::new(),
            online: false,
            pid: None,
            latency_ms: None,
            selected: None,
            pinned: settings.start_pinned,
            pending_pin: true,
            pending_bg: true,
            settings,
            shared,
            serve_token,
            serve_managed,
            serve_child,
            firewall_ok,
            show_token: false,
            pin_anim: None,
            tab_from: 0.0,
            tab_to: 0.0,
            tab_anim: None,
            pin_pressed: false,
            tab_pressed: None,
            filter: 0,
            sort: 0,
            sort_desc: true,
            bounds_saved: None,
            show_guide: std::env::var("AI_TOOL_GUI_SKIP_GUIDE").is_err(),
            local_ip: local_ip_address::local_ip()
                .map(|ip| ip.to_string())
                .unwrap_or_else(|_| "不可用".into()),
        }
    }

    fn animate_pin(&mut self, cx: &mut Context<Self>) {
        self.pin_anim = Some(std::time::Instant::now());
        cx.notify();
        cx.spawn(async move |this, cx| {
            for _ in 0..15 {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
            let _ = this.update(cx, |this, cx| {
                this.pin_anim = None;
                cx.notify();
            });
        })
        .detach();
    }

    fn persist(&self) {
        save_settings(&self.settings);
        if let Ok(mut shared) = self.shared.lock() {
            shared.refresh_ms = self.settings.refresh_ms;
            shared.event_file = self.settings.event_file.clone();
            shared.read_event_file = self.settings.read_event_file;
        }
    }

    fn titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let pop = {
            let t = self
                .pin_anim
                .map(|at| (at.elapsed().as_secs_f32() / 0.26).min(1.0))
                .unwrap_or(1.0);
            1.0 + 0.45 * (std::f32::consts::PI * t).sin() * (1.0 - t * 0.5)
        };
        let flash = 0.0f32;
        let flash_alpha = 0u32;
        let flash_color = 0u32;
        let ripple_size = 0.0f32;
        let ripple_color = 0u32;
        div()
            .h(px(40.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .bg(rgba(p().header))
            .border_b_1()
            .border_color(rgb(p().stroke_soft))
            .child(
                div()
                    .h_full()
                    .flex_1()
                    .min_w(px(0.))
                    .window_control_area(WindowControlArea::Drag)
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .px(px(12.))
                    .child(
                        Icon::new(AssetIcon::SquareTerminal)
                            .small()
                            .text_color(rgb(p().accent)),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("ai-tool"),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(p().dim))
                            .child("console"),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(p().dim))
                            .child("v0.1.0"),
                    ),
            )
            .child(
                div()
                    .id("pin")
                    .relative()
                    .overflow_hidden()
                    .w(px(44.))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .when(self.pinned, |el| el.bg(rgb(p().pin_bg)))
                    .when(self.pin_pressed, |el| el.bg(rgb(p().stroke_soft)))
                    .hover(|style| style.bg(rgb(p().hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.pin_pressed = true;
                            cx.notify();
                        }),
                    )
                    .on_click(cx.listener(|this, _event, window, cx| {
                        this.pin_pressed = false;
                        this.pinned = !this.pinned;
                        set_topmost(window, this.pinned);
                        this.settings.start_pinned = this.pinned;
                        this.persist();
                        this.animate_pin(cx);
                    }))
                    .child(
                        Icon::new(AssetIcon::Pin)
                            .small()
                            .transform(Transformation::scale(size(pop, pop)))
                            .text_color(if self.pinned { rgb(p().accent) } else { rgb(p().muted) }),
                    ),
            )
            .child(caption_button(
                WindowControlArea::Min,
                IconName::WindowMinimize,
                false,
            ))
            .child(caption_button(
                WindowControlArea::Max,
                IconName::WindowMaximize,
                false,
            ))
            .child(caption_button(
                WindowControlArea::Close,
                IconName::WindowClose,
                true,
            ))
    }

    fn page_tab(
        &self,
        index: usize,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.tab == index;
        div()
            .id(("page-tab", index))
            .px(px(13.))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_size(px(12.))
            .text_color(if active { rgb(p().ink) } else { rgb(p().muted) })
            .hover(|style| style.text_color(rgb(p().ink)))
            .when(self.tab_pressed == Some(index), |el| {
                el.bg(rgb(p().hover))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.tab_pressed = Some(index);
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.tab_pressed = None;
                if this.tab != index {
                    let from = this.tab as f32;
                    this.tab = index;
                    this.animate_tab(from, index as f32, cx);
                } else {
                    cx.notify();
                }
            }))
            .child(label)
    }

    fn animate_tab(&mut self, from: f32, to: f32, cx: &mut Context<Self>) {
        self.tab_from = from;
        self.tab_to = to;
        self.tab_anim = Some(std::time::Instant::now());
        cx.notify();
        cx.spawn(async move |this, cx| {
            for _ in 0..12 {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
            let _ = this.update(cx, |this, cx| {
                this.tab_anim = None;
                cx.notify();
            });
        })
        .detach();
    }

    fn pagebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let labels = ["概览", "工具目录", "连接", "权限", "设置", "关于"];
        let style = window.text_style();
        let mut widths: Vec<f32> = Vec::new();
        for label in labels {
            let run = TextRun {
                len: label.len(),
                font: style.font(),
                color: style.color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let text_w = f32::from(
                window
                    .text_system()
                    .layout_line(label, px(12.), &[run], None)
                    .width,
            );
            widths.push(text_w + 26.0);
        }
        let tab_left = |i: usize| -> f32 { 8.0 + widths[..i].iter().sum::<f32>() + 13.0 };
        let tab_width = |i: usize| -> f32 { widths[i] - 26.0 };
        let t = self
            .tab_anim
            .map(|at| (at.elapsed().as_secs_f32() / 0.18).min(1.0))
            .unwrap_or(1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        let (a, b) = if self.tab_anim.is_some() {
            (self.tab_from as usize, self.tab_to as usize)
        } else {
            (self.tab, self.tab)
        };
        let left = tab_left(a) + (tab_left(b) - tab_left(a)) * eased;
        let width = tab_width(a) + (tab_width(b) - tab_width(a)) * eased;
        div()
            .relative()
            .h(px(40.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .px(px(8.))
            .border_b_1()
            .border_color(rgb(p().stroke_soft))
            .bg(rgba(p().header))
            .child(self.page_tab(0, "概览", cx))
            .child(self.page_tab(1, "工具目录", cx))
            .child(self.page_tab(2, "连接", cx))
            .child(self.page_tab(3, "权限", cx))
            .child(self.page_tab(4, "设置", cx))
            .child(self.page_tab(5, "关于", cx))
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left(px(left))
                    .w(px(width))
                    .h(px(2.))
                    .rounded(px(1.))
                    .bg(rgb(p().accent)),
            )
    }

    fn card(
        &self,
        label: &'static str,
        value: String,
        sub: &'static str,
        color: u32,
    ) -> impl IntoElement {
        div()
            .flex_1()
            .min_w(px(150.))
            .p(px(13.))
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(p().stroke))
            .bg(rgba(p().panel))
            .child(div().text_size(px(11.)).text_color(rgb(p().muted)).child(label))
            .child(
                div()
                    .mt(px(4.))
                    .text_size(px(28.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(color))
                    .child(value),
            )
            .child(
                div()
                    .mt(px(2.))
                    .text_size(px(10.5))
                    .text_color(rgb(p().dim))
                    .child(sub),
            )
    }

    fn table(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let len = self.calls.len();
        let row_h = if self.settings.compact_rows { 22. } else { 28. };
        let mut visible: Vec<(usize, &Call)> = self
            .calls
            .iter()
            .enumerate()
            .filter(|(_, c)| match self.filter {
                1 => c.ok,
                2 => !c.ok && c.error == "denied",
                3 => !c.ok && c.error != "denied",
                _ => true,
            })
            .collect();
        match self.sort {
            1 => visible.sort_by(|a, b| a.1.ms.cmp(&b.1.ms)),
            2 => visible.sort_by(|a, b| a.1.tool.cmp(&b.1.tool)),
            _ => visible.sort_by(|a, b| a.1.ts.cmp(&b.1.ts)),
        }
        if self.sort_desc {
            visible.reverse();
        }
        let empty = visible.is_empty();
        let mut chips = div().flex().items_center().gap(px(4.));
        for (value, label) in [(0u8, "全部"), (1, "成功"), (2, "拒绝"), (3, "失败")] {
            let on = self.filter == value;
            chips = chips.child(
                div()
                    .id(("filter", value as usize))
                    .h(px(22.))
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(if on {
                        rgb(p().stroke)
                    } else {
                        rgb(p().stroke_soft)
                    })
                    .bg(if on {
                        rgba((p().ink << 8) | 0x14)
                    } else {
                        rgba(0x00000000)
                    })
                    .text_size(px(10.))
                    .text_color(if on { rgb(p().ink) } else { rgb(p().muted) })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filter = value;
                        cx.notify();
                    }))
                    .child(label),
            );
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(34.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(12.))
                    .border_b_1()
                    .border_color(rgb(p().stroke_soft))
                    .child(chips)
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(p().dim))
                            .child(format!("{} / {} 条", visible.len(), len)),
                    ),
            )
            .child(
                div()
                    .h(px(30.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .px(px(12.))
                    .gap(px(8.))
                    .border_b_1()
                    .border_color(rgb(p().stroke_soft))
                    .text_size(px(10.5))
                    .text_color(rgb(p().dim))
                    .child(
                        div()
                            .id("sort-time")
                            .w(px(96.))
                            .cursor_pointer()
                            .hover(|s| s.text_color(rgb(p().ink)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.sort == 0 {
                                    this.sort_desc = !this.sort_desc;
                                } else {
                                    this.sort = 0;
                                    this.sort_desc = true;
                                }
                                cx.notify();
                            }))
                            .child(format!(
                                "时间{}",
                                if self.sort == 0 {
                                    if self.sort_desc { " ↓" } else { " ↑" }
                                } else {
                                    ""
                                }
                            )),
                    )
                    .child(
                        div()
                            .id("sort-tool")
                            .w(px(104.))
                            .cursor_pointer()
                            .hover(|s| s.text_color(rgb(p().ink)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.sort == 2 {
                                    this.sort_desc = !this.sort_desc;
                                } else {
                                    this.sort = 2;
                                    this.sort_desc = false;
                                }
                                cx.notify();
                            }))
                            .child(format!(
                                "工具{}",
                                if self.sort == 2 {
                                    if self.sort_desc { " ↓" } else { " ↑" }
                                } else {
                                    ""
                                }
                            )),
                    )
                    .child(div().flex_1().child("参数"))
                    .child(div().w(px(64.)).child("状态"))
                    .child(
                        div()
                            .id("sort-dur")
                            .w(px(64.))
                            .flex()
                            .justify_end()
                            .cursor_pointer()
                            .hover(|s| s.text_color(rgb(p().ink)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.sort == 1 {
                                    this.sort_desc = !this.sort_desc;
                                } else {
                                    this.sort = 1;
                                    this.sort_desc = true;
                                }
                                cx.notify();
                            }))
                            .child(format!(
                                "耗时{}",
                                if self.sort == 1 {
                                    if self.sort_desc { " ↓" } else { " ↑" }
                                } else {
                                    ""
                                }
                            )),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scrollbar()
                    .when(empty, |el| {
                        el.child(
                            div()
                                .size_full()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(rgb(p().muted))
                                        .child(if len == 0 {
                                            "还没有调用记录"
                                        } else {
                                            "当前筛选下没有记录"
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(p().dim))
                                        .child("让 AI 调 POST /run，或点「连接」页复制 token 和地址"),
                                ),
                        )
                    })
                    .children(visible.into_iter().map(|(idx, call)| {
                        let selected = self.selected == Some(idx);
                        let (status, color) = if call.ok {
                            ("成功", GREEN)
                        } else if call.error == "denied" {
                            ("拒绝", CORAL)
                        } else {
                            ("失败", AMBER)
                        };
                        let clock = call.ts.get(11..19).unwrap_or(call.ts.as_str());
                        div()
                            .id(("call", idx))
                            .h(px(row_h))
                            .flex()
                            .items_center()
                            .px(px(12.))
                            .gap(px(8.))
                            .border_b_1()
                            .border_color(rgb(p().stroke_soft))
                            .border_l_1()
                            .when(selected, |el| {
                                el.bg(rgba((p().accent << 8) | 0x1F))
                                    .border_color(rgb(p().accent))
                            })
                            .when(!selected, |el| el.border_color(rgba(p().panel)))
                            .hover(|el| el.bg(rgb(p().hover)))
                            .text_size(px(11.))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _event, _window, cx| {
                                this.selected = Some(idx);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .w(px(96.))
                                    .font_family("Cascadia Mono")
                                    .text_size(px(10.5))
                                    .text_color(rgb(p().dim))
                                    .child(clock.to_string()),
                            )
                            .child(
                                div()
                                    .w(px(104.))
                                    .font_family("Cascadia Mono")
                                    .text_color(rgb(p().ink))
                                    .child(call.tool.clone()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_color(rgb(p().muted))
                                    .child(call.args.clone()),
                            )
                            .child(
                                div().w(px(64.)).child(
                                    div()
                                        .h(px(18.))
                                        .px(px(7.))
                                        .rounded(px(4.))
                                        .bg(rgba((color << 8) | 0x1F))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(9.5))
                                        .text_color(rgb(color))
                                        .child(status),
                                ),
                            )
                            .child(
                                div()
                                    .w(px(64.))
                                    .flex()
                                    .justify_end()
                                    .font_family("Cascadia Mono")
                                    .text_size(px(10.5))
                                    .text_color(rgb(p().muted))
                                    .child(format!("{} ms", call.ms)),
                            )
                    })),
            )
    }

    fn inspector(&self) -> impl IntoElement {
        let selected = self.selected.and_then(|i| self.calls.get(i)).cloned();
        let attention: Vec<Call> = self
            .calls
            .iter()
            .rev()
            .filter(|c| !c.ok || c.ms > 500)
            .take(3)
            .cloned()
            .collect();
        let body = match selected {
            Some(call) => self.call_detail(&call),
            None => self.inspector_idle(&attention),
        };
        div()
            .w(px(340.))
            .flex_shrink_0()
            .h_full()
            .border_l_1()
            .border_color(rgb(p().stroke))
            .bg(rgba(p().inspector))
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(div().text_size(px(11.)).child("INSPECTOR"))
                    .child(div().flex_1())
                    .child(div().text_size(px(10.5)).text_color(rgb(p().dim)).child("收起 ›")),
            )
            .child(body)
    }

    fn call_detail(&self, call: &Call) -> AnyElement {
        let (status, color) = if call.ok {
            ("成功", GREEN)
        } else if call.error == "denied" {
            ("拒绝", CORAL)
        } else {
            ("失败", AMBER)
        };
        let clock = call.ts.get(11..19).unwrap_or(call.ts.as_str());
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_start()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_size(px(14.)).child(call.tool.clone()))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(p().dim))
                                    .child(format!("{} · {} ms · code {}", clock, call.ms, call.code)),
                            ),
                    )
                    .child(div().flex_1())
                    .child(div().text_size(px(10.)).text_color(rgb(color)).child(status)),
            )
            .child(self.insp_block(
                "请求",
                vec![
                    ("端点".into(), "POST /run".into()),
                    ("鉴权".into(), "Bearer ••••".into()),
                ],
                Some(call.args.clone()),
            ))
            .child(self.insp_block(
                "响应",
                vec![(
                    "状态".into(),
                    format!("{} · {}", call.code, if call.error.is_empty() { "ok" } else { call.error.as_str() }),
                )],
                None,
            ))
            .child(
                div()
                    .mt(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(div().text_size(px(10.5)).text_color(rgb(p().dim)).child("时间线"))
                    .child(self.tl_row(clock, "收到请求，校验 Bearer token", false))
                    .child(self.tl_row(clock, "读取 allowlist", false))
                    .child(self.tl_row(clock, if call.ok { "执行完成" } else { "策略拒绝" }, !call.ok)),
            )
            .into_any_element()
    }

    fn insp_block(
        &self,
        title: &'static str,
        rows: Vec<(String, String)>,
        code: Option<String>,
    ) -> AnyElement {
        let mut block = div().flex().flex_col().gap(px(5.)).child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(p().dim))
                .child(title),
        );
        for (key, value) in rows {
            block = block.child(
                div()
                    .flex()
                    .gap(px(6.))
                    .text_size(px(10.5))
                    .child(div().w(px(46.)).text_color(rgb(p().dim)).child(key))
                    .child(div().text_color(rgb(p().muted)).child(value)),
            );
        }
        if let Some(code) = code {
            block = block.child(
                div()
                    .mt(px(2.))
                    .p(px(7.))
                    .rounded(px(6.))
                    .bg(rgb(p().code))
                    .border_1()
                    .border_color(rgb(p().stroke_soft))
                    .text_size(px(10.5))
                    .text_color(rgb(0xcfd3dd))
                    .child(code),
            );
        }
        block.into_any_element()
    }

    fn tl_row(&self, when: &str, what: &str, bad: bool) -> impl IntoElement {
        div()
            .flex()
            .gap(px(8.))
            .items_start()
            .text_size(px(10.5))
            .child(
                div()
                    .size(px(5.))
                    .mt(px(4.))
                    .rounded(px(3.))
                    .bg(rgb(if bad { CORAL } else { 0x4a4a4a })),
            )
            .child(div().w(px(52.)).text_color(rgb(p().dim)).child(when.to_string()))
            .child(div().text_color(rgb(p().muted)).child(what.to_string()))
    }

    fn inspector_idle(&self, attention: &[Call]) -> AnyElement {
        let mut list = div().flex().flex_col().border_t_1().border_color(rgb(p().stroke_soft));
        if attention.is_empty() {
            list = list.child(
                div()
                    .py(px(8.))
                    .text_size(px(10.5))
                    .text_color(rgb(p().dim))
                    .child("暂无异常"),
            );
        }
        for call in attention {
            let clock = call.ts.get(11..19).unwrap_or(call.ts.as_str());
            let (label, color) = if call.ok {
                ("慢", AMBER)
            } else if call.error == "denied" {
                ("拒绝", CORAL)
            } else {
                ("失败", AMBER)
            };
            list = list.child(
                div()
                    .py(px(6.))
                    .border_b_1()
                    .border_color(rgb(p().stroke_soft))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(div().text_size(px(11.)).child(call.tool.clone()))
                            .child(div().text_size(px(9.5)).text_color(rgb(color)).child(label)),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .text_size(px(10.5))
                            .text_color(rgb(p().dim))
                            .child(format!("{} · {} ms · {}", clock, call.ms, call.error)),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(rgb(p().dim))
                    .child("选中左侧任意一行，查看请求、响应与时间线"),
            )
            .child(div().text_size(px(10.5)).text_color(rgb(p().dim)).child("需要关注"))
            .child(list)
            .child(div().mt(px(4.)).text_size(px(10.5)).text_color(rgb(p().dim)).child("本次会话"))
            .child(self.meta_row("调用", self.calls.len().to_string()))
            .child(self.meta_row("状态", if self.online { "serve 在线".into() } else { "serve 离线".into() }))
            .child(
                self.meta_row(
                    "PID",
                    self.pid
                        .map(|p| p.to_string())
                        .unwrap_or_else(|| "—".into()),
                ),
            )
            .child(div().mt(px(4.)).text_size(px(10.5)).text_color(rgb(p().dim)).child("策略快照"))
            .child(self.meta_row("模式", "P0 只读".into()))
            .child(self.meta_row("未开放", "shell · browser".into()))
            .child(self.meta_row("高危", "desktop".into()))
            .into_any_element()
    }

    fn meta_row(&self, key: &'static str, value: String) -> impl IntoElement {
        div()
            .flex()
            .justify_between()
            .text_size(px(10.5))
            .text_color(rgb(p().dim))
            .child(key)
            .child(div().text_color(rgb(p().muted)).child(value))
    }

    fn setting_row(
        &self,
        title: &'static str,
        desc: &'static str,
        control: AnyElement,
    ) -> AnyElement {
        div()
            .h(px(48.))
            .flex()
            .items_center()
            .px(px(14.))
            .gap(px(12.))
            .border_b_1()
            .border_color(rgb(p().stroke_soft))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .child(div().text_size(px(12.)).child(title))
                    .child(div().text_size(px(10.5)).text_color(rgb(p().dim)).child(desc)),
            )
            .child(div().flex_shrink_0().child(control))
            .into_any_element()
    }

    fn setting_group(&self, title: &'static str, rows: Vec<AnyElement>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(div().text_size(px(10.5)).text_color(rgb(p().dim)).child(title))
            .child(
                div()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(p().stroke))
                    .bg(rgba(p().panel))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .children(rows),
            )
            .into_any_element()
    }

    fn toggle(
        &self,
        id: &'static str,
        on: bool,
        set: impl Fn(&mut Settings, bool) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        Switch::new(id)
            .checked(on)
            .on_click(move |checked, _window, cx| {
                let value = *checked;
                this.update(cx, |this, cx| {
                    set(&mut this.settings, value);
                    this.pending_bg = true;
                    this.persist();
                    cx.notify();
                });
            })
            .into_any_element()
    }

    fn settings_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.settings.refresh_ms;
        let mut refresh = div().flex().items_center().gap(px(4.));
        for (label, ms) in [("0.5 s", 500u64), ("1 s", 1000), ("2 s", 2000)] {
            let on = ms == current;
            refresh = refresh.child(
                div()
                    .id(("refresh", ms))
                    .h(px(24.))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .rounded(px(5.))
                    .border_1()
                    .border_color(if on { rgb(p().stroke) } else { rgb(p().stroke_soft) })
                    .bg(if on {
                        rgba((p().ink << 8) | 0x14)
                    } else {
                        rgba(0x00000000)
                    })
                    .text_size(px(10.5))
                    .text_color(if on { rgb(p().ink) } else { rgb(p().muted) })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.refresh_ms = ms;
                        this.persist();
                        cx.notify();
                    }))
                    .child(label),
            );
        }

        let path_text = short_path(&self.settings.event_file);
        let path_control = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .w(px(300.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(10.5))
                    .text_color(rgb(p().muted))
                    .child(path_text),
            )
            .child(
                div()
                    .id("pick-event-file")
                    .h(px(24.))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .rounded(px(5.))
                    .border_1()
                    .border_color(rgb(p().stroke))
                    .text_size(px(10.5))
                    .text_color(rgb(p().muted))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(p().hover)).text_color(rgb(p().ink)))
                    .on_click(cx.listener(|this, _, _window, cx| {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("事件文件", &["jsonl", "json"])
                            .pick_file()
                        {
                            this.settings.event_file = path.to_string_lossy().to_string();
                            this.persist();
                            cx.notify();
                        }
                    }))
                    .child("选择…"),
            )
            .into_any_element();

        let mut size_ctl = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(px(10.5))
            .text_color(rgb(p().muted));
        size_ctl = size_ctl.child(div().child(format!("宽 {:.0}", self.settings.win_w)));
        for (id, delta, is_width) in [
            ("win-w-", -100.0f32, true),
            ("win-w+", 100.0, true),
            ("win-h-", -80.0, false),
            ("win-h+", 80.0, false),
        ] {
            let label = if delta > 0.0 { "+" } else { "−" };
            size_ctl = size_ctl.child(
                div()
                    .id(id)
                    .h(px(22.))
                    .w(px(22.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgb(p().stroke))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(p().hover)))
                    .text_color(rgb(p().muted))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if is_width {
                            this.settings.win_w =
                                (this.settings.win_w + delta).clamp(800.0, 2400.0);
                        } else {
                            this.settings.win_h =
                                (this.settings.win_h + delta).clamp(600.0, 1600.0);
                        }
                        this.persist();
                        cx.notify();
                    }))
                    .child(label),
            );
            if is_width && delta > 0.0 {
                size_ctl = size_ctl.child(div().child(format!("高 {:.0}", self.settings.win_h)));
            }
        }

        let mut theme_ctl = div().flex().items_center().gap(px(4.));
        for (label, light) in [("深色", false), ("浅色", true)] {
            let on = self.settings.light == light;
            theme_ctl = theme_ctl.child(
                div()
                    .id(("theme", if light { 1usize } else { 0 }))
                    .h(px(24.))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .rounded(px(5.))
                    .border_1()
                    .border_color(if on {
                        rgb(p().stroke)
                    } else {
                        rgb(p().stroke_soft)
                    })
                    .bg(if on {
                        rgba((p().ink << 8) | 0x14)
                    } else {
                        rgba(0x00000000)
                    })
                    .text_size(px(10.5))
                    .text_color(if on { rgb(p().ink) } else { rgb(p().muted) })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.light = light;
                        set_light(light);
                        this.persist();
                        cx.notify();
                    }))
                    .child(label),
            );
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(self.setting_group(
                "外观",
                vec![self.setting_row(
                    "主题",
                    "深色 / 浅色，切换立即生效",
                    theme_ctl.into_any_element(),
                )],
            ))
            .child(self.setting_group(
                "连接",
                vec![self.setting_row(
                    "刷新间隔",
                    "轮询 serve 事件环的间隔，改动立即生效",
                    refresh.into_any_element(),
                )],
            ))
            .child(self.setting_group(
                "窗口",
                vec![
                    self.setting_row(
                        "窗口尺寸",
                        "下次启动生效；也可以直接拖窗口边缘",
                        size_ctl.into_any_element(),
                    ),
                    self.setting_row(
                        "居中打开",
                        "每次启动都在屏幕中央；与记住位置冲突时以居中为准",
                        self.toggle("win-center", self.settings.center, |s, v| s.center = v, cx),
                    ),
                    self.setting_row(
                        "记住上次大小和位置",
                        "窗口移动或缩放后自动保存，下次按上次的位置打开",
                        self.toggle(
                            "win-remember",
                            self.settings.remember,
                            |s, v| s.remember = v,
                            cx,
                        ),
                    ),
                    self.setting_row(
                        "启动时置顶",
                        "打开窗口时把控制台固定在其它窗口之上；标题栏图钉切换后也会记住",
                        self.toggle(
                            "start-pinned",
                            self.settings.start_pinned,
                            |s, v| s.start_pinned = v,
                            cx,
                        ),
                    ),
                    self.setting_row(
                        "透明背景",
                        "使用 Windows 11 的 Mica 背景（DWM 合成，不逐帧模糊），面板半透明；关闭则回到不透明",
                        self.toggle(
                            "transparent-bg",
                            self.settings.transparent_bg,
                            |s, v| s.transparent_bg = v,
                            cx,
                        ),
                    ),
                ],
            ))
            .child(self.setting_group(
                "数据",
                vec![
                    self.setting_row(
                        "事件文件",
                        "serve 写入的 JSONL 审计文件，路径可改",
                        path_control,
                    ),
                    self.setting_row(
                        "无 serve 时读取事件文件",
                        "连不上 serve 时，从上面这个文件读历史，而不是显示空白",
                        self.toggle(
                            "read-event-file",
                            self.settings.read_event_file,
                            |s, v| s.read_event_file = v,
                            cx,
                        ),
                    ),
                ],
            ))
            .child(self.setting_group(
                "表格",
                vec![self.setting_row(
                    "紧凑行高",
                    "调用表行高 28 px → 22 px，同一屏多看几行",
                    self.toggle("compact-rows", self.settings.compact_rows, |s, v| {
                        s.compact_rows = v
                    }, cx),
                )],
            ))
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(rgb(p().dim))
                    .child(format!("设置保存在 {}", short_path(&settings_path().to_string_lossy()))),
            )
    }

    fn footer(&self) -> impl IntoElement {
        let pid = self
            .pid
            .map(|p| p.to_string())
            .unwrap_or_else(|| "—".into());
        let latency = self
            .latency_ms
            .map(|ms| format!("{ms} ms"))
            .unwrap_or_else(|| "—".into());
        div()
            .h(px(32.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .bg(rgba(p().header | 0xFF))
            .border_t_1()
            .border_color(rgb(p().stroke_soft))
            .text_size(px(10.5))
            .text_color(rgb(p().dim))
            .child(
                div()
                    .size(px(6.))
                    .rounded(px(3.))
                    .bg(rgb(if self.online { GREEN } else { CORAL })),
            )
            .child(div().text_color(rgb(p().muted)).child("serve"))
            .child(div().child(SERVE_BIND.to_string()))
            .child(div().child("·"))
            .child(div().child(format!("PID {pid}")))
            .child(div().child("·"))
            .child(div().child(latency))
            .child(div().child("·"))
            .child(div().child(format!("事件 {}", self.calls.len())))
            .child(div().flex_1())
            .child(div().child("P0 只读"))
            .child(div().child("·"))
            .child(div().child("每 900 ms 刷新"))
    }

    fn feature_card(&self, feature: Feature, cx: &mut Context<Self>) -> impl IntoElement {
        let (kind_label, color) = match feature.kind {
            "danger" => ("高危", CORAL),
            "write" => ("写入", AMBER),
            "adapter" => ("适配器", 0x9b8cff),
            _ => ("只读", GREEN),
        };
        div()
            .id(feature.name)
            .cursor_pointer()
            .w(px(330.))
            .p(px(13.))
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(p().stroke))
            .bg(rgba(p().panel))
            .hover(|style| style.bg(rgb(p().hover)))
            .on_click(cx.listener(move |_, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(feature.example.to_string()));
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(7.))
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(p().ink))
                                    .child(feature.title),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .text_color(rgb(p().dim))
                                    .child(feature.name),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(rgb(color))
                            .border_1()
                            .border_color(rgb(p().stroke))
                            .rounded(px(20.))
                            .px(px(6.))
                            .py(px(2.))
                            .child(kind_label),
                    ),
            )
            .child(
                div()
                    .mt(px(4.))
                    .text_size(px(10.5))
                    .text_color(rgb(p().muted))
                    .child(feature.sub),
            )
            .child(
                div()
                    .mt(px(6.))
                    .text_size(px(11.))
                    .text_color(rgb(0xd0d6e0))
                    .child(feature.desc),
            )
            .child(
                div()
                    .mt(px(8.))
                    .p(px(7.))
                    .rounded(px(5.))
                    .bg(rgb(p().code))
                    .text_size(px(9.5))
                    .text_color(rgb(p().dim))
                    .child(feature.example),
            )
    }

    fn chart_panel(&self) -> impl IntoElement {
        let max = self.calls.iter().map(|c| c.ms).max().unwrap_or(1).max(1);
        let bars = self
            .calls
            .iter()
            .rev()
            .take(30)
            .collect::<Vec<_>>()
            .into_iter()
            .rev();
        div()
            .h(px(116.))
            .flex_shrink_0()
            .p(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(rgb(p().stroke))
            .bg(rgba(p().panel))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .child("耗时 · 最近 30 次"),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(p().dim))
                            .child("柱高 = 耗时 · 红 = 拒绝/失败"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .mt(px(6.))
                    .flex()
                    .items_end()
                    .gap(px(3.))
                    .when(self.calls.is_empty(), |el| {
                        el.items_center()
                            .justify_center()
                            .child(div().text_size(px(11.)).text_color(rgb(p().dim)).child("暂无调用"))
                    })
                    .children(bars.map(|call| {
                        let height = (call.ms as f32 / max as f32 * 72.0).max(3.0);
                        let color = if call.ok {
                            0x3f6c86
                        } else if call.error == "denied" {
                            CORAL
                        } else {
                            AMBER
                        };
                        div()
                            .w(px(8.))
                            .h(px(height))
                            .rounded(px(1.5))
                            .bg(rgb(color))
                    })),
            )
    }

    fn kpi(
        &self,
        label: &'static str,
        value: String,
        sub: &'static str,
        color: u32,
        first: bool,
    ) -> impl IntoElement {
        div()
            .flex_1()
            .min_w(px(0.))
            .px(px(12.))
            .py(px(9.))
            .when(!first, |el| {
                el.border_l_1().border_color(rgb(p().stroke_soft))
            })
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(div().h(px(2.)).w(px(10.)).rounded(px(1.)).bg(rgb(color)))
                    .child(div().text_size(px(10.)).text_color(rgb(p().dim)).child(label)),
            )
            .child(
                div()
                    .text_size(px(23.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(value),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(p().dim))
                    .child(sub),
            )
    }

    fn overview(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let total = self.calls.len();
        let ok = self.calls.iter().filter(|c| c.ok).count();
        let denied = self
            .calls
            .iter()
            .filter(|c| !c.ok && c.error == "denied")
            .count();
        let rate = if total == 0 {
            100.0
        } else {
            ok as f32 * 100.0 / total as f32
        };
        let mut durs: Vec<u64> = self.calls.iter().map(|c| c.ms).collect();
        durs.sort_unstable();
        let pct = |p: f32| -> u64 {
            if durs.is_empty() {
                0
            } else {
                durs[(((durs.len() - 1) as f32 * p).ceil() as usize).min(durs.len() - 1)]
            }
        };
        let avg = if durs.is_empty() {
            0
        } else {
            durs.iter().sum::<u64>() / durs.len() as u64
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .h(px(90.))
                    .flex_shrink_0()
                    .flex()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(p().stroke))
                    .bg(rgba(p().panel))
                    .child(self.kpi("调用", total.to_string(), "本次 serve 会话", p().accent, true))
                    .child(self.kpi("成功率", format!("{rate:.1}%"), "成功 / 失败", p().green, false))
                    .child(self.kpi("P50", format!("{} ms", pct(0.5)), "中位耗时", p().muted, false))
                    .child(self.kpi("P95", format!("{} ms", pct(0.95)), "长尾耗时", p().muted, false))
                    .child(self.kpi("拒绝", denied.to_string(), "策略拦截", p().coral, false))
                    .child(self.kpi("平均", format!("{avg} ms"), "本次会话", p().accent, false)),
            )
            .child(self.chart_panel())
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(p().stroke))
                    .bg(rgba(p().panel))
                    .overflow_hidden()
                    .child(self.table(cx)),
            )
    }

    fn features(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = cx;
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(p().muted))
                            .child("11 个工具 · 3 高危"),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(p().dim))
                            .child("等级来自 CLI 的写入 / 高危声明"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(p().stroke))
                    .bg(rgba(p().panel))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(px(30.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .px(px(14.))
                            .gap(px(10.))
                            .border_b_1()
                            .border_color(rgb(p().stroke_soft))
                            .text_size(px(10.5))
                            .text_color(rgb(p().dim))
                            .child(div().w(px(96.)).child("工具"))
                            .child(div().flex_1().child("用途 / 命令"))
                            .child(div().w(px(64.)).child("等级"))
                            .child(div().w(px(96.)).child("最近调用"))
                            .child(div().w(px(56.)).child("次数")),
                    )
                    .children(FEATURES.iter().copied().map(|f| self.tool_row(f))),
            )
    }

    fn tool_row(&self, feature: Feature) -> impl IntoElement {
        let (label, color) = match feature.kind {
            "danger" => ("高危", CORAL),
            "write" => ("写入", AMBER),
            "adapter" => ("适配器", 0x9b8cff),
            _ => ("只读", GREEN),
        };
        let calls: Vec<&Call> = self
            .calls
            .iter()
            .filter(|c| c.tool == feature.name)
            .collect();
        let last = calls
            .last()
            .map(|c| c.ts.get(11..19).unwrap_or("").to_string())
            .unwrap_or_else(|| "—".into());
        div()
            .h(px(44.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .px(px(14.))
            .gap(px(10.))
            .border_b_1()
            .border_color(rgb(p().hover))
            .child(
                div()
                    .w(px(96.))
                    .text_size(px(11.))
                    .child(feature.name),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(11.5))
                            .child(format!("{} — {}", feature.title, feature.desc)),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .font_family("Cascadia Mono")
                            .text_color(rgb(p().dim))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(format!("命令：{}", feature.sub)),
                    ),
            )
            .child(
                div()
                    .w(px(64.))
                    .text_size(px(10.))
                    .text_color(rgb(color))
                    .child(label),
            )
            .child(
                div()
                    .w(px(96.))
                    .text_size(px(10.5))
                    .text_color(rgb(p().dim))
                    .child(last),
            )
            .child(
                div()
                    .w(px(56.))
                    .text_size(px(10.5))
                    .text_color(rgb(p().muted))
                    .child(calls.len().to_string()),
            )
    }

    fn calls(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let detail = self.selected.and_then(|idx| self.calls.get(idx));
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("调用"),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(rgb(p().muted))
                    .child("精确到秒 · 参数已脱敏 · 点击行查看详情"),
            )
            .child(self.table(cx))
            .when_some(detail, |el, call| {
                el.child(
                    div()
                        .p(px(12.))
                        .rounded(px(10.))
                        .bg(rgba(p().panel))
                        .border_1()
                        .border_color(rgb(p().stroke))
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!(
                                    "{} · {} · {} · {} ms · code {}",
                                    display_time(&call.ts),
                                    call.tool,
                                    if call.ok { "成功" } else { "失败" },
                                    call.ms,
                                    call.code
                                )),
                        )
                        .child(
                            div()
                                .mt(px(4.))
                                .text_size(px(10.5))
                                .text_color(rgb(p().muted))
                                .child(call.args.clone()),
                        ),
                )
            })
    }

    fn connection(&self) -> impl IntoElement {
        let rows = [
            ("serve 端点", "127.0.0.1:8766".to_string()),
            ("本地 IP", self.local_ip.clone()),
            ("监听", "127.0.0.1 only".to_string()),
            ("鉴权", "Bearer token（不显示）".to_string()),
            ("事件", "GET /events · 内存环".to_string()),
            ("远程入口", "未配置（由 frpc / 部署包提供）".to_string()),
        ];
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(div().text_size(px(24.)).font_weight(FontWeight::SEMIBOLD).child("连接"))
            .child(div().text_size(px(11.5)).text_color(rgb(p().muted)).child("本机执行器端点、网络地址与远程入口"))
            .child(
                div().flex().gap(px(14.))
                    .child(div().flex_1().p(px(14.)).rounded(px(10.)).bg(rgba(p().panel)).border_1().border_color(rgb(p().stroke))
                        .child(div().flex().items_center().justify_between().child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child("serve"))
                            .child(div().text_size(px(10.5)).text_color(if self.online { rgb(p().green) } else { rgb(p().coral) }).child(if self.online { "在线" } else { "离线" })))
                        .children(rows.iter().map(|(k, v)| div().mt(px(6.)).flex().justify_between().text_size(px(11.)).child(div().text_color(rgb(p().muted)).child(*k)).child(div().text_color(rgb(p().ink)).child(v.clone()))))
                        .child(div().mt(px(10.)).p(px(8.)).rounded(px(6.)).bg(rgb(p().code)).text_size(px(9.5)).text_color(rgb(p().dim)).child("ai-tool serve --bind 127.0.0.1:8766 --no-event-file")))
                    .child(div().w(px(290.)).p(px(14.)).rounded(px(10.)).bg(rgba(p().panel)).border_1().border_color(rgb(p().stroke))
                        .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child("远程访问"))
                        .child(div().mt(px(8.)).text_size(px(11.)).text_color(rgb(p().muted)).child("默认不开放公网。需要远程时由部署包启动 frpc，再把公网地址填到节点配置。"))
                        .child(div().mt(px(8.)).text_size(px(10.5)).text_color(rgb(p().dim)).child("本机 GUI 不持有 token，也不直接执行命令。"))
                        .child(div().mt(px(12.)).text_size(px(10.5)).text_color(rgb(p().amber)).child("P0：只读观察"))),
            )
            .child(div().p(px(12.)).rounded(px(10.)).bg(rgba(p().panel)).border_1().border_color(rgb(p().stroke))
                .child(div().text_size(px(11.)).text_color(rgb(p().muted)).child("提示：连接页只展示端点与健康状态；启停 serve、修改端口和 frpc 配置属于下一阶段。"))
            )
    }

    fn connection_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let pid = self
            .pid
            .map(|p| p.to_string())
            .unwrap_or_else(|| "—".into());
        let (fw_text, fw_color) = if self.firewall_ok {
            ("已放行 TCP 8766", GREEN)
        } else {
            ("未放行 TCP 8766", AMBER)
        };
        let mode = if self.serve_managed {
            "本程序托管（关闭窗口即停止）"
        } else {
            "外部进程（不是本程序启动的）"
        };
        let token_display = if self.show_token {
            self.serve_token.clone()
        } else {
            "••••••••••••••••••••••••".to_string()
        };
        let card = || {
            div()
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(p().stroke))
                .bg(rgba(p().panel))
                .p(px(14.))
                .flex()
                .flex_col()
                .gap(px(6.))
        };
        let row = |k: &'static str, v: String, color: u32| {
            div()
                .flex()
                .justify_between()
                .text_size(px(11.))
                .child(div().text_color(rgb(p().muted)).child(k))
                .child(div().text_color(rgb(color)).child(v))
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                card()
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .child("serve 状态"),
                    )
                    .child(row(
                        "状态",
                        if self.online { "在线".into() } else { "离线".into() },
                        if self.online { GREEN } else { CORAL },
                    ))
                    .child(row("监听", SERVE_BIND.to_string(), INK))
                    .child(row("本机地址", self.local_ip.clone(), INK))
                    .child(row("PID", pid, INK))
                    .child(row("模式", mode.to_string(), MUTED))
                    .child(row("防火墙", fw_text.to_string(), fw_color)),
            )
            .child(
                card()
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .child("接入 token"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(px(11.))
                                    .text_color(rgb(p().accent))
                                    .child(token_display),
                            )
                            .child(
                                div()
                                    .id("toggle-token")
                                    .h(px(24.))
                                    .px(px(10.))
                                    .flex()
                                    .items_center()
                                    .rounded(px(5.))
                                    .border_1()
                                    .border_color(rgb(p().stroke))
                                    .text_size(px(10.5))
                                    .text_color(rgb(p().muted))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(p().hover)).text_color(rgb(p().ink)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_token = !this.show_token;
                                        cx.notify();
                                    }))
                                    .child(if self.show_token { "隐藏" } else { "显示" }),
                            )
                            .child(
                                div()
                                    .id("copy-token")
                                    .h(px(24.))
                                    .px(px(10.))
                                    .flex()
                                    .items_center()
                                    .rounded(px(5.))
                                    .border_1()
                                    .border_color(rgb(p().stroke))
                                    .text_size(px(10.5))
                                    .text_color(rgb(p().muted))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(p().hover)).text_color(rgb(p().ink)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            this.serve_token.clone(),
                                        ));
                                    }))
                                    .child("复制"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(p().dim))
                            .child(format!(
                                "文件：{}；其它设备用 http://{}:8766 和这个 token 调 POST /run",
                                short_path(&token_path().to_string_lossy()),
                                self.local_ip
                            )),
                    ),
            )
            .child(
                card()
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .child("动作"),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(p().dim))
                            .child("别的设备要连进来，必须在 Windows 防火墙放行 TCP 8766；放行需要管理员权限，所以做成按钮，点了会弹 UAC。"),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .mt(px(4.))
                            .child(
                                div()
                                    .id("restart-serve")
                                    .h(px(28.))
                                    .px(px(12.))
                                    .flex()
                                    .items_center()
                                    .rounded(px(5.))
                                    .border_1()
                                    .border_color(rgb(p().stroke))
                                    .text_size(px(11.))
                                    .text_color(rgb(p().muted))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(p().hover)).text_color(rgb(p().ink)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let Some(mut child) = this.serve_child.take() {
                                            let _ = child.kill();
                                        }
                                        this.serve_child =
                                            spawn_serve(false);
                                        this.serve_managed = this.serve_child.is_some();
                                        this.firewall_ok = firewall_allowed();
                                        cx.notify();
                                    }))
                                    .child("重启 serve"),
                            )
                            .child(
                                div()
                                    .id("elevate")
                                    .h(px(28.))
                                    .px(px(12.))
                                    .flex()
                                    .items_center()
                                    .rounded(px(5.))
                                    .border_1()
                                    .border_color(rgba(0x4cc2ff66))
                                    .bg(rgba(0x4cc2ff14))
                                    .text_size(px(11.))
                                    .text_color(rgb(p().accent))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgba(0x4cc2ff26)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let Some(mut child) = this.serve_child.take() {
                                            let _ = child.kill();
                                        }
                                        relaunch_elevated();
                                        std::process::exit(0);
                                    }))
                                    .child("以管理员重启并放行"),
                            ),
                    ),
            )
    }

    fn permissions(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(div().text_size(px(24.)).font_weight(FontWeight::SEMIBOLD).child("权限"))
            .child(div().text_size(px(11.5)).text_color(rgb(p().muted)).child("当前只读视图 · 开关与审计在下一阶段接入"))
            .child(
                div().flex().gap(px(14.))
                    .child(div().flex_1().p(px(14.)).rounded(px(10.)).bg(rgba(p().panel)).border_1().border_color(rgb(p().stroke))
                        .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child("serve 白名单"))
                        .child(div().mt(px(8.)).text_size(px(11.5)).text_color(rgb(p().green)).child("files · download · memory · ocr · desktop · browser · archive · proxy · dsh · update")))
                    .child(div().flex_1().p(px(14.)).rounded(px(10.)).bg(rgba(p().panel)).border_1().border_color(rgb(p().stroke))
                        .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child("危险能力"))
                        .child(div().mt(px(8.)).text_size(px(11.5)).text_color(rgb(p().coral)).child("shell 仅 --allow-shell 开放；GUI 永不直接执行"))),
            )
            .child(div().p(px(14.)).rounded(px(10.)).bg(rgba(p().panel)).border_1().border_color(rgb(p().stroke))
                .child(div().text_size(px(12.)).text_color(rgb(p().muted)).child("P0 只读：不提供权限开关、不重启服务、不保存历史。下一阶段才加入二次确认与审计。")))
    }

    fn about(&self) -> impl IntoElement {
        let rows = [
            ("版本", "0.1.0"),
            ("仓库", "github.com/LinYanZhi/dsh-ai-tools"),
            ("运行时", "GPUI + GPUI Kit 0.12"),
            ("工具链", "Rust 1.100.1 · MSVC"),
            ("平台", "Windows 10/11 x64"),
            ("数据", "serve 内存事件环 · 不落历史"),
            ("许可", "MIT"),
        ];
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("关于"),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(rgb(p().muted))
                    .child("版本、仓库与运行时信息"),
            )
            .child(
                div()
                    .flex()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex_1()
                            .p(px(14.))
                            .rounded(px(10.))
                            .bg(rgba(p().panel))
                            .border_1()
                            .border_color(rgb(p().stroke))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("ai-tool console"),
                            )
                            .child(
                                div()
                                    .mt(px(3.))
                                    .text_size(px(10.5))
                                    .text_color(rgb(p().dim))
                                    .child("Windows execution plane"),
                            )
                            .children(rows.iter().map(|(k, v)| {
                                div()
                                    .mt(px(5.))
                                    .flex()
                                    .justify_between()
                                    .text_size(px(11.))
                                    .child(div().text_color(rgb(p().muted)).child(*k))
                                    .child(div().text_color(rgb(p().ink)).child(*v))
                            }))
                            .child(
                                div()
                                    .mt(px(12.))
                                    .flex()
                                    .gap(px(8.))
                                    .child(link_button(
                                        "打开 GitHub",
                                        "https://github.com/LinYanZhi/dsh-ai-tools",
                                    ))
                                    .child(link_button(
                                        "MIT 许可证",
                                        "https://github.com/LinYanZhi/dsh-ai-tools/blob/main/LICENSE",
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .p(px(14.))
                            .rounded(px(10.))
                            .bg(rgba(p().panel))
                            .border_1()
                            .border_color(rgb(p().stroke))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("设计参考"),
                            )
                            .child(
                                div()
                                    .mt(px(7.))
                                    .text_size(px(11.))
                                    .text_color(rgb(p().muted))
                                    .child("Argus 0.7.0（Ray-lea/Argus）"),
                            )
                            .child(
                                div()
                                    .mt(px(3.))
                                    .text_size(px(10.5))
                                    .text_color(rgb(p().dim))
                                    .child("原生 Rust + GPUI 任务管理器"),
                            )
                            .child(
                                div()
                                    .mt(px(3.))
                                    .text_size(px(10.5))
                                    .text_color(rgb(p().dim))
                                    .child("仅参考设计 token 与布局，不复制 AGPL 代码"),
                            ),
                    ),
            )
            .child(
                div()
                    .p(px(12.))
                    .rounded(px(10.))
                    .bg(rgba(p().panel))
                    .border_1()
                    .border_color(rgb(p().stroke))
                    .child(div().text_size(px(11.)).text_color(rgb(p().muted)).child(
                        "提示：启动 serve 后本页与调用页会自动刷新；关闭窗口不会保留事件。",
                    )),
            )
    }
    fn guide(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .absolute()
            .inset_0()
            .bg(hsla(0., 0., 0., 0.62))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(520.))
                    .p(px(22.))
                    .rounded(px(14.))
                    .bg(rgb(0x2a2a2a))
                    .border_1()
                    .border_color(rgb(0x444444))
                    .child(
                        div()
                            .text_size(px(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("欢迎使用 ai-tool console"),
                    )
                    .child(
                        div()
                            .mt(px(5.))
                            .text_size(px(11.5))
                            .text_color(rgb(p().muted))
                            .child("本机 AI 工具执行面的只读控制台"),
                    )
                    .child(
                        div()
                            .mt(px(16.))
                            .flex()
                            .flex_col()
                            .gap(px(10.))
                            .child(guide_step(
                                "1",
                                "启动执行器",
                                "在终端运行 ai-tool serve --bind 127.0.0.1:8766 --no-event-file",
                            ))
                            .child(guide_step(
                                "2",
                                "查看调用",
                                "所有 /run 请求会出现在“调用”页，精确到秒。",
                            ))
                            .child(guide_step(
                                "3",
                                "保持只读",
                                "P0 不提供写操作；权限开关与审计在下一阶段接入。",
                            )),
                    )
                    .child(
                        div()
                            .mt(px(18.))
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(8.))
                            .child(
                                div()
                                    .id("guide-skip")
                                    .cursor_pointer()
                                    .px(px(10.))
                                    .py(px(6.))
                                    .rounded(px(6.))
                                    .text_size(px(11.))
                                    .text_color(rgb(p().muted))
                                    .child("跳过")
                                    .on_click(cx.listener(|this, _event, _window, cx| {
                                        this.show_guide = false;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("guide-start")
                                    .cursor_pointer()
                                    .px(px(12.))
                                    .py(px(6.))
                                    .rounded(px(6.))
                                    .bg(rgb(p().accent))
                                    .text_size(px(11.))
                                    .text_color(rgb(0x06202c))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("开始使用")
                                    .on_click(cx.listener(|this, _event, _window, cx| {
                                        this.show_guide = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }
}

fn guide_step(n: &'static str, title: &'static str, body: &'static str) -> impl IntoElement {
    div()
        .flex()
        .gap(px(9.))
        .child(
            div()
                .size(px(20.))
                .rounded(px(10.))
                .bg(rgb(0x333333))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(10.))
                .text_color(rgb(p().accent))
                .child(n),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                )
                .child(
                    div()
                        .mt(px(2.))
                        .text_size(px(10.5))
                        .text_color(rgb(p().muted))
                        .child(body),
                ),
        )
}

impl Render for Console {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.pending_bg {
            self.pending_bg = false;
            window.set_background_appearance(if self.settings.transparent_bg {
                WindowBackgroundAppearance::MicaBackdrop
            } else {
                WindowBackgroundAppearance::Opaque
            });
        }
        if self.pending_pin {
            self.pending_pin = false;
            set_topmost(window, self.pinned);
        }
        if self.settings.remember && !self.settings.center {
            let b = window.bounds();
            let x = f32::from(b.origin.x);
            let y = f32::from(b.origin.y);
            let w = f32::from(b.size.width);
            let h = f32::from(b.size.height);
            let changed = (x - self.settings.last_x).abs() > 2.0
                || (y - self.settings.last_y).abs() > 2.0
                || (w - self.settings.win_w).abs() > 2.0
                || (h - self.settings.win_h).abs() > 2.0;
            let due = self
                .bounds_saved
                .map(|t| t.elapsed().as_millis() > 600)
                .unwrap_or(true);
            if changed && due {
                self.settings.last_x = x;
                self.settings.last_y = y;
                self.settings.win_w = w;
                self.settings.win_h = h;
                self.persist();
                self.bounds_saved = Some(std::time::Instant::now());
            }
        }
        let body = if self.tab == 0 {
            div()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .p(px(12.))
                        .child(self.overview(cx)),
                )
                .child(self.inspector())
                .into_any_element()
        } else {
            let page = match self.tab {
                1 => self.features(cx).into_any_element(),
                2 => self.connection_page(cx).into_any_element(),
                3 => self.permissions().into_any_element(),
                4 => self.settings_view(cx).into_any_element(),
                _ => self.about().into_any_element(),
            };
            div()
                .flex_1()
                .min_h(px(0.))
                .p(px(12.))
                .overflow_y_scrollbar()
                .child(page)
                .into_any_element()
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgba(p().bg))
            .text_color(rgb(p().ink))
            .font_family("Segoe UI Variable Text")
            .child(self.titlebar(cx))
            .child(self.pagebar(window, cx))
            .child(body)
            .child(self.footer())
    }
}

fn short_path(path: &str) -> String {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= 64 {
        path.to_string()
    } else {
        format!(
            "…{}",
            chars[chars.len() - 63..].iter().collect::<String>()
        )
    }
}

fn display_time(ts: &str) -> String {
    if ts.len() >= 19 {
        format!("{} {}", &ts[..10], &ts[11..19])
    } else {
        ts.to_string()
    }
}

fn caption_button(area: WindowControlArea, icon: IconName, danger: bool) -> impl IntoElement {
    div()
        .w(px(46.))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .window_control_area(area)
        .text_color(if danger { rgb(0xffffff) } else { rgb(p().muted) })
        .hover(move |style| {
            if danger {
                style.bg(rgb(0xc42b1c)).text_color(rgb(0xffffff))
            } else {
                style.bg(rgb(p().hover)).text_color(rgb(p().ink))
            }
        })
        .child(Icon::new(icon).small())
}

fn link_button(label: &'static str, url: &'static str) -> impl IntoElement {
    div()
        .id(url)
        .cursor_pointer()
        .px(px(8.))
        .py(px(4.))
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(p().stroke))
        .text_size(px(10.5))
        .text_color(rgb(p().accent))
        .hover(|style| style.bg(rgb(p().hover)))
        .on_click(move |_, _, _| {
            let _ = webbrowser::open(url);
        })
        .child(label)
}

#[cfg(windows)]
fn set_topmost(window: &mut Window, pinned: bool) {
    use raw_window_handle::RawWindowHandle;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE,
    };
    let Ok(handle) = <Window as raw_window_handle::HasWindowHandle>::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let hwnd = HWND(handle.hwnd.get() as *mut _);
    let insert_after = if pinned { HWND_TOPMOST } else { HWND_NOTOPMOST };
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            Some(insert_after),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE,
        )
    };
}

#[cfg(not(windows))]
fn set_topmost(_: &mut Window, _: bool) {}

fn call_from_json(item: &serde_json::Value) -> Call {
    Call {
        ts: item
            .get("ts")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        tool: item
            .get("tool")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string(),
        args: item
            .get("args")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        ok: item.get("ok").and_then(|v| v.as_bool()).unwrap_or(false),
        code: item.get("code").and_then(|v| v.as_i64()).unwrap_or(-1) as i32,
        ms: item
            .get("duration_ms")
            .and_then(|v| v.as_u64())
            .unwrap_or(0),
        error: item
            .get("error_class")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
    }
}

fn fetch_events(addr: &str) -> Option<(Vec<Call>, bool)> {
    let response = ureq::get(&format!("http://{addr}/events"))
        .timeout(Duration::from_millis(700))
        .call()
        .ok();
    let Some(response) = response else {
        return Some((Vec::new(), false));
    };
    let body = response.into_string().ok()?;
    let value: serde_json::Value = serde_json::from_str(&body).ok()?;
    let online = value.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let calls = value
        .get("events")
        .and_then(|v| v.as_array())
        .map(|items| items.iter().map(call_from_json).collect())
        .unwrap_or_default();
    Some((calls, online))
}

fn read_event_file(path: &str) -> Vec<Call> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut calls: Vec<Call> = text
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .map(|item| call_from_json(&item))
        .collect();
    if calls.len() > 2000 {
        calls.drain(..calls.len() - 2000);
    }
    calls
}

fn fetch_health(addr: &str) -> Option<(u32, u64)> {
    let started = std::time::Instant::now();
    let response = ureq::get(&format!("http://{addr}/health"))
        .timeout(Duration::from_millis(700))
        .call()
        .ok()?;
    let body = response.into_string().ok()?;
    let value: serde_json::Value = serde_json::from_str(&body).ok()?;
    let pid = value.get("pid").and_then(|v| v.as_u64())? as u32;
    Some((pid, started.elapsed().as_millis() as u64))
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
        gpui_kit::init(cx);
        if std::env::args().any(|arg| arg == "--fix-firewall") {
            add_firewall_rule();
        }
        gpui_kit::component::theme::Theme::change(
            gpui_kit::component::theme::ThemeMode::Dark,
            None,
            cx,
        );
        let quiet = std::env::var_os("AI_TOOL_GUI_NO_ACTIVATE").is_some();
        let win = load_settings();
        let win_w = px(win.win_w.max(800.0));
        let win_h = px(win.win_h.max(600.0));
        let place = if win.remember && !win.center && win.last_x != 0.0 && win.last_y != 0.0 {
            Some(WindowBounds::Windowed(Bounds {
                origin: point(px(win.last_x), px(win.last_y)),
                size: size(win_w, win_h),
            }))
        } else if win.center {
            cx.displays().first().map(|display| {
                let b = display.bounds();
                WindowBounds::Windowed(Bounds {
                    origin: point(
                        b.origin.x + (b.size.width - win_w) / 2.0,
                        b.origin.y + (b.size.height - win_h) / 2.0,
                    ),
                    size: size(win_w, win_h),
                })
            })
        } else {
            None
        };
        let (handle, _) = gpui_kit::open_window(
            WindowOptions {
                window_bounds: place,
                titlebar: Some(TitlebarOptions {
                    title: None,
                    appears_transparent: true,
                    ..Default::default()
                }),
                app_owns_titlebar_drag: true,
                ..Default::default()
            },
            cx,
            |window, cx| {
                window.set_window_title("ai-tool console");
                if !quiet {
                    window.activate_window();
                }
                cx.new(Console::new)
            },
        )
        .expect("open window");
        cx.spawn(async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;
            if !quiet {
                let _ = handle.update(cx, |_, window, _| window.activate_window());
            }
        })
        .detach();
        if !quiet {
            cx.activate(true);
        }
    });
}
