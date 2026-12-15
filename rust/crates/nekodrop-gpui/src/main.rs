// SPDX-License-Identifier: GPL-2.0-only
#![windows_subsystem = "windows"]
use gpui::{prelude::*, *};
use nekodrop_core::{
    history::TransferHistory,
    persistence::{AppPaths, SettingsRepository},
};
use std::{f32::consts::TAU, time::Instant};
mod identity;
mod pages;
mod placement;
mod radar;
mod shop;
mod skin;
use skin::{ON_ACCENT, rgb};
const BG: u32 = 0xf3f5f9;
const PANEL: u32 = 0xf9fafc;
const CARD: u32 = 0xfdfdfe;
const INK: u32 = 0x1a1a1a;
const SUB: u32 = 0x595959;
const EDGE: u32 = 0xe0e2e5;
const TEAL: u32 = 0x0f766e;
const TINT: u32 = 0xe3eeee;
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
    panel(x, y, w, h, 6., if primary { TEAL } else { skin::DIALOG })
        .border_color(rgb(if primary { TEAL } else { 0xd6d6d6 }))
        .flex()
        .items_center()
        .justify_center()
        .child(
            label(t, 12., if primary { ON_ACCENT } else { INK })
                .when(primary, |a| a.font_weight(FontWeight::SEMIBOLD)),
        )
}
fn click<T: 'static>(
    d: Div,
    id: usize,
    cx: &mut Context<T>,
    f: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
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
    id: String,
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
    edit: input::Edit,
    live: Option<live::Live>,
    state: live::Snapshot,
    tracks: motion::Tracks,
    panel: placement::Panel,
    prefs: identity::Profile,
    still: bool,
    options: Vec<bool>,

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
    scene: motion::Scene,
    start: Instant,
    scroll: ScrollHandle,
    glide: motion::Glide,
    peers: ScrollHandle,
    peer_glide: motion::Glide,
    frames: Option<Vec<Instant>>,
    sort: bool,
    contacts: bool,
    accent: String,
    hub: usize,
    tray: usize,
    offline: bool,
}
impl Ui {
    fn new(args: &[String]) -> Self {
        let has = |s: &str| args.iter().any(|v| v == s);
        let demo = has("--demo") || has("--snapshot") || has("--measure");
        let mut ui = Self {
            edit: Default::default(),
            live: None,
            state: Default::default(),
            tracks: Default::default(),
            panel: Default::default(),
            prefs: Default::default(),
            still: has("--snapshot") || !motion::enabled(),
            options: if demo { vec![true; 13] } else { vec![] },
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
            scene: Default::default(),
            start: Instant::now(),
            scroll: ScrollHandle::new(),
            glide: Default::default(),
            peers: ScrollHandle::new(),
            peer_glide: Default::default(),
            frames: (demo && has("--measure")).then(Vec::new),
            sort: false,
            contacts: false,
            accent: if demo { "teal".into() } else { String::new() },
            hub: 0,
            tray: 0,
            offline: false,
        };
        if demo {
            ui.state.themes = std::sync::Arc::new(skin::builtins());
            ui.state.accent = "teal".into();
            ui.state.system = (false, 0x0067c0);
            skin::activate(&ui.state);
            ui.fixture(ui.response);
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
                    id: name.into(),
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
                    id: r.id.clone(),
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
        if let Some(existing) = cx
            .windows()
            .iter()
            .filter_map(|h| h.downcast::<Ui>())
            .find(|h| h.read(cx).is_ok_and(|u| u.page == page))
        {
            let _ = existing.update(cx, |ui, w, cx| {
                if page == Main && !ui.frozen {
                    if ui.panel.closing.is_some() {
                        return;
                    }
                    placement::place(w, placement::target(420., 700., true).0);
                    ui.panel.shown = Instant::now();
                    cx.notify();
                }
                w.activate_window()
            });
            return;
        }
        let mut child = self.clone();
        child.page = page;
        child.scroll = ScrollHandle::new();
        child.peers = ScrollHandle::new();
        child.glide = Default::default();
        child.peer_glide = Default::default();
        child.scene = Default::default();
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
        let (target, scale, edge) = placement::target(w, h, page == Main);
        let bounds = Bounds::new(
            point(
                px(target.left as f32 / scale),
                px(target.top as f32 / scale),
            ),
            size(
                px(target.width() as f32 / scale),
                px(target.height() as f32 / scale),
            ),
        );
        child.panel = placement::Panel::new(edge);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                kind: if page == Main {
                    WindowKind::PopUp
                } else {
                    WindowKind::Normal
                },
                is_minimizable: false,
                is_resizable: false,
                ..Default::default()
            },
            move |win, cx| {
                placement::place(win, target);
                win.set_window_title(if child.demo {
                    "NekoDrop GPUI · 演示预览"
                } else {
                    "NekoDrop GPUI"
                });
                cx.new(|cx| {
                    child.edit.init(
                        cx,
                        if page == Settings {
                            child.name.clone()
                        } else {
                            String::new()
                        },
                    );
                    child.prefs = Default::default();
                    if page == Settings {
                        child.profile_init(cx);
                    }
                    child.watch(cx);
                    if page == Main && !child.demo {
                        child.watch_focus(win, cx);
                    }
                    child
                })
            },
        )
        .unwrap();
    }
}
impl Render for Ui {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.glide.tick(&self.scroll, w);
        self.peer_glide.tick(&self.peers, w);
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
                self.fixture(3);
            } else {
                w.request_animation_frame()
            }
        }
        if self.demo && self.response == 1 && !self.frozen && !self.state.devices.is_empty() {
            let pct =
                0.6 + 0.4 * ((self.start.elapsed().as_secs_f32() - 0.25) / 2.75).clamp(0., 1.);
            self.state.devices[0]["ask"]["progress"] = serde_json::json!(pct);
            self.state.devices[0]["ask"]["status"] =
                serde_json::json!(format!("接收中 {:.0}% · 46.2 MB/s", pct * 100.));
            motion::sync(&mut self.tracks, &self.state.devices);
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
                at(
                    0.,
                    0.,
                    if self.page == Main { 102. } else { width - 42. },
                    39.,
                )
                .window_control_area(WindowControlArea::Drag),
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
                |s, w, cx| s.close_panel(w, cx),
            ));
        let content = match self.page {
            Main | Send => self.main_view(root, height, w, cx),
            History => self.history(root, cx),
            Settings => self.settings(root, cx),
            Wifi if self.live.is_some() => self.wireless(root, cx),
            Wifi => self.wifi(root),
        };
        let content = self.note(content, width, cx);
        self.panel_frame(content, w)
    }
}
fn main() {
    let mut launch = std::env::args().skip(1).collect::<Vec<_>>();
    match commands::handle(&mut launch) {
        Ok(true) => return,
        Ok(false) => {}
        Err(e) => {
            eprintln!("NekoDrop: {e}");
            std::process::exit(1)
        }
    }
    if launch.is_empty() {
        launch.extend(nekodrop_win_shell::shell_reg::shared_files())
    }
    let background = launch.iter().any(|a| a == "--background");
    let mut args = vec![String::from("nekodrop")];
    args.extend(launch);
    let mut ui = Ui::new(&args);
    let (tx, rx) = std::sync::mpsc::channel();
    let mut engine = None;
    let mut guard = None;
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if !ui.demo && !args.iter().any(|a| a == "--local") {
        use nekodrop_win_shell::single_instance::*;
        match acquire_or_forward(&args[1..]) {
            Ok(SingleInstanceOutcome::Primary(g)) => guard = Some(g),
            Ok(SingleInstanceOutcome::ForwardedToExisting) => return,
            Err(e) => {
                rfd::MessageDialog::new()
                    .set_title("NekoDrop")
                    .set_description(format!("无法启动收发，请先退出正在运行的客户端。{e}"))
                    .show();
                return;
            }
        }
        let (l, thread) = live::Live::start();
        let launch = tx.clone();
        spawn_arg_pipe_listener(default_pipe_name(), stop.clone(), move |args| {
            let _ = launch.send(nekodrop_win_shell::contract::ShellEvent::SecondInstanceArgs(args));
        });
        ui.live = Some(l.clone());
        let files = args
            .iter()
            .skip(1)
            .filter(|s| std::path::Path::new(s).is_file())
            .cloned()
            .collect::<Vec<_>>();
        if !files.is_empty() {
            ui.stage_files(files);
            ui.page = Send
        }
        engine = Some((l, thread))
    }
    Application::new().run(move |cx| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();

        if let Err(e) = shell::start(&ui, cx, tx, rx) {
            ui.state.error = e
        }
        if !background || cx.windows().is_empty() {
            ui.open(ui.page, cx);
            cx.activate(true);
        }
    });
    stop.store(true, std::sync::atomic::Ordering::Release);
    if let Some((l, thread)) = engine {
        l.send(live::Action::Stop);
        let _ = thread.join();
    }
    drop(guard);
}

mod client;
mod commands;
mod input;
mod live;
mod motion;
mod nearby;
mod preferences;
mod radio;
mod shell;
mod wireless;
