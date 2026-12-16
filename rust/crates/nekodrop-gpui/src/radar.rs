// SPDX-License-Identifier: GPL-2.0-only
use super::*;
pub(super) fn disc(x: f32, y: f32, r: f32, c: u32) -> Div {
    at(x - r, y - r, r * 2., r * 2.).rounded_full().bg(rgb(c))
}
// Keep the same asymmetric vertical allowance as RadarGeometry.For.
fn orbit(w: f32, h: f32) -> f32 {
    (w / 2. - 64.)
        .min(h / 2. - 33.)
        .min((h / 2. - 82.) / 0.93)
        .max(121.)
}
pub(super) fn node(i: usize, n: usize, r: f32) -> (f32, f32) {
    let a = TAU * ((i as f32 + if n % 2 == 0 { 0.5 } else { 0. }) / n as f32 - 0.25);
    (r * a.cos(), r * a.sin())
}

// One canvas: never independently round the two arcs and the central dot.
pub(super) fn mark(x: f32, y: f32, c: u32) -> Div {
    at(x - 10., y - 10., 20., 20.).child(
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let mid = b.center();
                let k = 17. / 20.;
                let pos = |r: f32, a: f32| mid + point(px(k * r * a.cos()), px(k * r * a.sin()));
                let dot = |pt: Point<Pixels>, r: f32, w: &mut Window| {
                    let mut path = PathBuilder::fill();
                    for i in 0..32 {
                        let a = TAU * i as f32 / 32.;
                        let v = pt + point(px(r * k * a.cos()), px(r * k * a.sin()));
                        if i == 0 {
                            path.move_to(v)
                        } else {
                            path.line_to(v)
                        }
                    }
                    path.close();
                    if let Ok(shape) = path.build() {
                        w.paint_path(shape, rgb(c))
                    }
                };
                for r in [8.2, 5.4] {
                    let mut path = PathBuilder::stroke(px(1.6 * k));
                    for i in 0..=80 {
                        let v = pos(r, TAU * (1. / 3. + i as f32 / 96.));
                        if i == 0 {
                            path.move_to(v)
                        } else {
                            path.line_to(v)
                        }
                    }
                    if let Ok(shape) = path.build() {
                        w.paint_path(shape, rgb(c))
                    }
                    for a in [TAU / 3., TAU / 6.] {
                        dot(pos(r, a), 0.8, w)
                    }
                }
                dot(mid, 2.4, w)
            },
        )
        .size_full(),
    )
}
pub(super) fn arc(x: f32, y: f32, r: f32, p: f32) -> Div {
    ring(x, y, r, p, 0.)
}
pub(super) fn ring(x: f32, y: f32, r: f32, p: f32, seconds: f32) -> Div {
    let (share, turn) = if p <= 0. {
        (0.22, seconds / 1.2)
    } else {
        (p.clamp(0.001, 1.), 0.)
    };
    let cap = |u: f32| disc(r + r * (TAU * u).sin(), r - r * (TAU * u).cos(), 1.5, TEAL);
    at(x - r, y - r, 2. * r, 2. * r)
        .child(
            at(-1.5, -1.5, 2. * r + 3., 2. * r + 3.)
                .rounded_full()
                .border(px(3.))
                .border_color(rgb(EDGE)),
        )
        .child(stroke(r, r, r, share, turn - 0.25, 3.))
        .child(cap(turn))
        .child(cap(turn + share))
}
pub(super) fn stroke(x: f32, y: f32, r: f32, p: f32, offset: f32, thickness: f32) -> Div {
    at(x - r, y - r, 2. * r, 2. * r).child(
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let mut path = PathBuilder::stroke(px(thickness));
                for i in 0..=96 {
                    let a = TAU * (p * i as f32 / 96. + offset);
                    let v = b.origin + point(px(r + r * a.cos()), px(r + r * a.sin()));
                    if i == 0 {
                        path.move_to(v)
                    } else {
                        path.line_to(v)
                    }
                }
                if let Ok(shape) = path.build() {
                    w.paint_path(shape, rgb(TEAL))
                }
            },
        )
        .size_full(),
    )
}
fn dashed(x: f32, y: f32, r: f32, turn: f32, spinner: bool) -> Div {
    let (thickness, dash, color) = if spinner {
        (2.5, 6., TEAL)
    } else {
        (1., 4., EDGE)
    };
    at(x - r, y - r, r * 2., r * 2.).child(
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let mut path = PathBuilder::stroke(px(thickness));
                let length = TAU * r;
                let mut start = 0.;
                while start < length {
                    for i in 0..=3 {
                        let a = TAU * turn + (start + dash * i as f32 / 3.).min(length) / r;
                        let v = b.origin + point(px(r + r * a.cos()), px(r + r * a.sin()));
                        if i == 0 {
                            path.move_to(v)
                        } else {
                            path.line_to(v)
                        }
                    }
                    start += dash * 2.;
                }
                if let Ok(shape) = path.build() {
                    w.paint_path(shape, rgb(color))
                }
            },
        )
        .size_full(),
    )
}
pub(super) fn pointer(x: f32, base: f32, below: bool, side: bool) -> Div {
    at(x - 7., base - 7., 14., 14.).child(
        canvas(
            |_, _, _| (),
            move |b, _, win, _| {
                let sign = if below { 1. } else { -1. };
                for fill in [true, false] {
                    let mut path = if fill {
                        PathBuilder::fill()
                    } else {
                        PathBuilder::stroke(px(1.))
                    };
                    let at = |x: f32, y: f32| {
                        let tip = px(7. + sign * y);
                        b.origin + if side { point(tip, px(x)) } else { point(px(x), tip) }
                    };
                    path.move_to(at(0., -1.));
                    path.line_to(at(7., 6.));
                    path.line_to(at(14., -1.));
                    if fill {
                        path.close()
                    }
                    if let Ok(p) = path.build() {
                        win.paint_path(p, rgb(if fill { BG } else { 0x45958f }))
                    }
                }
            },
        )
        .size_full(),
    )
}
impl Ui {
    // Snapshot fixtures use exactly the same renderer as live protocol events.
    pub fn fixture(&mut self, response: usize) {
        use serde_json::json;
        let first = self.state.version == 0;
        self.response = response;
        self.state.stored = (response == 3).then(Instant::now);
        self.start = Instant::now();
        if first {
            // App.Snapshots.cs stages the same two sample files in every window.
            self.state.files = vec![
                r"C:\Users\me\Pictures\IMG_2048.HEIC".into(),
                r"C:\Users\me\Documents\Plan.pdf".into(),
            ];
        }
        self.state.version = 1;
        self.state.online = !self.offline;
        self.state.devices = if self.offline {
            Vec::new()
        } else {
            vec![
                json!({"id":"phone","name":"iPhone","deviceKind":"phone","state":if response==3{"sent"}else{""},"status":match response{2=>"已拒绝",3=>"已接收",_=>""},"ask":if response<2{json!({"id":"demo","wants":"想发送 3 张照片","receiving":response==1,"progress":0.6,"status":"接收中 60% · 46.2 MB/s"})}else{serde_json::Value::Null}}),
                json!({"id":"mac","name":"MacBook Air","deviceKind":"laptop","busy":true,"progress":0.42,"status":"发送中 42% · 48.5 MB/s"}),
                json!({"id":"pad","name":"iPad Pro","deviceKind":"tablet","state":"sent","status":"已发送"}),
                json!({"id":"pro","name":"iPhone 15 Pro Max","state":"declined","status":"对方已拒绝"}),
            ]
        };
        motion::sync(&mut self.tracks, &self.state.devices)
    }
    fn stage(&mut self, width: f32, h: f32, win: &Window, cx: &mut Context<Self>) -> Div {
        let mut d = div().relative().w(px(width)).h(px(h));
        let (x, y) = (
            width / 2.,
            h / 2.
                - if self.demo || !self.state.devices.is_empty() {
                    0.
                } else {
                    37.
                },
        );
        let r = orbit(width, h);

        let now = Instant::now();
        let mode = if self.mode == 0 && self.state.devices.len() > 8 {
            1
        } else {
            self.mode
        };
        let radio = self.state.wifi["radio"].as_str();
        let air = !self.offline && self.options.first() != Some(&false);
        // Other active transports also discover devices when AirDrop is unavailable.
        let ready = !self.offline && (self.demo || self.state.protocols.iter().any(|v| {
            if v == "airdrop" {
                air && matches!(radio, None | Some("on" | "ready"))
            } else {
                true
            }
        }));
        let standby = air
            && !self.demo
            && (radio == Some("standby")
                || (radio == Some("off") && self.state.wifi["mode"] == "ondemand"));
        let starting = air && !self.demo && radio == Some("starting");
        let (fade, clock) = self.scene.sample(now, mode, ready, self.still);
        if fade < 1. {
            d = d.top(px(8. * (1. - fade))).opacity(fade);
            win.request_animation_frame();
        }
        if mode == 0 {
            let breath = clock.map(motion::breath);
            for radius in [r, r * 0.62] {
                if standby && !ready {
                    d = d.child(dashed(x, y, radius, 0., false));
                    continue;
                }
                d = d.child(
                    at(x - radius, y - radius, 2. * radius, 2. * radius)
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(EDGE))
                        .opacity(breath.map_or(1., |q| 0.65 + 0.35 * q)),
                );
            }
            if let Some(t) = clock {
                // A visible panel still listens when a child window has focus.
                win.request_animation_frame();
                for i in 0..2 {
                    if let Some((size, alpha)) = motion::ripple(t, i) {
                        let radius = r * 1.05 * size;
                        d = d.child(
                            at(x - radius, y - radius, 2. * radius, 2. * radius)
                                .rounded_full()
                                .border(px(1.5 * size))
                                .border_color(rgb(TEAL))
                                .opacity(alpha),
                        );
                    }
                }
                let q = motion::breath(t);
                d = d.child(disc(x, y, 43. * (0.86 + 0.28 * q), TINT).opacity(0.95 - 0.6 * q));
            }
            let age = self
                .state
                .stored
                .map_or(3., |t| now.duration_since(t).as_secs_f32());
            let done = age < 3.;
            let t = if self.still { 3. } else { age };
            let scale = 1. + 0.15 * motion::pop(t);
            let color = if done { GREEN } else { TEAL };
            let glyph = if done {
                "\u{e73e}"
            } else if self.hub == 2 || (self.hub == 0 && crate::quick::has_battery()) {
                "\u{e7f8}"
            } else {
                "\u{e7f4}"
            };
            if t < 0.7 {
                win.request_animation_frame();
            }
            if done && self.scene.deadline != self.state.stored {
                self.scene.deadline = self.state.stored;
                let remaining = std::time::Duration::from_secs(3)
                    .saturating_sub(now.duration_since(self.state.stored.unwrap()));
                cx.spawn(async move |weak, cx| {
                    cx.background_executor().timer(remaining).await;
                    let _ = weak.update(cx, |_, cx| cx.notify());
                })
                .detach();
            }
            d = d
                .child(
                    disc(x, y, 29. * scale, if done { 0xdff6dd } else { TINT })
                        .border(px(if done { 2.5 } else { 1.5 }))
                        .border_color(rgb(color)),
                )
                .child(
                    icon(
                        x,
                        y,
                        glyph,
                        20. * scale * (0.5 + 0.5 * motion::ease(t / 0.32)),
                        color,
                    )
                    .opacity((t / 0.2).min(1.)),
                )
                .child(center(x, y + 46., 100., "本机", 11., SUB));
            if starting {
                let turn = if self.still {
                    0.
                } else {
                    win.request_animation_frame();
                    (self.start.elapsed().as_secs_f32() / 1.6).fract()
                };
                d = d.child(dashed(x, y, 29. * scale, turn, true));
            }
            if t < 0.7 {
                d = d.child(wave(x, y, 29. * scale, t));
            }
        }
        let mut d = self.nearby(d, width, h, r, win, cx);
        if self.page == Main {
            if let Some((title, detail, color)) = self.main_hint() {
                if !self.state.devices.is_empty() {
                    // Keep the top device row clear: status pill sits above it.
                    if self.mode == 0 {
                        let line = if detail.is_empty() {
                            title
                        } else {
                            format!("{} · {}", title, detail)
                        };
                        let pw = width - 56.;
                        let line = wireless::fit(win, &line, pw - 16., 12., FontWeight::NORMAL);
                        d = d.child(
                            at(28., 4., pw, 24.)
                                .rounded(px(12.))
                                .bg(rgb(TINT))
                                .child(center(pw / 2., 12., pw - 16., line, 12., color)),
                        );
                    }
                } else {
                    // No device rows: replace the empty-state copy below the ring.
                    d = d
                        .child(at(0., h - 74., width, 68.).bg(rgb(PANEL)))
                        .child(strong(center(
                            width / 2.,
                            h - 58.,
                            width - 24.,
                            title,
                            13.,
                            color,
                        )));
                    if !detail.is_empty() {
                        d = d.child(
                            at(20., h - 42., width - 40., 38.)
                                .overflow_hidden()
                                .text_size(px(11.))
                                .line_height(px(15.))
                                .text_color(rgb(SUB))
                                .text_center()
                                .child(detail),
                        );
                    }
                }
            }
        }
        d
    }
    fn channels_closed(&self) -> bool {
        self.offline
            || (!self.demo
                && !self.options.is_empty()
                && self.options.iter().take(6).all(|on| !*on))
    }
    /// Main-window status hint derived purely from what the snapshot already
    /// carries. Mirrors App.Events.cs (state -> air), RadarView.xaml.cs
    /// Hint/ShowBlocked, and the receiving / done hub states.
    fn main_hint(&self) -> Option<(String, String, u32)> {
        use nekodrop_core::l10n::L;
        if self.offline {
            return None;
        }
        let peers = &self.state.devices;
        if let Some(ask) = peers
            .iter()
            .map(|v| &v["ask"])
            .find(|a| a["receiving"] == true)
        {
            let p = ask["progress"].as_f64().unwrap_or(0.).clamp(0., 1.);
            let detail = if p > 0. {
                L::f("req.receivingPct", &[&p])
            } else {
                String::new()
            };
            return Some((L::t("req.receiving"), detail, TEAL));
        }
        if let Some(stored) = self.state.stored {
            let done = self.still || stored.elapsed().as_secs_f32() < 3.;
            if done {
                let name = peers
                    .iter()
                    .filter(|v| v["state"] == "sent")
                    .filter_map(|v| v["name"].as_str())
                    .find(|n| !n.is_empty());
                let text = if let Some(name) = name {
                    L::f("done.received", &[&name])
                } else if !self.folder.is_empty() {
                    L::f("done.savedTo", &[&self.folder])
                } else {
                    String::new()
                };
                if !text.is_empty() {
                    return Some((text, String::new(), GREEN));
                }
            }
        }
        if self.demo || self.live.is_none() {
            return None;
        }
        let wifi = &self.state.wifi;
        let radio = wifi["radio"].as_str();
        if self.channels_closed() {
            return Some((L::t("status.off"), L::t("radar.offHint"), SUB));
        }
        if radio == Some("service_stopped") || (wifi.is_null() && self.state.version > 0) {
            return Some((L::t("status.noService"), L::t("radar.serviceHint"), RED));
        }
        if radio == Some("error") {
            let detail = wifi["detail"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| self.state.error.clone());
            return Some((L::t("status.error"), detail, RED));
        }
        if self.state.version == 0 {
            return Some((L::t("status.starting"), String::new(), INK));
        }
        let mode = wifi["effectiveMode"]
            .as_str()
            .or_else(|| wifi["mode"].as_str())
            .unwrap_or("");
        if wifi["card"].as_str() == Some("") && mode != "off" {
            return Some((L::t("radar.noCard"), L::t("radar.noCardHint"), INK));
        }
        if radio == Some("starting") {
            return Some((L::t("status.starting"), String::new(), INK));
        }
        if !matches!(radio, Some("on" | "ready")) {
            if mode == "off" {
                return Some((L::t("status.off"), L::t("radar.offHint"), SUB));
            }
            return Some((L::t("status.standby"), L::t("radar.standby"), SUB));
        }
        None
    }
    fn activity_mark(&self) -> Div {
        let peers = &self.state.devices;
        if peers.iter().any(|v| v["ask"]["receiving"] == true) {
            icon(12., 13., "\u{e896}", 11., TEAL)
        } else if peers.iter().any(|v| v["ask"].is_object()) {
            icon(12., 13., "\u{e946}", 11., TEAL)
        } else if peers.iter().any(|v| {
            v["busy"] == true
                || matches!(
                    v["state"].as_str(),
                    Some("asking" | "sending" | "finishing")
                )
        }) {
            icon(12., 13., "\u{e898}", 11., TEAL)
        } else {
            disc(
                12.,
                13.,
                3.5,
                if self.channels_closed() || !self.demo && !self.state.online {
                    SUB
                } else {
                    GREEN
                },
            )
        }
    }
    // RadarView.OnHostPreviewKeyDown: Esc drops an armed cancel without cancelling the transfer.
    // SendWindow.xaml:72 IsCancel makes Esc close the Send window (only once nothing is armed).
    // Ctrl+V stages the clipboard like 粘贴.
    fn radar_keys(&mut self, e: &KeyDownEvent, win: &mut Window, cx: &mut Context<Self>) {
        let key = e.keystroke.key.as_str();
        if key == "v" && e.keystroke.modifiers.control {
            self.paste()
        } else if key == "escape" {
            if self.state.devices.iter().any(|p| p["confirmCancel"] == true) {
                self.dispatch(live::Action::Transfer(
                    "disarm_all_cancels",
                    serde_json::Value::Null,
                ))
            } else if self.page == Send {
                win.remove_window();
                cx.stop_propagation();
                return;
            } else {
                return;
            }
        } else {
            return;
        }
        cx.stop_propagation()
    }
    pub(super) fn main_view(
        &mut self,
        mut root: Div,
        height: f32,
        win: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // With no focused element the dispatch root is the window root, which is this div.
        root = root.on_key_down(cx.listener(Self::radar_keys));
        let send = self.page == Send;
        // MainWindow.xaml:6 is always 420 wide; the body column must not shrink
        // at the default 700-tall window or it stops lining up with the footer.
        let width = if send { 440. } else { 420. };
        let top = if send {
            100.
        } else if self.banner {
            85.
        } else {
            40.
        };
        if self.live.is_some() {
            root =
                root.child(at(0., 0., width, height).id("drop").on_drop(
                    cx.listener(|s, e: &ExternalPaths, _, _| s.stage_files(Self::paths(e))),
                ))
        }
        let mut send_extra = 0.;
        if send {
            use nekodrop_core::l10n::L;
            use std::path::Path;
            let files: Vec<(String, String)> = self
                .state
                .files
                .iter()
                .map(|p| {
                    let name = Path::new(p)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    (name, p.clone())
                })
                .collect();
            let total = files.len();
            // Two rows keep the radar, peers and footer clear in the 440x650 window.
            const MAX_ROWS: usize = 2;
            let shown = total.min(MAX_ROWS);
            let extra = if shown == 0 {
                0.
            } else {
                20. * shown as f32 - 18.
            };
            send_extra = extra;
            let hy = if shown == 0 { 77. } else { 66. };
            root = root
                .child(panel(16., 54., 408., 46. + extra, 8., CARD))
                .child(icon(36., hy, "\u{e7c3}", 14., TEAL))
                .child(strong(txt(
                    53.,
                    hy,
                    172.,
                    if shown == 0 {
                        wireless::fit(win, &self.payload(), 172., 13., FontWeight::SEMIBOLD)
                    } else {
                        L::t("main.files")
                    },
                    13.,
                    INK,
                )))
                .child(
                    at(301., hy - 9.5, 22., 19.)
                        .rounded_full()
                        .bg(rgb(TINT))
                        .child(center(11., 9., 22., total.to_string(), 11., TEAL)),
                )
                .child(click(
                    txt(335., hy, 42., "粘贴", 12., SUB),
                    905,
                    cx,
                    |s, _, _| s.paste(),
                ))
                .child(click(
                    txt(378., hy, 42., "清空", 12., SUB),
                    906,
                    cx,
                    |s, _, _| s.dispatch(live::Action::Clear),
                ));
            if total > shown {
                root = root.child(txt(
                    232.,
                    hy,
                    58.,
                    format!("+{}", total - shown),
                    11.,
                    SUB,
                ));
            }
            for (i, (name, path)) in files.into_iter().take(shown).enumerate() {
                let cy = 88. + 20. * i as f32;
                let fit = wireless::fit(win, &name, 354., 12., FontWeight::NORMAL);
                let file = path.clone();
                root = root
                    .child(txt(30., cy, 356., fit, 12., INK))
                    .child(click(
                        at(396., cy - 10., 20., 20.)
                            .child(icon(10., 10., "\u{e711}", 9., SUB)),
                        990 + i,
                        cx,
                        move |s, _, _| {
                            if s.demo {
                                s.state.files.retain(|p| p != &file);
                            } else {
                                s.dispatch(live::Action::Unstage(file.clone()));
                            }
                        },
                    ));
            }
        } else {
            root = root
                .child(click(
                    panel(
                        if skin::mac() { 160. } else { 102. },
                        5.,
                        126.,
                        28.,
                        13.,
                        CARD,
                    )
                    .child(self.activity_mark())
                    .child(txt(
                        20.,
                        13.,
                        90.,
                        if self.channels_closed() {
                            "已关闭"
                        } else if self.demo {
                            "已就绪，可收发"
                        } else {
                            if self.live.is_none() {
                                "历史记录预览"
                            } else if self.state.online {
                                "已就绪，可收发"
                            } else if self.state.version == 0 {
                                "正在启动…"
                            } else {
                                "等待连接"
                            }
                        },
                        12.,
                        INK,
                    ))
                    .child(icon(112., 14., "\u{e70d}", 8., SUB)),
                    2,
                    cx,
                    |s, _, _| {
                        s.recv_popup = None;
                        if s.quick_popup.take().is_none() {
                            s.quick_popup = Some(Instant::now())
                        }
                    },
                ))
                .child(click(
                    at(if skin::mac() { 290. } else { 252. }, 0., 94., 39.)
                        .flex()
                        .justify_end()
                        .items_center()
                        .gap(px(4.))
                        .pr(px(6.))
                        .child(
                            label("\u{e701}", 13., SUB)
                                .line_height(px(13.))
                                .font_family("Segoe Fluent Icons")
                                .flex_shrink_0(),
                        )
                        .child(
                            label(
                                wireless::fit(
                                    win,
                                    wireless::title(&self.state.wifi),
                                    65.,
                                    12.,
                                    FontWeight::NORMAL,
                                ),
                                12.,
                                SUB,
                            )
                            .max_w(px(66.))
                            .truncate(),
                        ),
                    3,
                    cx,
                    |s, _, cx| s.open(Wifi, cx),
                ))
                .child(click(
                    at(if skin::mac() { 384. } else { 346. }, 0., 30., 39.)
                        .child(icon(15., 20., "\u{e713}", 14., SUB)),
                    4,
                    cx,
                    |s, _, cx| s.open(Settings, cx),
                ))
                .when(!skin::mac(), |v| {
                    v.child(at(379., 13., 1., 14.).bg(rgb(EDGE)))
                });
            if self.banner {
                root = root
                    .child(at(0., 40., 420., 45.).bg(rgb(0xdbe7e8)))
                    .child(strong(txt(
                        16.,
                        62.,
                        265.,
                        format!(
                            "发现新版本 {}（{}）",
                            self.state.update_tag.as_deref().unwrap_or("v0.1.40"),
                            if self.state.update_preview {
                                "预览版"
                            } else {
                                "正式版"
                            }
                        ),
                        12.,
                        INK,
                    )))
                    .child(click(
                        button(312., 48., 44., 28., "更新", true),
                        71008,
                        cx,
                        |s, _, _| {
                            if let Some(tag) = s.state.update_tag.clone() {
                                s.dispatch(live::Action::Update(Some(tag)))
                            }
                            s.banner = false;
                        },
                    ))
                    .child(click(
                        button(362., 48., 42., 28., "以后", false),
                        5,
                        cx,
                        |s, _, _| {
                            if let Some(tag) = s.state.update_tag.clone() {
                                s.dispatch(live::Action::Skip(tag))
                            }
                            s.banner = false
                        },
                    ))
            }
        }
        let banner=send && !self.state.default_dispatch.is_null();
        let h = if send { (if banner{376.}else{430.}) - send_extra } else { 378. };
        let (mut root, top) = if send {
            (root, top)
        } else {
            self.plugin_bars(root, top, height, cx)
        };
        let mut chips = div();
        let (mut x, mut y) = (26., 494.);
        if !send {
            for (i, path) in self.state.files.iter().enumerate() {
                let name = std::path::Path::new(path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let size = (name
                    .chars()
                    .map(|c| if c.is_ascii() { 7. } else { 12. })
                    .sum::<f32>()
                    + 38.)
                    .clamp(62., 160.);
                if x + size > width - 66. {
                    x = 26.;
                    y += 30.
                }
                let file = path.clone();
                chips = chips.child(
                    panel(x, y, size, 24., 6., BG)
                        .child(txt(
                            6.,
                            11.,
                            size - 32.,
                            wireless::fit(win, &name, size - 32., 11., FontWeight::NORMAL),
                            11.,
                            INK,
                        ))
                        .child(click(
                            at(size - 23., 1., 20., 20.).child(icon(10., 10., "\u{e711}", 9., SUB)),
                            71200 + i,
                            cx,
                            move |s, _, _| s.dispatch(live::Action::Unstage(file.clone())),
                        )),
                );
                x += 6. + size;
            }
        }
        let extra = if self.state.files.is_empty() || send {
            0.
        } else {
            y - 494. + 30.
        };
        let full = 690. + extra;
        let mut body = div()
            .relative()
            .w(px(width))
            .h(px(if send { 499. } else { full }))
            .flex_shrink_0()
            .child(strong(txt(16., 27., 150., "附近的设备", 13., INK)));
        let views: &[usize] = if self.demo || self.live.is_none() {
            &[0, 1, 2]
        } else {
            &self.state.views
        };
        let strip_width = 6. + 56. * views.len() as f32;
        let strip_x = width - 16. - strip_width;
        if views.len() > 1 {
            body = body.child(panel(strip_x, 12., strip_width, 30., 8., CARD));
        }
        for (i, (glyph, title)) in [
            ("\u{eb44}", "雷达"),
            ("\u{e8fd}", "列表"),
            ("\u{f0e2}", "网格"),
        ]
        .into_iter()
        .enumerate()
        {
            let Some(slot) = views.iter().position(|&v| v == i) else { continue };
            if views.len() < 2 { continue; }
            let c = if i == self.mode { TEAL } else { SUB };
            body = body.child(click(
                at(strip_x + 3. + 56. * slot as f32, 15., 56., 24.)
                    .rounded(px(6.))
                    .when(i == self.mode, |s| {
                        s.bg(rgb(TINT)).font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(icon(14., 12., glyph, 12., c))
                    .child(txt(23., 12., 32., title, 12., c)),
                10 + i,
                cx,
                move |s, _, _| {
                    s.mode = i;
                    s.dispatch(live::Action::Settings(
                        serde_json::json!({"DeviceView":(nekodrop_core::modules::Modules::VIEWS[i])}),
                    ));
                },
            ))
        }
        body = body.child(
            panel(16., 54., width - 32., h, 12., PANEL).child(self.stage(
                width - 34.,
                h - 2.,
                win,
                cx,
            )),
        );
        if send {
            use nekodrop_core::l10n::L;
            let mut top=top+send_extra;
            if banner{
                let a=&self.state.default_dispatch;
                let names=|key:&str|a[key].as_array().into_iter().flatten().filter_map(|n|n.as_str()).collect::<Vec<_>>().join("、");
                let count=a["pendingCount"].as_u64().unwrap_or_default();
                let sec=a["seconds"].as_u64().unwrap_or_default();
                let sent=a["dispatchedCount"].as_u64().unwrap_or_default();
                let waiting=a["phase"]=="waiting";
                let message=if waiting && sent>0{L::f("def.waitingPartial",&[&sent,&count,&sec,&names("pendingNames")])}
                    else if waiting{L::f("def.waiting",&[&count,&sec,&names("pendingNames")])}
                    else if a["phase"]=="timeout"{L::f("def.timeout",&[&names("pendingNames")])}
                    else{names("reasons")};
                root=root.child(panel(16.,top+8.,408.,46.,8.,TINT))
                    .child(icon(34.,top+31.,if waiting{"\u{e735}"}else{"\u{e7ba}"},13.,TEAL))
                    .child(at(48.,top+15.,282.,32.).overflow_hidden().text_size(px(11.)).line_height(px(16.)).text_color(rgb(INK)).child(message))
                    .child(click(txt(346.,top+31.,73.,L::t(if waiting{"def.stopWait"}else{"def.dismiss"}),12.,TEAL),98201,cx,
                        |s,_,_|s.dispatch(live::Action::Transfer("dismiss_default_dispatch",serde_json::Value::Null))));
                top+=54.;
            }
            return root
                .child(at(0., top, width, height - 51. - top).child(body))
                .child(at(0., height - 51., 440., 51.).bg(rgb(CARD)))
                .child(txt(
                    16.,
                    height - 25.,
                    250.,
                    if self.demo{"点击设备即可发送 · Win+Shift+D".to_owned()}else if self.state.hotkey.is_empty(){L::t("send.hint")}else{format!("{} · {}",L::t("send.hint"),self.state.hotkey)},
                    12.,
                    SUB,
                ))
                .child(click(
                    button(280., height - 40., 86., 30., "打开主窗口", false),
                    13,
                    cx,
                    |s, _, cx| s.open(Main, cx),
                ))
                .child(click(
                    button(374., height - 40., 50., 30., "关闭", false),
                    14,
                    cx,
                    |_, w, _| w.remove_window(),
                ));
        }
        body = body
            .child(
                panel(16., 444., width - 32., 52. + extra, 10., CARD)
                    .id("stage-drop")
                    .on_drop(cx.listener(|s, e: &ExternalPaths, _, cx| {
                        cx.stop_propagation();
                        s.stage_files(Self::paths(e))
                    }))
                    .border_dashed()
                    .border_color(rgb(0xd1d1d1)),
            )
            .child(icon(35., 470., "\u{e7c3}", 14., SUB))
            .child(txt(
                50.,
                462.,
                202.,
                if self.state.files.is_empty() {
                    "拖放文件到这里".into()
                } else {
                    wireless::fit(win, &self.payload(), 202., 12., FontWeight::NORMAL)
                },
                12.,
                SUB,
            ))
            .when(self.state.files.is_empty(), |e| {
                e.child(txt(50., 478., 200., "或直接拖到上方设备", 12., SUB))
            })
            .when(!self.state.files.is_empty(), |e| {
                e.child(txt(50., 478., 96., "点击设备发送", 12., SUB))
                    .child(click(
                        txt(152., 478., 40., "清空", 12., TEAL),
                        908,
                        cx,
                        |s, _, _| s.dispatch(live::Action::Clear),
                    ))
            })
            .child(click(
                button(width - 160., 456., 82., 28., "+ 添加文件", false),
                15,
                cx,
                |s, _, cx| {
                    if s.demo {
                        s.open(Send, cx)
                    } else {
                        s.pick(None)
                    }
                },
            ))
            .child(click(
                button(width - 74., 456., 46., 28., "粘贴", false),
                907,
                cx,
                |s, _, _| s.paste(),
            ))
            .child(chips)
            .when(extra > 0., |v| {
                v.child(txt(
                    width - 62.,
                    y + 12.,
                    44.,
                    format!("{} 项", self.state.files.len()),
                    11.,
                    SUB,
                ))
            })
            .child(panel(16., 510. + extra, 134., 30., 8., CARD))
            .child(click(
                txt(width - 65., 525. + extra, 60., "全部历史", 12., TEAL),
                16,
                cx,
                |s, _, cx| s.open(History, cx),
            ));
        for (i, t) in ["最近收到", "最近发送"].into_iter().enumerate() {
            body = body.child(click(
                at(19. + i as f32 * 64., 513. + extra, 64., 24.)
                    .rounded(px(6.))
                    .when(self.tab == i, |s| {
                        s.bg(rgb(TINT)).font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(center(
                        32.,
                        12.,
                        64.,
                        t,
                        12.,
                        if self.tab == i { TEAL } else { SUB },
                    )),
                20 + i,
                cx,
                move |s, _, _| s.tab = i,
            ))
        }
        let recent: Vec<_> = self
            .records
            .iter()
            .filter(|r| r.sent == (self.tab == 1))
            .take(3)
            .collect();
        if recent.is_empty() {
            // MainView.ts:710-711 always shows recentNone until the first transfer.
            body = body.child(strong(center(
                width / 2.,
                562. + extra,
                340.,
                nekodrop_core::l10n::L::t(if self.tab == 1 {
                    "main.sentNone"
                } else {
                    "main.receivedNone"
                }),
                12.,
                SUB,
            )));
        }
        for (i, r) in recent.into_iter().enumerate() {
            body = body.child(self.row(r, i, 548. + extra + 48. * i as f32, width - 32., false, cx))
        }
        let viewport = height - top - 44.;
        root.child(
            at(0., top, width, height - top - 44.)
                .id("scroll")
                .track_scroll(&self.scroll)
                .overflow_y_scroll()
                .child(body.on_scroll_wheel(cx.listener(Self::wheel))),
        )
        .when(viewport < full, |root| {
            root.child(self.scrollbar(width - 6.5, 5., top, viewport,
                (viewport * viewport / full).max(28.).min(viewport), cx))
        })
        .child(
            at(0., height - 44., 420., 44.)
                .bg(rgb(CARD))
                .border_t_1()
                .border_color(rgb(EDGE)),
        )
        .child(icon(22., height - 22., "\u{e8b7}", 13., SUB))
        .child(txt(
            37.,
            height - 22.,
            247.,
            format!("保存到：  {}", self.folder),
            12.,
            SUB,
        ))
        .child(click(
            txt(296., height - 22., 46., "更改...", 12., TEAL),
            25,
            cx,
            |s, w, cx| {
                let dialog = rfd::AsyncFileDialog::new()
                    .set_title("选择保存文件夹")
                    .set_directory(&s.folder);
                pick_path(w, cx, dialog, true, |s, path, _| {
                    if s.demo {
                        s.folder = path.to_string_lossy().into_owned()
                    } else {
                        s.dispatch(live::Action::Settings(
                            serde_json::json!({"SaveFolder":path}),
                        ))
                    }
                });
            },
        ))
        .child(click(
            txt(343., height - 22., 74., "打开文件夹", 12., TEAL),
            26,
            cx,
            |s, _, cx| {
                if !s.demo && std::path::Path::new(&s.folder).is_dir() {
                    cx.open_with_system(s.folder.as_ref())
                }
            },
        ))
    }
}
#[cfg(test)]
#[::core::prelude::v1::test]
fn wpf_four_peers() {
    let r = orbit(386., 376.);
    assert_eq!(r, 121.);
    let (x, y) = node(0, 4, r);
    assert!((206. + x - 291.).abs() < 1. && (328. + y - 242.).abs() < 1.);
}

pub(super) fn wave(x: f32, y: f32, r: f32, t: f32) -> Div {
    let radius = r * (1. + 0.8 * motion::ease(t / 0.7));
    at(x - radius, y - radius, radius * 2., radius * 2.)
        .rounded_full()
        .border(px(2.))
        .border_color(rgb(GREEN))
        .opacity(0.7 * (1. - t / 0.7))
}
// RadarView.xaml: M16,25.5 L22,31.5 L34.5,19. Both diagonals have equal slope.
pub(super) fn check(scale: f32, t: f32) -> Div {
    let length = 18.5 * super::placement::bezier((t - 0.06) / 0.26, (0.3, 0.6, 0.2, 1.));
    at(31., 4., 50., 50.).child(
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                if length <= 0. {
                    return;
                }
                let pos = |x: f32, y: f32| {
                    b.origin + point(px(25. + scale * (x - 25.)), px(25. + scale * (y - 25.)))
                };
                let mut path = PathBuilder::stroke(px(2.6 * scale));
                path.move_to(pos(16., 25.5));
                path.line_to(pos(16. + length.min(6.), 25.5 + length.min(6.)));
                if length > 6. {
                    path.line_to(pos(16. + length, 37.5 - length));
                }
                if let Ok(shape) = path.build() {
                    w.paint_path(shape, rgb(GREEN));
                }
            },
        )
        .size_full(),
    )
}
