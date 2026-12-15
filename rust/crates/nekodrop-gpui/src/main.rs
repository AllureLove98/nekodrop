// SPDX-License-Identifier: GPL-2.0-only
#![windows_subsystem = "windows"]
use gpui::{prelude::*, *};
use nekodrop_core::{
    history::TransferHistory,
    persistence::{AppPaths, SettingsRepository},
};
use std::{f32::consts::TAU, time::Instant};
mod pages;
mod radar;
const BG: u32 = 0xf2f5f9;
const PANEL: u32 = 0xf8f9fb;
const CARD: u32 = 0xfdfdfd;
const INK: u32 = 0x191919;
const SUB: u32 = 0x595959;
const EDGE: u32 = 0xdfe1e4;
const TEAL: u32 = 0x0f766e;
const TINT: u32 = 0xe3efee;
const GREEN: u32 = 0x008000;
const RED: u32 = 0xc42b1c;
fn at(x: f32, y: f32, w: f32, h: f32) -> Div {
    div().absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h))
}
fn panel(x: f32, y: f32, w: f32, h: f32, r: f32, c: u32) -> Div {
    at(x, y, w, h)
        .bg(rgb(c))
        .rounded(px(r))
        .border_1()
        .border_color(rgb(EDGE))
}
fn label(t: impl Into<SharedString>, sz: f32, c: u32) -> Div {
    div()
        .text_size(px(sz))
        .line_height(px(sz + 5.))
        .text_color(rgb(c))
        .whitespace_nowrap()
        .child(t.into())
}
fn txt(x: f32, y: f32, w: f32, t: impl Into<SharedString>, sz: f32, c: u32) -> Div {
    at(x, y - 10., w, 20.)
        .flex()
        .items_center()
        .overflow_hidden()
        .child(label(t, sz, c))
}
fn center(x: f32, y: f32, w: f32, t: impl Into<SharedString>, sz: f32, c: u32) -> Div {
    txt(x - w / 2., y, w, t, sz, c).justify_center()
}
fn icon(x: f32, y: f32, t: &'static str, sz: f32, c: u32) -> Div {
    center(x, y, sz + 5., t, sz, c).font_family("Segoe Fluent Icons")
}
fn strong(d: Div) -> Div {
    d.font_weight(FontWeight::SEMIBOLD)
}
fn button(x: f32, y: f32, w: f32, h: f32, t: &'static str, primary: bool) -> Div {
    panel(x, y, w, h, 6., if primary { TEAL } else { 0xffffff })
        .border_color(rgb(if primary { TEAL } else { 0xd6d6d6 }))
        .flex()
        .items_center()
        .justify_center()
        .child(
            label(t, 12., if primary { 0xffffff } else { INK })
                .when(primary, |a| a.font_weight(FontWeight::SEMIBOLD)),
        )
}
fn click(
    d: Div,
    id: usize,
    cx: &mut Context<Ui>,
    f: impl Fn(&mut Ui, &mut Window, &mut Context<Ui>) + 'static,
) -> Stateful<Div> {
    d.id(("control", id))
        .cursor_pointer()
        .hover(|s| s.opacity(0.78))
        .on_click(cx.listener(move |s, _, w, c| {
            f(s, w, c);
            c.notify()
        }))
}
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Main,
    History,
    Settings,
    Wifi,
    Send,
}
use Page::*;
#[derive(Clone)]
struct Record {
    peer: String,
    name: String,
    detail: String,
    path: String,
    sent: bool,
    failed: bool,
    link: bool,
}
#[derive(Clone)]
struct Ui {
    page: Page,
    demo: bool,
    frozen: bool,
    mode: usize,
    tab: usize,
    banner: bool,
    folder: String,
    name: String,
    records: Vec<Record>,
    response: usize,
    start: Instant,
    scroll: ScrollHandle,
    frames: Option<Vec<Instant>>,
    sort: bool,
    accent: usize,
    hub: usize,
    tray: usize,
    offline: bool,
}
impl Ui {
    fn new(args: &[String]) -> Self {
        let has = |s: &str| args.iter().any(|v| v == s);
        let demo = !has("--local");
        let mut ui = Self {
            page: if has("--history") {
                History
            } else if has("--settings") {
                Settings
            } else if has("--wifi") {
                Wifi
            } else if has("--send") {
                Send
            } else {
                Main
            },
            demo,
            frozen: has("--snapshot"),
            mode: if has("--list") {
                1
            } else if has("--grid") {
                2
            } else {
                0
            },
            tab: 0,
            banner: demo,
            folder: String::new(),
            name: String::new(),
            records: vec![],
            response: if has("--receiving") { 1 } else { 0 },
            start: Instant::now(),
            scroll: ScrollHandle::new(),
            frames: (demo && has("--measure")).then(Vec::new),
            sort: false,
            accent: 2,
            hub: 0,
            tray: 0,
            offline: false,
        };
        if demo {
            ui.folder = r"E:\nekodrop".into();
            ui.name = "DESKTOP-Q2D2CN4".into();
            for (peer, name, detail, sent, failed, link) in [
                (
                    "iPhone",
                    "IMG_0042.jpg",
                    "来自 iPhone · Live Photo · 3.3 MB · 14:37",
                    false,
                    false,
                    false,
                ),
                (
                    "iPhone",
                    "b23.tv/BV1xx411c7mD",
                    "来自 iPhone · 14:37",
                    false,
                    false,
                    true,
                ),
                (
                    "MacBook Air",
                    "1 个视频",
                    "来自 MacBook Air · 14:37 · 传输未完成",
                    false,
                    true,
                    false,
                ),
                (
                    "iPad Pro",
                    "Plan.pdf",
                    "发送到 iPad Pro · 1.2 MB · 14:37",
                    true,
                    false,
                    false,
                ),
            ] {
                ui.records.push(Record {
                    peer: peer.into(),
                    name: name.into(),
                    detail: detail.into(),
                    sent,
                    failed,
                    link,
                    path: String::new(),
                })
            }
        } else if let Ok(paths) = AppPaths::discover() {
            if let Ok(s) = SettingsRepository(paths.settings).load() {
                ui.folder = s.save_folder;
                ui.name = s.device_name;
                ui.sort = s.sort_received_files
            }
            ui.records = TransferHistory::load(&paths.history)
                .into_iter()
                .map(|r| Record {
                    peer: r.peer.clone(),
                    name: r.name.clone(),
                    detail: format!(
                        "{} {} · {}",
                        if r.is_sent() { "发送到" } else { "来自" },
                        r.peer,
                        nekodrop_core::history::TransferRecord::format_bytes(r.bytes)
                    ),
                    path: if r.is_link() {
                        r.url.clone()
                    } else {
                        r.primary_path().into()
                    },
                    sent: r.is_sent(),
                    failed: r.failed(),
                    link: r.is_link(),
                })
                .collect();
        }
        ui
    }
    fn open(&self, page: Page, cx: &mut App) {
        let mut child = self.clone();
        child.page = page;
        child.scroll = ScrollHandle::new();
        child.start = Instant::now();
        child.tab = 0;
        let (w, h) = match page {
            Main => (
                420.,
                if self.frozen && self.response == 0 {
                    1000.
                } else {
                    700.
                },
            ),
            Settings => (560., 720.),
            History => (520., 620.),
            Wifi => (420., 640.),
            Send => (440., 650.),
        };
        let bounds = Bounds::centered(None, size(px(w), px(h)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                is_resizable: false,
                ..Default::default()
            },
            move |win, cx| {
                win.set_window_title(if child.demo {
                    "NekoDrop GPUI · 演示预览"
                } else {
                    "NekoDrop GPUI · 本地只读预览"
                });
                cx.new(|_| child)
            },
        )
        .unwrap();
    }
}
impl Render for Ui {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(frames) = self.frames.as_mut() {
            let now = Instant::now();
            frames.push(now);
            if now.duration_since(frames[0]).as_secs_f32() > 5. {
                let mut ms: Vec<_> = frames
                    .windows(2)
                    .skip(12)
                    .map(|p| p[1].duration_since(p[0]).as_secs_f64() * 1000.)
                    .collect();
                if !ms.is_empty() {
                    ms.sort_by(f64::total_cmp);
                    println!(
                        "render intervals={}, avg_hz={:.1} p95_ms={:.2} max_ms={:.2}",
                        ms.len(),
                        ms.len() as f64 * 1000. / ms.iter().sum::<f64>(),
                        ms[ms.len() * 95 / 100],
                        ms[ms.len() - 1]
                    );
                }
                cx.quit();
            } else {
                w.request_animation_frame()
            }
        }
        if self.demo && self.response == 1 && !self.frozen {
            if self.start.elapsed().as_secs_f32() >= 3. {
                self.response = 3;
            } else {
                w.request_animation_frame()
            }
        }
        let size = w.viewport_size();
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let (glyph, title) = match self.page {
            Main => ("\u{e93c}", "nekodrop"),
            History => ("\u{e81c}", "传输历史"),
            Settings => ("\u{e713}", "设置"),
            Wifi => ("\u{e701}", "Wi-Fi"),
            Send => ("\u{e93c}", "用 NekoDrop 发送"),
        };
        let root = div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(rgb(BG))
            .font_family("Segoe UI Variable Text")
            .child(
                at(0., 0., width - 42., 40.)
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.start_window_move()),
            )
            .child(at(0., 39., width, 1.).bg(rgb(EDGE)))
            .child(if matches!(self.page, Main | Send) {
                radar::mark(if self.page == Main { 22. } else { 25. }, 19.5)
            } else {
                icon(22., 20., glyph, 14., INK)
            })
            .child(strong(txt(
                if self.page == Send { 42. } else { 38. },
                20.,
                180.,
                title,
                13.,
                INK,
            )))
            .child(click(
                at(width - 40., 0., 40., 39.).child(icon(18., 20., "\u{e8bb}", 10., SUB)),
                1,
                cx,
                |_, w, _| w.remove_window(),
            ));
        match self.page {
            Main | Send => self.main_view(root, height, w, cx),
            History => self.history(root, cx),
            Settings => self.settings(root, cx),
            Wifi => self.wifi(root),
        }
    }
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    Application::new().run(move |cx| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let ui = Ui::new(&args);
        ui.open(ui.page, cx);
        cx.activate(true);
    })
}
