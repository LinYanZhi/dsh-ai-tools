use std::time::Duration;

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

const BG: u32 = 0x202020;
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
        sub: "find / stat / fingerprint / search",
        desc: "查找文件、读取详情、计算指纹、搜索文本内容。",
        example: "ai-tool files find --root C:\\workspace --name .md",
    },
    Feature {
        name: "download",
        title: "下载与校验",
        kind: "read",
        sub: "start / hash",
        desc: "后台下载文件，并计算 SHA-256 校验值。",
        example: "ai-tool download start --url <url> --out <file>",
    },
    Feature {
        name: "memory",
        title: "记忆库",
        kind: "write",
        sub: "add / search / list / archive",
        desc: "写入、检索、列出和归档跨会话记忆。",
        example: "ai-tool memory search --query <text>",
    },
    Feature {
        name: "ocr",
        title: "文字识别",
        kind: "read",
        sub: "window / image",
        desc: "识别指定窗口或图片中的文字及坐标。",
        example: "ai-tool ocr image --path <png>",
    },
    Feature {
        name: "desktop",
        title: "桌面控制",
        kind: "danger",
        sub: "windows / screenshot / focus / uia / click",
        desc: "枚举窗口、截图、聚焦、读取 UIA 控件并点击。",
        example: "ai-tool desktop windows",
    },
    Feature {
        name: "browser",
        title: "浏览器控制",
        kind: "danger",
        sub: "tabs / open / navigate / screenshot / click",
        desc: "通过 CDP 管理标签页、导航、截图和点击。",
        example: "ai-tool browser tabs --port 9222",
    },
    Feature {
        name: "archive",
        title: "压缩与解压",
        kind: "write",
        sub: "zip / unzip",
        desc: "创建 ZIP，并安全解压到指定目录。",
        example: "ai-tool archive zip --root <dir> --out <zip>",
    },
    Feature {
        name: "proxy",
        title: "系统代理",
        kind: "read",
        sub: "status",
        desc: "只读 Windows 系统代理开关、地址和 PAC。",
        example: "ai-tool proxy status",
    },
    Feature {
        name: "dsh",
        title: "DSH 会话",
        kind: "write",
        sub: "list / rename",
        desc: "列出本机 DSH 会话，或重命名会话。",
        example: "ai-tool dsh list --home dsh0",
    },
    Feature {
        name: "shell",
        title: "原生命令",
        kind: "danger",
        sub: "raw cmd.exe（仅 --allow-shell）",
        desc: "执行 cmd.exe；serve 默认不开放，需显式开关。",
        example: "ai-tool shell --cmd \"echo hi\"",
    },
    Feature {
        name: "serve",
        title: "远程执行器",
        kind: "danger",
        sub: "health / events / run",
        desc: "本地 HTTP 执行器，token 鉴权 + 子命令白名单。",
        example: "ai-tool serve --bind 127.0.0.1:8766 --no-event-file",
    },
    Feature {
        name: "update",
        title: "自更新",
        kind: "danger",
        sub: "SHA-256 / setup / restart",
        desc: "下载新 exe、校验 SHA-256，再通过 setup 替换。",
        example: "ai-tool update --url <exe> --sha256 <hash>",
    },
    Feature {
        name: "ai-tool-flclash",
        title: "FlClash 适配器",
        kind: "adapter",
        sub: "status / subscriptions / nodes",
        desc: "独立只读适配器，读取 FlClash 订阅与节点。",
        example: "ai-tool-flclash status",
    },
];

struct Console {
    tab: usize,
    calls: Vec<Call>,
    online: bool,
    selected: Option<usize>,
    pinned: bool,
    show_guide: bool,
    local_ip: String,
}

impl Console {
    fn new(cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(900))
                .await;
            let fetched = cx
                .background_executor()
                .spawn(async move { fetch_events() })
                .await;
            if this
                .update(cx, |this, cx| {
                    if let Some((calls, online)) = fetched {
                        this.calls = calls;
                        this.online = online;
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
            selected: None,
            pinned: false,
            show_guide: std::env::var("AI_TOOL_GUI_SKIP_GUIDE").is_err(),
            local_ip: local_ip_address::local_ip()
                .map(|ip| ip.to_string())
                .unwrap_or_else(|_| "不可用".into()),
        }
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
            .border_color(rgb(0x343434))
            .bg(rgb(PANEL))
            .child(div().text_size(px(11.)).text_color(rgb(MUTED)).child(label))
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
                    .text_color(rgb(DIM))
                    .child(sub),
            )
    }

    fn nav_item(
        &self,
        index: usize,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.tab == index;
        div()
            .id(("nav", index))
            .h(px(38.))
            .mx(px(8.))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(9.))
            .rounded(px(7.))
            .cursor_pointer()
            .text_size(px(12.5))
            .text_color(if active { rgb(INK) } else { rgb(MUTED) })
            .when(active, |el| el.bg(rgb(0x2d2d2d)))
            .hover(|style| style.bg(rgb(0x282828)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.tab = index;
                cx.notify();
            }))
            .child(
                div()
                    .w(px(3.))
                    .h(px(15.))
                    .rounded(px(2.))
                    .bg(rgb(if active { ACCENT } else { 0x1b1b1b })),
            )
            .child(label)
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(188.))
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(0x1b1b1b))
            .border_r_1()
            .border_color(rgb(0x2d2d2d))
            .child(
                div()
                    .h(px(58.))
                    .px(px(14.))
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .child(
                        div()
                            .size(px(28.))
                            .rounded(px(8.))
                            .bg(rgb(ACCENT))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(0x06202c))
                            .font_weight(FontWeight::BOLD)
                            .child("ai"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("ai-tool"),
                            )
                            .child(
                                div()
                                    .text_size(px(9.))
                                    .text_color(rgb(DIM))
                                    .child("CONSOLE"),
                            ),
                    ),
            )
            .child(
                div()
                    .mt(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(self.nav_item(0, "概览", cx))
                    .child(self.nav_item(1, "功能", cx))
                    .child(self.nav_item(2, "调用", cx))
                    .child(self.nav_item(3, "连接", cx))
                    .child(self.nav_item(4, "权限", cx))
                    .child(self.nav_item(5, "关于", cx)),
            )
            .child(div().flex_1())
            .child(
                div()
                    .p(px(14.))
                    .border_t_1()
                    .border_color(rgb(0x2d2d2d))
                    .child(
                        div()
                            .text_size(px(9.))
                            .text_color(rgb(DIM))
                            .child("MEMORY ONLY")
                            .child(
                                div()
                                    .mt(px(4.))
                                    .text_size(px(9.5))
                                    .text_color(rgb(DIM))
                                    .child("v0.1.0 · GPUI"),
                            )
                            .child(
                                div()
                                    .mt(px(2.))
                                    .text_size(px(9.5))
                                    .text_color(if self.online { rgb(GREEN) } else { rgb(CORAL) })
                                    .child(if self.online {
                                        "● serve 在线"
                                    } else {
                                        "● serve 离线"
                                    }),
                            ),
                    ),
            )
    }

    fn topbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .h(px(48.))
            .flex()
            .items_center()
            .px(px(20.))
            .border_b_1()
            .border_color(rgb(0x2d2d2d))
            .bg(rgb(HEADER))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(MUTED))
                    .child("本机执行面 · 只读观察"),
            )
            .child(div().flex_1())
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(DIM))
                    .border_1()
                    .border_color(rgb(0x3a3a3a))
                    .rounded(px(20.))
                    .px(px(8.))
                    .py(px(3.))
                    .child("MEMORY ONLY"),
            )
            .child(div().w(px(12.)))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(if self.online { rgb(GREEN) } else { rgb(CORAL) })
                    .child(if self.online {
                        "● serve 在线"
                    } else {
                        "● serve 离线"
                    }),
            )
            .child(div().w(px(12.)))
            .child(
                div()
                    .id("pin")
                    .cursor_pointer()
                    .text_size(px(10.5))
                    .text_color(if self.pinned { rgb(ACCENT) } else { rgb(MUTED) })
                    .border_1()
                    .border_color(if self.pinned {
                        rgb(0x3a6b82)
                    } else {
                        rgb(0x3a3a3a)
                    })
                    .rounded(px(6.))
                    .px(px(8.))
                    .py(px(3.))
                    .on_click(cx.listener(|this, _event, window, cx| {
                        this.pinned = !this.pinned;
                        set_topmost(window, this.pinned);
                        cx.notify();
                    }))
                    .child(if self.pinned { "已置顶" } else { "置顶" }),
            )
    }

    fn table(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(0x333333))
            .bg(rgb(PANEL))
            .overflow_hidden()
            .child(
                div()
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .px(px(14.))
                    .gap(px(10.))
                    .bg(rgb(0x232323))
                    .text_size(px(10.))
                    .text_color(rgb(DIM))
                    .child(div().w(px(150.)).child("时间"))
                    .child(div().w(px(86.)).child("工具"))
                    .child(div().flex_1().child("参数"))
                    .child(div().w(px(54.)).child("状态"))
                    .child(div().w(px(58.)).child("耗时"))
                    .child(div().w(px(42.)).child("码")),
            )
            .children(self.calls.iter().enumerate().map(|(idx, call)| {
                let selected = self.selected == Some(idx);
                div()
                    .id(("call", idx))
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .px(px(14.))
                    .gap(px(10.))
                    .border_t_1()
                    .border_color(rgb(0x2d2d2d))
                    .text_size(px(11.5))
                    .when(selected, |el| el.bg(rgb(0x2d3a44)))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _event, _window, cx| {
                        this.selected = Some(idx);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w(px(150.))
                            .text_color(rgb(MUTED))
                            .child(display_time(&call.ts)),
                    )
                    .child(
                        div()
                            .w(px(86.))
                            .text_color(rgb(ACCENT))
                            .child(call.tool.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_color(rgb(MUTED))
                            .child(call.args.clone()),
                    )
                    .child(
                        div()
                            .w(px(54.))
                            .text_color(if call.ok {
                                rgb(GREEN)
                            } else if call.error == "denied" {
                                rgb(AMBER)
                            } else {
                                rgb(CORAL)
                            })
                            .child(if call.ok {
                                "成功"
                            } else if call.error == "denied" {
                                "拒绝"
                            } else {
                                "失败"
                            }),
                    )
                    .child(
                        div()
                            .w(px(58.))
                            .text_color(rgb(MUTED))
                            .child(format!("{} ms", call.ms)),
                    )
                    .child(
                        div()
                            .w(px(42.))
                            .text_color(rgb(DIM))
                            .child(call.code.to_string()),
                    )
            }))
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
            .border_color(rgb(0x343434))
            .bg(rgb(PANEL))
            .hover(|style| style.bg(rgb(0x2b2b2b)))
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
                                    .text_color(rgb(INK))
                                    .child(feature.title),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .text_color(rgb(DIM))
                                    .child(feature.name),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(rgb(color))
                            .border_1()
                            .border_color(rgb(0x3a3a3a))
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
                    .text_color(rgb(MUTED))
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
                    .bg(rgb(0x1e1e1e))
                    .text_size(px(9.5))
                    .text_color(rgb(DIM))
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
            .flex_1()
            .p(px(13.))
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(0x343434))
            .bg(rgb(PANEL))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child("耗时趋势"),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(DIM))
                            .child("最近 30 次 · 峰值/成功/拒绝"),
                    ),
            )
            .child(
                div()
                    .mt(px(12.))
                    .h(px(128.))
                    .flex()
                    .items_end()
                    .gap(px(3.))
                    .when(self.calls.is_empty(), |el| {
                        el.items_center().justify_center().child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(DIM))
                                .child("暂无调用"),
                        )
                    })
                    .children(bars.map(|call| {
                        let height = (call.ms as f32 / max as f32 * 118.0).max(3.0);
                        let color = if call.ok {
                            GREEN
                        } else if call.error == "denied" {
                            AMBER
                        } else {
                            CORAL
                        };
                        div()
                            .w(px(10.))
                            .h(px(height))
                            .rounded(px(2.))
                            .bg(rgb(color))
                    })),
            )
    }

    fn summary_panel(&self) -> impl IntoElement {
        let total = self.calls.len().max(1);
        let ok = self.calls.iter().filter(|c| c.ok).count();
        let denied = self
            .calls
            .iter()
            .filter(|c| !c.ok && c.error == "denied")
            .count();
        let failed = total.saturating_sub(ok + denied);
        let row = |label: &'static str, n: usize, color: u32| {
            div()
                .mt(px(8.))
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .text_size(px(11.))
                        .child(div().text_color(rgb(MUTED)).child(label))
                        .child(div().text_color(rgb(color)).child(format!("{n}"))),
                )
                .child(
                    div()
                        .mt(px(3.))
                        .h(px(3.))
                        .rounded(px(2.))
                        .bg(rgb(0x1e1e1e))
                        .child(
                            div()
                                .h(px(3.))
                                .rounded(px(2.))
                                .bg(rgb(color))
                                .w(px((n as f32 / total as f32 * 100.0).max(2.))),
                        ),
                )
        };
        div()
            .w(px(250.))
            .p(px(13.))
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(0x343434))
            .bg(rgb(PANEL))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .child("状态分布"),
            )
            .child(row("成功", ok, GREEN))
            .child(row("拒绝", denied, AMBER))
            .child(row("失败", failed, CORAL))
    }

    fn overview(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ok = self.calls.iter().filter(|c| c.ok).count();
        let denied = self
            .calls
            .iter()
            .filter(|c| !c.ok && c.error == "denied")
            .count();
        let avg = if self.calls.is_empty() {
            0
        } else {
            self.calls.iter().map(|c| c.ms).sum::<u64>() / self.calls.len() as u64
        };
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .child(
                                div()
                                    .text_size(px(24.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("概览"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb(MUTED))
                                    .child("本次 serve 会话 · 仅内存 · 不写历史"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(DIM))
                            .child("自动刷新 0.9s"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(12.))
                    .child(self.card("调用总数", self.calls.len().to_string(), "本次会话", ACCENT))
                    .child(self.card(
                        "成功率",
                        format!(
                            "{:.1}%",
                            if self.calls.is_empty() {
                                100.0
                            } else {
                                ok as f32 * 100.0 / self.calls.len() as f32
                            }
                        ),
                        "成功 / 失败",
                        GREEN,
                    ))
                    .child(self.card("平均耗时", format!("{} ms", avg), "本次会话", AMBER))
                    .child(self.card("拒绝", denied.to_string(), "权限或白名单", CORAL)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(14.))
                    .child(self.chart_panel())
                    .child(self.summary_panel()),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .child("最近调用"),
            )
            .child(self.table(cx))
    }

    fn features(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("功能"),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(rgb(MUTED))
                    .child("点击卡片复制示例 · 核心工具 / 子功能 / 适配器"),
            )
            .child(
                div().flex().flex_wrap().gap(px(12.)).children(
                    FEATURES
                        .iter()
                        .copied()
                        .map(|feature| self.feature_card(feature, cx)),
                ),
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
                    .text_color(rgb(MUTED))
                    .child("精确到秒 · 参数已脱敏 · 点击行查看详情"),
            )
            .child(self.table(cx))
            .when_some(detail, |el, call| {
                el.child(
                    div()
                        .p(px(12.))
                        .rounded(px(10.))
                        .bg(rgb(PANEL))
                        .border_1()
                        .border_color(rgb(0x343434))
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
                                .text_color(rgb(MUTED))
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
            .child(div().text_size(px(11.5)).text_color(rgb(MUTED)).child("本机执行器端点、网络地址与远程入口"))
            .child(
                div().flex().gap(px(14.))
                    .child(div().flex_1().p(px(14.)).rounded(px(10.)).bg(rgb(PANEL)).border_1().border_color(rgb(0x343434))
                        .child(div().flex().items_center().justify_between().child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child("serve"))
                            .child(div().text_size(px(10.5)).text_color(if self.online { rgb(GREEN) } else { rgb(CORAL) }).child(if self.online { "在线" } else { "离线" })))
                        .children(rows.iter().map(|(k, v)| div().mt(px(6.)).flex().justify_between().text_size(px(11.)).child(div().text_color(rgb(MUTED)).child(*k)).child(div().text_color(rgb(INK)).child(v.clone()))))
                        .child(div().mt(px(10.)).p(px(8.)).rounded(px(6.)).bg(rgb(0x1e1e1e)).text_size(px(9.5)).text_color(rgb(DIM)).child("ai-tool serve --bind 127.0.0.1:8766 --no-event-file")))
                    .child(div().w(px(290.)).p(px(14.)).rounded(px(10.)).bg(rgb(PANEL)).border_1().border_color(rgb(0x343434))
                        .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child("远程访问"))
                        .child(div().mt(px(8.)).text_size(px(11.)).text_color(rgb(MUTED)).child("默认不开放公网。需要远程时由部署包启动 frpc，再把公网地址填到节点配置。"))
                        .child(div().mt(px(8.)).text_size(px(10.5)).text_color(rgb(DIM)).child("本机 GUI 不持有 token，也不直接执行命令。"))
                        .child(div().mt(px(12.)).text_size(px(10.5)).text_color(rgb(AMBER)).child("P0：只读观察"))),
            )
            .child(div().p(px(12.)).rounded(px(10.)).bg(rgb(PANEL)).border_1().border_color(rgb(0x343434))
                .child(div().text_size(px(11.)).text_color(rgb(MUTED)).child("提示：连接页只展示端点与健康状态；启停 serve、修改端口和 frpc 配置属于下一阶段。"))
            )
    }

    fn permissions(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(div().text_size(px(24.)).font_weight(FontWeight::SEMIBOLD).child("权限"))
            .child(div().text_size(px(11.5)).text_color(rgb(MUTED)).child("当前只读视图 · 开关与审计在下一阶段接入"))
            .child(
                div().flex().gap(px(14.))
                    .child(div().flex_1().p(px(14.)).rounded(px(10.)).bg(rgb(PANEL)).border_1().border_color(rgb(0x343434))
                        .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child("serve 白名单"))
                        .child(div().mt(px(8.)).text_size(px(11.5)).text_color(rgb(GREEN)).child("files · download · memory · ocr · desktop · browser · archive · proxy · dsh · update")))
                    .child(div().flex_1().p(px(14.)).rounded(px(10.)).bg(rgb(PANEL)).border_1().border_color(rgb(0x343434))
                        .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child("危险能力"))
                        .child(div().mt(px(8.)).text_size(px(11.5)).text_color(rgb(CORAL)).child("shell 仅 --allow-shell 开放；GUI 永不直接执行"))),
            )
            .child(div().p(px(14.)).rounded(px(10.)).bg(rgb(PANEL)).border_1().border_color(rgb(0x343434))
                .child(div().text_size(px(12.)).text_color(rgb(MUTED)).child("P0 只读：不提供权限开关、不重启服务、不保存历史。下一阶段才加入二次确认与审计。")))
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
                    .text_color(rgb(MUTED))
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
                            .bg(rgb(PANEL))
                            .border_1()
                            .border_color(rgb(0x343434))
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
                                    .text_color(rgb(DIM))
                                    .child("Windows execution plane"),
                            )
                            .children(rows.iter().map(|(k, v)| {
                                div()
                                    .mt(px(5.))
                                    .flex()
                                    .justify_between()
                                    .text_size(px(11.))
                                    .child(div().text_color(rgb(MUTED)).child(*k))
                                    .child(div().text_color(rgb(INK)).child(*v))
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
                            .bg(rgb(PANEL))
                            .border_1()
                            .border_color(rgb(0x343434))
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
                                    .text_color(rgb(MUTED))
                                    .child("Argus 0.7.0（Ray-lea/Argus）"),
                            )
                            .child(
                                div()
                                    .mt(px(3.))
                                    .text_size(px(10.5))
                                    .text_color(rgb(DIM))
                                    .child("原生 Rust + GPUI 任务管理器"),
                            )
                            .child(
                                div()
                                    .mt(px(3.))
                                    .text_size(px(10.5))
                                    .text_color(rgb(DIM))
                                    .child("仅参考设计 token 与布局，不复制 AGPL 代码"),
                            ),
                    ),
            )
            .child(
                div()
                    .p(px(12.))
                    .rounded(px(10.))
                    .bg(rgb(PANEL))
                    .border_1()
                    .border_color(rgb(0x343434))
                    .child(div().text_size(px(11.)).text_color(rgb(MUTED)).child(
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
                            .text_color(rgb(MUTED))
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
                                    .text_color(rgb(MUTED))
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
                                    .bg(rgb(ACCENT))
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
                .text_color(rgb(ACCENT))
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
                        .text_color(rgb(MUTED))
                        .child(body),
                ),
        )
}

impl Render for Console {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = match self.tab {
            0 => self.overview(cx).into_any_element(),
            1 => self.features(cx).into_any_element(),
            2 => self.calls(cx).into_any_element(),
            3 => self.connection().into_any_element(),
            4 => self.permissions().into_any_element(),
            _ => self.about().into_any_element(),
        };
        let mut root = div()
            .size_full()
            .flex()
            .bg(rgb(BG))
            .text_color(rgb(INK))
            .font_family("Segoe UI Variable Text")
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .child(self.topbar(cx))
                    .child(div().flex_1().p(px(20.)).child(page)),
            );
        if self.show_guide {
            root = root.child(self.guide(cx));
        }
        root
    }
}

fn display_time(ts: &str) -> String {
    if ts.len() >= 19 {
        format!("{} {}", &ts[..10], &ts[11..19])
    } else {
        ts.to_string()
    }
}

fn link_button(label: &'static str, url: &'static str) -> impl IntoElement {
    div()
        .id(url)
        .cursor_pointer()
        .px(px(8.))
        .py(px(4.))
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(0x3a3a3a))
        .text_size(px(10.5))
        .text_color(rgb(ACCENT))
        .hover(|style| style.bg(rgb(0x2b2b2b)))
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

fn fetch_events() -> Option<(Vec<Call>, bool)> {
    let response = ureq::get("http://127.0.0.1:8766/events")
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
        .map(|items| {
            items
                .iter()
                .map(|item| Call {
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
                })
                .collect()
        })
        .unwrap_or_default();
    Some((calls, online))
}

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        let (handle, _) = gpui_kit::open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("ai-tool console".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            cx,
            |window, cx| {
                window.activate_window();
                cx.new(Console::new)
            },
        )
        .expect("open window");
        cx.spawn(async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;
            let _ = handle.update(cx, |_, window, _| window.activate_window());
        })
        .detach();
        cx.activate(true);
    });
}
