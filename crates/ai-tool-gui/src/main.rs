use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

const BG: u32 = 0x202020;
const PANEL: u32 = 0x262626;
const INK: u32 = 0xf1f2f6;
const MUTED: u32 = 0xa9adbb;
const DIM: u32 = 0x6f7384;
const ACCENT: u32 = 0x4cc2ff;
const GREEN: u32 = 0x4fd18b;
const AMBER: u32 = 0xf4b446;
const CORAL: u32 = 0xff6a5c;

#[derive(Clone)]
struct Call {
    time: &'static str,
    tool: &'static str,
    args: &'static str,
    ok: bool,
    ms: u64,
}

struct Console {
    tab: usize,
    calls: Vec<Call>,
}

impl Console {
    fn new() -> Self {
        Self {
            tab: 0,
            calls: vec![
                Call {
                    time: "01:10:21",
                    tool: "proxy",
                    args: "proxy status",
                    ok: true,
                    ms: 61,
                },
                Call {
                    time: "01:10:21",
                    tool: "shell",
                    args: "shell --cmd echo x",
                    ok: false,
                    ms: 0,
                },
            ],
        }
    }

    fn tab(&self, index: usize, label: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.tab == index;
        div()
            .id(("tab", index))
            .h(px(38.))
            .px(px(12.))
            .flex()
            .items_center()
            .rounded(px(7.))
            .cursor_pointer()
            .text_size(px(13.))
            .text_color(if selected { rgb(INK) } else { rgb(MUTED) })
            .when(selected, |el| el.bg(rgb(0x2d2d2d)))
            .hover(|style| style.bg(rgb(0x2a2a2a)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.tab = index;
                cx.notify();
            }))
            .child(label)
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
            .min_w(px(160.))
            .p(px(14.))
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

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .h(px(56.))
            .flex()
            .items_center()
            .gap(px(22.))
            .px(px(18.))
            .border_b_1()
            .border_color(rgb(0x2d2d2d))
            .bg(rgb(0x1c1c1c))
            .child(
                div()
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
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(INK))
                            .child("ai-tool"),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(DIM))
                            .child("CONSOLE"),
                    ),
            )
            .child(self.tab(0, "概览", cx))
            .child(self.tab(1, "工具", cx))
            .child(self.tab(2, "调用", cx))
            .child(self.tab(3, "权限", cx))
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
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(GREEN))
                    .child("● serve 在线"),
            )
    }

    fn table(&self) -> impl IntoElement {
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
                    .gap(px(12.))
                    .bg(rgb(0x232323))
                    .text_size(px(10.))
                    .text_color(rgb(DIM))
                    .child(div().w(px(78.)).child("时间"))
                    .child(div().w(px(80.)).child("工具"))
                    .child(div().flex_1().child("参数"))
                    .child(div().w(px(60.)).child("状态"))
                    .child(div().w(px(60.)).child("耗时")),
            )
            .children(self.calls.iter().map(|call| {
                div()
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .px(px(14.))
                    .gap(px(12.))
                    .border_t_1()
                    .border_color(rgb(0x2d2d2d))
                    .text_size(px(11.5))
                    .child(div().w(px(78.)).text_color(rgb(MUTED)).child(call.time))
                    .child(div().w(px(80.)).text_color(rgb(ACCENT)).child(call.tool))
                    .child(div().flex_1().text_color(rgb(MUTED)).child(call.args))
                    .child(
                        div()
                            .w(px(60.))
                            .text_color(if call.ok { rgb(GREEN) } else { rgb(CORAL) })
                            .child(if call.ok { "成功" } else { "失败" }),
                    )
                    .child(
                        div()
                            .w(px(60.))
                            .text_color(rgb(MUTED))
                            .child(format!("{} ms", call.ms)),
                    )
            }))
    }

    fn overview(&self) -> impl IntoElement {
        let ok = self.calls.iter().filter(|c| c.ok).count();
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
                            .child("自动刷新 0.8s"),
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
                    .child(self.card("拒绝", "0".to_string(), "权限或白名单", CORAL)),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .child("最近调用"),
            )
            .child(self.table())
    }

    fn tools(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("工具"),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(rgb(MUTED))
                    .child("固定工具清单 · 权限等级 · 最近执行状态"),
            )
            .child(self.table())
    }

    fn calls(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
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
                    .child("实时事件 · 参数已脱敏 · 仅本次会话"),
            )
            .child(self.table())
    }

    fn permissions(&self) -> impl IntoElement {
        div().flex().flex_col().gap(px(14.))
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
}

impl Render for Console {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = match self.tab {
            0 => self.overview().into_any_element(),
            1 => self.tools().into_any_element(),
            2 => self.calls().into_any_element(),
            _ => self.permissions().into_any_element(),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BG))
            .text_color(rgb(INK))
            .font_family("Segoe UI Variable Text")
            .child(self.header(cx))
            .child(div().flex_1().p(px(18.)).child(page))
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        gpui_kit::open_window(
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
                cx.new(|_| Console::new())
            },
        )
        .expect("open window");
        cx.activate(true);
    });
}
