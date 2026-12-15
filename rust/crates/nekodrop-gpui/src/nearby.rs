// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use radar::{arc, disc, node, pointer};
fn field<'a>(v: &'a serde_json::Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
impl Ui {
    pub fn nearby(
        &self,
        mut d: Div,
        w: f32,
        h: f32,
        r: f32,
        win: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let peers = &self.state.devices;
        let n = peers.len();
        if n == 0 {
            let (title, hint) = if self.live.is_none() && !self.demo {
                ("本地只读预览", "")
            } else if self.state.version == 0 {
                ("正在启动…", "")
            } else if self.state.online {
                ("正在寻找附近的设备…", "请确认对方已开启互传并保持亮屏")
            } else if self.state.options.iter().take(6).all(|x| !*x) {
                ("已关闭", "请在设置中开启传输协议")
            } else {
                ("等待传输服务", "请确认已安装服务并启用对应网络")
            };
            return d
                .child(strong(center(w / 2., h - 42., w, title, 13., INK)))
                .child(center(w / 2., h - 23., w, hint, 12., SUB));
        }
        let radar = self.mode == 0 && n <= 8;
        let grid = self.mode == 2;
        let mut list = div().relative().w(px(w)).h(px(if grid {
            n.div_ceil(2) as f32 * 150. + 12.
        } else {
            n as f32 * 66. + 12.
        }));
        let mut bubbles = vec![];
        let mut rx = 0.0f32;
        for (i, p) in peers.iter().enumerate() {
            let id = field(p, "id");
            let ask = &p["ask"];
            let rid = field(ask, "id");
            let incoming = !rid.is_empty();
            let waiting = incoming && ask["receiving"] != true;
            let name = field(p, "name").to_owned();
            let glyph = match field(p, "deviceKind") {
                "laptop" => "\u{e770}",
                "desktop" => "\u{e7f4}",
                "tablet" => "\u{e70a}",
                _ => "\u{e8ea}",
            };
            let done = p["state"] == "sent";
            let busy = p["busy"] == true;
            let color = if done {
                GREEN
            } else if p["state"] == "failed" {
                RED
            } else if busy || incoming {
                TEAL
            } else {
                SUB
            };
            let track = self.tracks.get(id);
            let animated = !self.still;
            let age = track.map_or(1., |t| t.born.elapsed().as_secs_f32());
            let offer = track.map_or(1., |t| t.offer.elapsed().as_secs_f32());
            let enter = if animated {
                motion::ease(age / 0.4)
            } else {
                1.
            };
            let fade = if animated {
                motion::ease(offer / 0.26)
            } else {
                1.
            };
            let progress = track.map_or(0., |t| t.value(false, !animated));
            if incoming && !waiting {
                rx = rx.max(track.map_or(0., |t| t.value(true, !animated)))
            }
            let status = if p["confirmCancel"] == true {
                "再次点击取消"
            } else if incoming {
                field(ask, if waiting { "wants" } else { "status" })
            } else {
                field(p, "status")
            }
            .to_owned();
            if animated && win.is_window_active() && (busy || incoming || age < 0.4) {
                win.request_animation_frame()
            }
            if radar {
                let (dx, dy) = track.map_or_else(|| node(i, n, r), |t| t.position(r, self.still));
                let dx = dx
                    - if self.page == Main && w > 384. {
                        4.
                    } else {
                        0.
                    };
                let (x, y) = (w / 2. + dx, h / 2. + dy);
                let scale = 0.8
                    + 0.2 * enter
                    + if done && animated {
                        0.12 * motion::pop(
                            track.map_or(1., |t| t.completed.elapsed().as_secs_f32()),
                        )
                    } else {
                        0.
                    };
                let mut item = at(x - 56., y - 29., 112., 93.).opacity(if p["stale"] == true {
                    0.45
                } else {
                    enter
                });
                if waiting {
                    item = item.child(disc(
                        56.,
                        29.,
                        32.5 * if animated { motion::breathe(offer) } else { 1. },
                        0xe0eceb,
                    ))
                }
                item = item
                    .child(
                        disc(56., 29., 25. * scale, 0xffffff)
                            .border(px(if done || p["state"] == "declined" {
                                2.
                            } else {
                                1.
                            }))
                            .border_color(rgb(if done {
                                GREEN
                            } else if p["state"] == "declined" {
                                0x707070
                            } else {
                                0xd1d1d1
                            })),
                    )
                    .child(icon(
                        56.,
                        29.,
                        if done { "\u{e73e}" } else { glyph },
                        19. * scale,
                        if done { GREEN } else { INK },
                    ))
                    .child(strong(center(56., 66., 112., name, 12., INK)));
                if !waiting {
                    item = item.child(center(56., 83., 128., status, 11., color))
                }
                if busy && progress > 0. {
                    item = item.child(arc(56., 29., 22.5, progress))
                }
                d = d.child(self.device(item, i, p, cx));
                if waiting {
                    let below = y < 105. || (self.page == Main && y < 125.);
                    let top = if below { y + 69. } else { y - 103. };
                    let left = (x - 70.).clamp(2., w - 142.);
                    let dy = if below { -6. } else { 6. } * (1. - fade);
                    let text = field(ask, "wants");
                    let wide = text.chars().count() > 11;
                    let bw = if wide { 224. } else { 140. };
                    let left = if wide {
                        (x - bw / 2.).clamp(2., w - bw - 2.)
                    } else {
                        left
                    };
                    let bh = if wide { 94. } else { 70. };
                    let top = if wide && !below {
                        (top - 24.).max(1.)
                    } else {
                        top
                    };
                    let bubble = panel(left, top + dy, bw, bh, 10., BG)
                        .shadow_md()
                        .border_color(rgb(0x45958f))
                        .opacity(fade)
                        .child(
                            at(6., if wide { 8. } else { 12. }, bw - 12., bh - 42.)
                                .overflow_hidden()
                                .text_center()
                                .text_size(px(11.))
                                .line_height(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(text.to_string()),
                        )
                        .child(self.answer(i, rid, true, 8., bh - 38., bw / 2. - 12., cx))
                        .child(self.answer(
                            i,
                            rid,
                            false,
                            bw / 2. + 2.,
                            bh - 38.,
                            bw / 2. - 12.,
                            cx,
                        ));
                    bubbles.push(bubble);
                    bubbles.push(
                        pointer(x, top + dy + if below { 0. } else { bh }, !below).opacity(fade),
                    )
                }
            } else {
                let (x, y, width, height) = if grid {
                    (
                        10. + (i % 2) as f32 * w / 2.,
                        10. + (i / 2) as f32 * 150.,
                        w / 2. - 16.,
                        142.,
                    )
                } else {
                    (10., 10. + i as f32 * 66., w - 20., 58.)
                };
                let mut row = panel(x, y, width, height, 8., if waiting { TINT } else { CARD })
                    .border_color(rgb(if waiting { TEAL } else { EDGE }))
                    .opacity(enter);
                let a = if grid { width / 2. } else { 30. };
                row = row
                    .child(disc(a, 29., 18., TINT))
                    .child(icon(a, 29., glyph, 14., TEAL));
                if grid {
                    row = row
                        .child(strong(center(a, 62., width, name, 13., INK)))
                        .child(center(a, 81., width, status, 11., color))
                } else {
                    row = row
                        .child(strong(txt(60., 19., width - 188., name, 13., INK)))
                        .child(txt(
                            60.,
                            37.,
                            width - 184.,
                            if status.is_empty() {
                                field(p, "protocolLabel").into()
                            } else {
                                status
                            },
                            11.,
                            color,
                        ))
                }
                let by = if grid { 98. } else { 15. };
                if waiting {
                    row = row
                        .child(self.answer(i, rid, true, width - 118., by, 48., cx))
                        .child(self.answer(i, rid, false, width - 63., by, 50., cx))
                } else if busy {
                    row = row.child(
                        at(width - 110., by + 10., 96., 6.)
                            .bg(rgb(EDGE))
                            .rounded_full()
                            .child(at(0., 0., 96. * progress, 6.).rounded_full().bg(rgb(TEAL))),
                    )
                } else if done {
                    row = row.child(strong(txt(
                        width - 63.,
                        by + 14.,
                        61.,
                        "✓ 已发送",
                        12.,
                        GREEN,
                    )))
                } else if !incoming {
                    row = row.child(button(
                        width - 63.,
                        by,
                        50.,
                        26.,
                        if done { "再发" } else { "发送" },
                        false,
                    ))
                }
                if waiting || incoming {
                    list = list.child(row)
                } else {
                    list = list.child(self.device(row, i, p, cx))
                }
            }
        }
        if !radar {
            return at(0., 0., w, h)
                .child(at(0., 0., w, h).id("peers").overflow_y_scroll().child(list));
        }
        if rx > 0. {
            d = d.child(arc(w / 2., h / 2., 33., rx))
        }
        d.children(bubbles)
    }
}
