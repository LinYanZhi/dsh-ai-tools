//! ai-tool-gui: read-only local console for ai-tool serve calls.

use std::time::{Duration, Instant};

use ai_tool_events::CallEvent;
use eframe::egui;
use eframe::egui::{Color32, RichText};

const TOOLS: &[(&str, &str, &str, &str)] = &[
    ("files", "read", "文件查找、信息、指纹、内容搜索", "files"),
    ("download", "read", "下载与 SHA-256 校验", "download"),
    ("memory", "write", "记忆写入、检索、归档", "memory"),
    ("ocr", "read", "窗口 / 图片 OCR", "ocr"),
    ("desktop", "danger", "窗口、截图、UIA、点击", "desktop"),
    ("browser", "danger", "CDP 标签页、导航、点击", "browser"),
    ("archive", "write", "ZIP 打包与安全解压", "archive"),
    ("proxy", "read", "Windows 系统代理状态", "proxy"),
    ("dsh", "write", "本机 DSH 会话列表 / 改名", "dsh"),
    ("shell", "danger", "原生命令（仅 --allow-shell）", "shell"),
    ("serve", "danger", "HTTP 执行器", "serve"),
    ("update", "danger", "SHA-256 校验 + 自更新", "update"),
];

const ALLOWED: &[&str] = &[
    "describe", "files", "download", "memory", "ocr", "desktop", "browser", "dsh", "update",
    "proxy", "archive",
];

#[derive(Default)]
struct Stats {
    calls: usize,
    ok: usize,
    failed: usize,
    denied: usize,
    avg_ms: u64,
    max_ms: u64,
}

struct App {
    tab: Tab,
    events: Vec<CallEvent>,
    last_load: Instant,
    last_health: Instant,
    serve_up: bool,
    serve_pid: Option<u64>,
    filter: String,
    selected: Option<usize>,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Tab {
    Overview,
    Tools,
    Calls,
    Permissions,
}

impl Default for Tab {
    fn default() -> Self {
        Tab::Overview
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_cjk_font(&cc.egui_ctx);
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(16, 18, 24);
        visuals.window_fill = Color32::from_rgb(22, 25, 33);
        visuals.faint_bg_color = Color32::from_rgb(28, 32, 42);
        visuals.extreme_bg_color = Color32::from_rgb(12, 14, 19);
        cc.egui_ctx.set_visuals(visuals);
        Self {
            tab: Tab::Overview,
            events: Vec::new(),
            last_load: Instant::now() - Duration::from_secs(10),
            last_health: Instant::now() - Duration::from_secs(10),
            serve_up: false,
            serve_pid: None,
            filter: String::new(),
            selected: None,
        }
    }

    fn refresh(&mut self) {
        if self.last_load.elapsed() >= Duration::from_millis(800) {
            self.events = ai_tool_events::load_recent(3000);
            self.last_load = Instant::now();
        }
        if self.last_health.elapsed() >= Duration::from_secs(3) {
            let health = ureq::get("http://127.0.0.1:8766/health")
                .timeout(Duration::from_millis(700))
                .call();
            match health {
                Ok(response) => {
                    self.serve_up = true;
                    self.serve_pid = response.into_string().ok().and_then(|body| {
                        serde_json::from_str::<serde_json::Value>(&body)
                            .ok()
                            .and_then(|v| v.get("pid").and_then(|p| p.as_u64()))
                    });
                }
                Err(_) => {
                    self.serve_up = false;
                    self.serve_pid = None;
                }
            }
            self.last_health = Instant::now();
        }
    }

    fn stats(&self) -> Stats {
        let mut s = Stats::default();
        let mut total_ms = 0u64;
        for e in &self.events {
            s.calls += 1;
            total_ms += e.duration_ms;
            s.max_ms = s.max_ms.max(e.duration_ms);
            if e.ok {
                s.ok += 1;
            } else if e.error_class == "denied" {
                s.denied += 1;
            } else {
                s.failed += 1;
            }
        }
        if s.calls > 0 {
            s.avg_ms = total_ms / s.calls as u64;
        }
        s
    }

    fn filtered(&self) -> Vec<&CallEvent> {
        let q = self.filter.trim().to_ascii_lowercase();
        let mut items: Vec<&CallEvent> = self
            .events
            .iter()
            .rev()
            .filter(|e| {
                q.is_empty()
                    || e.tool.to_ascii_lowercase().contains(&q)
                    || e.args.to_ascii_lowercase().contains(&q)
            })
            .collect();
        if items.len() > 500 {
            items.truncate(500);
        }
        items
    }

    fn header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.heading(RichText::new("ai-tool").size(22.0).strong());
                ui.label(RichText::new("console").color(Color32::from_rgb(130, 140, 160)));
                ui.add_space(20.0);
                for (tab, label) in [
                    (Tab::Overview, "概览"),
                    (Tab::Tools, "工具"),
                    (Tab::Calls, "调用"),
                    (Tab::Permissions, "权限"),
                ] {
                    if ui.selectable_label(self.tab == tab, label).clicked() {
                        self.tab = tab;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (dot, text) = if self.serve_up {
                        (Color32::from_rgb(70, 200, 140), "serve 在线")
                    } else {
                        (Color32::from_rgb(230, 100, 100), "serve 离线")
                    };
                    ui.label(RichText::new("●").color(dot));
                    ui.label(RichText::new(text).color(Color32::from_rgb(150, 160, 180)));
                });
            });
            ui.add_space(8.0);
        });
    }

    fn footer(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("footer").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .small()
                        .color(Color32::from_rgb(120, 130, 150)),
                );
                ui.separator();
                ui.label(
                    RichText::new(format!("事件 {}", self.events.len()))
                        .small()
                        .color(Color32::from_rgb(120, 130, 150)),
                );
                ui.separator();
                ui.label(
                    RichText::new(ai_tool_events::events_path().display().to_string())
                        .small()
                        .color(Color32::from_rgb(90, 100, 120)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(pid) = self.serve_pid {
                        ui.label(
                            RichText::new(format!("pid {pid}"))
                                .small()
                                .color(Color32::from_rgb(120, 130, 150)),
                        );
                    }
                    ui.label(
                        RichText::new("只读控制台")
                            .small()
                            .color(Color32::from_rgb(120, 130, 150)),
                    );
                });
            });
            ui.add_space(4.0);
        });
    }

    fn overview(&mut self, ui: &mut egui::Ui) {
        let s = self.stats();
        let rate = if s.calls == 0 {
            100.0
        } else {
            s.ok as f32 * 100.0 / s.calls as f32
        };
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            card(
                ui,
                "调用总数",
                &s.calls.to_string(),
                Color32::from_rgb(90, 170, 255),
            );
            card(
                ui,
                "成功率",
                &format!("{rate:.1}%"),
                Color32::from_rgb(70, 200, 140),
            );
            card(
                ui,
                "平均耗时",
                &format!("{} ms", s.avg_ms),
                Color32::from_rgb(230, 180, 90),
            );
            card(
                ui,
                "拒绝",
                &s.denied.to_string(),
                Color32::from_rgb(230, 110, 110),
            );
        });
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.heading(RichText::new("最近调用").size(18.0));
            ui.label(
                RichText::new("来自 serve 的 /run")
                    .small()
                    .color(Color32::from_rgb(120, 130, 150)),
            );
        });
        ui.add_space(6.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(430.0)
                .show(ui, |ui| {
                    egui::Grid::new("overview_calls")
                        .striped(true)
                        .num_columns(4)
                        .show(ui, |ui| {
                            ui.label(RichText::new("时间").strong());
                            ui.label(RichText::new("工具").strong());
                            ui.label(RichText::new("状态").strong());
                            ui.label(RichText::new("耗时").strong());
                            ui.end_row();
                            for e in self.events.iter().rev().take(14) {
                                ui.label(time_of(&e.ts));
                                ui.monospace(&e.tool);
                                status_label(ui, e);
                                ui.label(format!("{} ms", e.duration_ms));
                                ui.end_row();
                            }
                        });
                    if self.events.is_empty() {
                        ui.add_space(20.0);
                        ui.label(
                            RichText::new("还没有调用记录。运行一次 serve 请求后这里会出现。")
                                .color(Color32::from_rgb(130, 140, 160)),
                        );
                    }
                });
        });
    }

    fn tools(&mut self, ui: &mut egui::Ui) {
        let mut last: std::collections::HashMap<&str, &CallEvent> =
            std::collections::HashMap::new();
        for e in &self.events {
            last.insert(e.tool.as_str(), e);
        }
        ui.add_space(6.0);
        ui.label(RichText::new("工具清单与最近使用情况").color(Color32::from_rgb(150, 160, 180)));
        ui.add_space(8.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("tool_table")
                    .striped(true)
                    .num_columns(5)
                    .show(ui, |ui| {
                        for h in ["工具", "权限", "说明", "最近状态", "最近耗时"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for (name, danger, desc, _) in TOOLS {
                            ui.monospace(*name);
                            danger_label(ui, danger);
                            ui.label(*desc);
                            match last.get(name) {
                                Some(e) => status_label(ui, e),
                                None => {
                                    ui.label(
                                        RichText::new("未调用")
                                            .color(Color32::from_rgb(110, 120, 140)),
                                    );
                                }
                            }
                            match last.get(name) {
                                Some(e) => {
                                    ui.label(format!("{} ms", e.duration_ms));
                                }
                                None => {
                                    ui.label("—");
                                }
                            }
                            ui.end_row();
                        }
                    });
            });
        });
    }

    fn calls(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("过滤");
            ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .hint_text("工具名 / 参数 / 错误")
                    .desired_width(320.0),
            );
            ui.label(
                RichText::new("最多显示 500 条")
                    .small()
                    .color(Color32::from_rgb(120, 130, 150)),
            );
        });
        ui.add_space(8.0);
        let items: Vec<CallEvent> = self.filtered().into_iter().cloned().collect();
        egui::Frame::group(ui.style()).show(ui, |ui| {
            egui::ScrollArea::both()
                .max_height(500.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Grid::new("calls_table")
                        .striped(true)
                        .num_columns(5)
                        .show(ui, |ui| {
                            for h in ["时间", "工具", "参数", "状态", "耗时"] {
                                ui.label(RichText::new(h).strong());
                            }
                            ui.end_row();
                            for (idx, e) in items.iter().enumerate() {
                                let selected = self.selected == Some(idx);
                                if ui.selectable_label(selected, time_of(&e.ts)).clicked() {
                                    self.selected = Some(idx);
                                }
                                ui.monospace(&e.tool);
                                ui.label(if e.args.is_empty() { "—" } else { &e.args });
                                status_label(ui, e);
                                ui.label(format!("{} ms", e.duration_ms));
                                ui.end_row();
                            }
                        });
                });
        });
        if let Some(idx) = self.selected {
            if let Some(e) = items.get(idx) {
                ui.add_space(8.0);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading(RichText::new("调用详情").size(16.0));
                        status_label(ui, e);
                    });
                    ui.monospace(format!("tool: {}", e.tool));
                    ui.monospace(format!(
                        "args: {}",
                        if e.args.is_empty() { "—" } else { &e.args }
                    ));
                    ui.monospace(format!(
                        "code: {}  duration: {} ms  error: {}",
                        e.code,
                        e.duration_ms,
                        if e.error_class.is_empty() {
                            "—"
                        } else {
                            &e.error_class
                        }
                    ));
                });
            }
        }
    }

    fn permissions(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.label(
            RichText::new("当前为只读视图；开关与重启在下一阶段接入。")
                .color(Color32::from_rgb(230, 180, 90)),
        );
        ui.add_space(10.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label(RichText::new("serve 白名单").strong());
            ui.add_space(4.0);
            for t in ALLOWED {
                ui.monospace(format!("  {t}"));
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new("shell")
                    .strong()
                    .color(Color32::from_rgb(230, 120, 120)),
            );
            ui.label("仅当 serve 启动时显式传入 --allow-shell 才可用。");
        });
        ui.add_space(10.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label(RichText::new("安全边界").strong());
            ui.label("• serve 默认绑定 127.0.0.1，token 鉴权");
            ui.label("• GUI 不直接执行命令；只读取调用记录与 health");
            ui.label("• 参数中的 --token / --password / --secret / --key 已脱敏");
            ui.label("• 事件文件：本地 JSONL，超过 8 MB 自动轮转");
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.refresh();
        self.header(ctx);
        self.footer(ctx);
        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Overview => self.overview(ui),
            Tab::Tools => self.tools(ui),
            Tab::Calls => self.calls(ui),
            Tab::Permissions => self.permissions(ui),
        });
    }
}

fn install_cjk_font(ctx: &egui::Context) {
    let candidates = [
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\Deng.ttf",
        r"C:\Windows\Fonts\msyh.ttc",
    ];
    for path in candidates {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let mut fonts = egui::FontDefinitions::default();
        fonts
            .font_data
            .insert("cjk".to_owned(), egui::FontData::from_owned(bytes).into());
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            if let Some(list) = fonts.families.get_mut(&family) {
                list.insert(0, "cjk".to_owned());
            }
        }
        ctx.set_fonts(fonts);
        return;
    }
}

fn card(ui: &mut egui::Ui, title: &str, value: &str, color: Color32) {
    egui::Frame::group(ui.style())
        .fill(Color32::from_rgb(22, 26, 34))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(190.0);
            ui.label(
                RichText::new(title)
                    .small()
                    .color(Color32::from_rgb(130, 140, 160)),
            );
            ui.label(RichText::new(value).size(24.0).strong().color(color));
        });
}

fn status_label(ui: &mut egui::Ui, e: &CallEvent) {
    let (text, color) = if e.ok {
        ("成功", Color32::from_rgb(70, 200, 140))
    } else if e.error_class == "denied" {
        ("拒绝", Color32::from_rgb(230, 180, 90))
    } else {
        ("失败", Color32::from_rgb(230, 100, 100))
    };
    ui.label(RichText::new(text).color(color));
}

fn danger_label(ui: &mut egui::Ui, danger: &str) {
    let (text, color) = match danger {
        "danger" => ("高危", Color32::from_rgb(230, 100, 100)),
        "write" => ("写入", Color32::from_rgb(230, 180, 90)),
        _ => ("只读", Color32::from_rgb(70, 200, 140)),
    };
    ui.label(RichText::new(text).color(color));
}

fn time_of(ts: &str) -> String {
    if ts.len() >= 19 {
        ts.get(11..19).unwrap_or(ts).to_string()
    } else {
        ts.to_string()
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("ai-tool console"),
        ..Default::default()
    };
    eframe::run_native(
        "ai-tool console",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
