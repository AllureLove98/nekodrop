// SPDX-License-Identifier: GPL-2.0-only
use super::*;
const DEVICES: [(&str, &str); 4] = [
    ("iPhone", "\u{e8ea}"),
    ("MacBook Air", "\u{e770}"),
    ("iPad Pro", "\u{e70a}"),
    ("iPhone 15 Pro Max", "\u{e8ea}"),
];
fn disc(x: f32, y: f32, r: f32, c: u32) -> Div {
    at(x - r, y - r, r * 2., r * 2.).rounded_full().bg(rgb(c))
}
// Keep the same asymmetric vertical allowance as RadarGeometry.For.
fn orbit(w: f32, h: f32) -> f32 {
    (w / 2. - 64.)
        .min(h / 2. - 33.)
        .min((h / 2. - 82.) / 0.93)
        .max(121.)
}
fn node(i: usize, n: usize, r: f32) -> (f32, f32) {
    let a = TAU * ((i as f32 + if n % 2 == 0 { 0.5 } else { 0. }) / n as f32 - 0.25);
    (r * a.cos(), r * a.sin())
}
pub(super) fn mark(x: f32, y: f32) -> Div {
    at(x - 8., y - 8., 16., 16.)
        .child(stroke(8., 8., 6.56, 5. / 6., 1. / 3., 1.28))
        .child(stroke(8., 8., 4.32, 5. / 6., 1. / 3., 1.28))
        .child(disc(8., 8., 1.92, TEAL))
}
fn arc(x: f32, y: f32, r: f32, p: f32) -> Div {
    stroke(x, y, r, p, -0.25, 3.)
        .child(disc(r, 0., 1.5, TEAL))
        .child(disc(
            r + r * (TAU * p).sin(),
            r - r * (TAU * p).cos(),
            1.5,
            TEAL,
        ))
}
fn stroke(x: f32, y: f32, r: f32, p: f32, offset: f32, thickness: f32) -> Div {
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
fn pointer(x: f32, base: f32, below: bool) -> Div {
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
                    let at = |x: f32, y: f32| b.origin + point(px(x), px(7. + sign * y));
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
    fn status(&self, i: usize) -> (&'static str, u32) {
        match i {
            0 => match self.response {
                1 => ("接收中 60% · 46.2 MB/s", TEAL),
                2 => ("已拒绝", SUB),
                3 => ("已接收", GREEN),
                _ => ("", SUB),
            },
            1 => ("发送中 42% · 48.5 MB/s", TEAL),
            2 => ("已发送", GREEN),
            _ => ("对方已拒绝", SUB),
        }
    }
    fn reply(&mut self, v: usize) {
        self.response = v;
        self.start = Instant::now()
    }
    fn stage(&self, width: f32, h: f32, win: &Window, cx: &mut Context<Self>) -> Div {
        let mut d = div().relative().w(px(width)).h(px(h));
        let (x, y) = (width / 2., h / 2. - if self.demo { 0. } else { 37. });
        let r = orbit(width, h);
        let t = self.start.elapsed().as_secs_f32();
        let device_x = if width > 384. && self.page == Main {
            x - 4.
        } else {
            x
        };
        let fade = if self.frozen { 1. } else { (t / 0.2).min(1.) };
        if self.mode == 0 {
            for radius in [r, r * 0.62] {
                d = d.child(
                    at(x - radius, y - radius, 2. * radius, 2. * radius)
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(0xe6e8eb)),
                )
            }
            let phase = if self.frozen { 0.8 } else { (t / 2.4).fract() };
            let ripple = 46. + phase * (r * 1.05 - 46.);
            if !self.frozen && self.demo && !self.offline && win.is_window_active() {
                win.request_animation_frame()
            }
            d = d
                .child(
                    at(x - ripple, y - ripple, 2. * ripple, 2. * ripple)
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(TEAL))
                        .opacity((1. - phase) * 0.23),
                )
                .child(disc(x, y, 46., 0xecf3f4))
                .child(
                    disc(x, y, 29., 0xd5e8e7)
                        .border(px(1.5))
                        .border_color(rgb(TEAL)),
                )
                .child(icon(x, y, "\u{e770}", 20., TEAL))
                .child(center(x, y + 46., 100., "本机", 11., SUB));
            if self.response == 1 {
                let share = if self.frozen {
                    0.6
                } else {
                    (t / 0.25).min(1.) * 0.6 + (t - 0.25).max(0.) / 2.75 * 0.4
                };
                d = d.child(arc(x, y, 33., share))
            }
        }
        if !self.demo || self.offline {
            return d.child(strong(center(
                x,
                h - 43.,
                width,
                if self.offline {
                    "已关闭"
                } else {
                    "未连接传输服务"
                },
                13.,
                INK,
            )));
        }
        for (i, (name, glyph)) in DEVICES.iter().copied().enumerate() {
            let (status, c) = self.status(i);
            let progress;
            let status = if i == 0 && self.response == 1 && !self.frozen {
                progress = format!(
                    "接收中 {:.0}% · 46.2 MB/s",
                    (t - 0.25).max(0.) / 2.75 * 40. + 60.
                );
                SharedString::from(progress)
            } else {
                SharedString::from(status)
            };
            if self.mode == 0 {
                let (dx, dy) = node(i, 4, r);
                let (a, b) = (device_x + dx, y + dy);
                if i == 0 && self.response == 0 {
                    d = d.child(disc(
                        a,
                        b,
                        32.5 * if self.frozen {
                            1.
                        } else {
                            1.02 - 0.08 * (TAU * t / 2.4).cos()
                        },
                        0xe0eceb,
                    ))
                }
                d = d.child(
                    disc(a, b, 25., 0xffffff)
                        .border_1()
                        .border_color(rgb(0xd1d1d1)),
                );
                if i == 1 {
                    d = d
                        .child(disc(a, b, 23.5, 0xededed))
                        .child(disc(a, b, 20., 0xffffff))
                        .child(arc(a, b, 22.5, 0.42))
                } else if i > 1 {
                    d = d.child(
                        at(a - 23.5, b - 23.5, 47., 47.)
                            .rounded_full()
                            .border(px(2.))
                            .border_color(rgb(if i == 2 { GREEN } else { 0x707070 })),
                    )
                }
                d = d
                    .child(icon(
                        a,
                        b,
                        if i == 2 { "\u{e73e}" } else { glyph },
                        if i == 2 { 21. } else { 18. },
                        if i == 2 { GREEN } else { INK },
                    ))
                    .child(strong(center(a, b + 37., 132., name, 12., INK)))
                    .child(center(a, b + 54., 132., status, 11., c));
            } else {
                let grid = self.mode == 2;
                let (a, b, ww, hh) = if grid {
                    (
                        10. + (i % 2) as f32 * width / 2.,
                        10. + (i / 2) as f32 * 150.,
                        width / 2. - 16.,
                        142.,
                    )
                } else {
                    (10., 10. + 66. * i as f32, width - 20., 58.)
                };
                let ask = i == 0 && self.response == 0;
                let mut row = panel(a, b, ww, hh, 8., if ask { 0xe0eceb } else { CARD })
                    .border_color(rgb(if ask { TEAL } else { EDGE }));
                let l = if grid { ww / 2. } else { 30. };
                row = row
                    .child(disc(l, 29., 18., TINT))
                    .child(icon(l, 29., glyph, 14., TEAL));
                if grid {
                    row = row
                        .child(strong(center(l, 63., ww, name, 13., INK)))
                        .child(center(l, 82., ww, status, 11., c))
                } else {
                    row = row
                        .child(strong(txt(60., 20., 176., name, 13., INK)))
                        .child(txt(
                            60.,
                            38.,
                            176.,
                            if ask { "可发送".into() } else { status },
                            12.,
                            c,
                        ))
                }
                let by = if grid { 98. } else { 13. };
                if ask {
                    row = row
                        .child(click(
                            button(ww - 117., by, 48., 30., "接受", true),
                            60,
                            cx,
                            |s, _, _| s.reply(1),
                        ))
                        .child(click(
                            button(ww - 63., by, 50., 30., "拒绝", false),
                            61,
                            cx,
                            |s, _, _| s.reply(2),
                        ))
                }
                if i == 1 {
                    row = row.child(
                        at(ww - 110., by + 12., 96., 6.)
                            .bg(rgb(0xeaeaea))
                            .rounded_full()
                            .child(at(0., 0., 40., 6.).rounded_full().bg(rgb(TEAL))),
                    )
                }
                if i == 2 {
                    row = row.child(strong(txt(ww - 63., by + 15., 60., "✓ 已发送", 12., GREEN)))
                }
                if i == 3 {
                    row = row.child(click(
                        button(ww - 63., by, 50., 30., "发送", false),
                        62,
                        cx,
                        |s, _, cx| s.open(Send, cx),
                    ))
                }
                d = d.child(row)
            }
        }
        if self.mode == 0 && self.response == 0 {
            let (dx, dy) = node(0, 4, r);
            let (a, b) = (device_x + dx, y + dy);
            let top = if self.page == Send { b - 103. } else { b + 69. };
            d = d
                .child(
                    panel(a - 70., top, 140., 70., 10., BG)
                        .border_color(rgb(0x45958f))
                        .shadow_md()
                        .opacity(fade)
                        .child(strong(center(69., 19., 136., "想发送 3 张照片", 11., INK)))
                        .child(click(
                            button(8., 32., 58., 25., "接受", true),
                            60,
                            cx,
                            |s, _, _| s.reply(1),
                        ))
                        .child(click(
                            button(72., 32., 58., 25., "拒绝", false),
                            61,
                            cx,
                            |s, _, _| s.reply(2),
                        )),
                )
                .child(
                    pointer(
                        a,
                        if self.page == Send { top + 70. } else { top },
                        self.page == Send,
                    )
                    .opacity(fade),
                )
        }
        d
    }
    pub(super) fn main_view(
        &self,
        mut root: Div,
        height: f32,
        win: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let send = self.page == Send;
        let width = if send {
            440.
        } else if height < 800. {
            412.
        } else {
            420.
        };
        let top = if send {
            100.
        } else if self.banner {
            85.
        } else {
            40.
        };
        if send {
            root = root
                .child(panel(16., 54., 408., 46., 8., CARD))
                .child(icon(36., 77., "\u{e7c3}", 14., TEAL))
                .child(strong(txt(
                    53.,
                    77.,
                    235.,
                    "IMG_2048.HEIC 等 2 项",
                    13.,
                    INK,
                )))
                .child(
                    at(301., 68., 22., 19.)
                        .rounded_full()
                        .bg(rgb(TINT))
                        .child(center(11., 9., 22., "2", 11., TEAL)),
                )
                .child(txt(335., 77., 97., "粘贴      清空", 12., SUB))
        } else {
            root = root
                .child(click(
                    panel(102., 5., 126., 28., 13., CARD)
                        .child(disc(12., 13., 3.5, if self.offline { SUB } else { GREEN }))
                        .child(txt(
                            20.,
                            13.,
                            90.,
                            if self.offline {
                                "已关闭"
                            } else if self.demo {
                                "已就绪，可收发"
                            } else {
                                "历史记录预览"
                            },
                            12.,
                            INK,
                        ))
                        .child(icon(112., 14., "\u{e70d}", 7., SUB)),
                    2,
                    cx,
                    |s, _, _| {
                        if s.demo {
                            s.offline = !s.offline
                        }
                    },
                ))
                .child(click(
                    at(266., 0., 80., 39.)
                        .child(icon(14., 20., "\u{e701}", 13., SUB))
                        .child(txt(
                            24.,
                            20.,
                            55.,
                            if self.demo { "Office-5G" } else { "Wi-Fi" },
                            12.,
                            SUB,
                        )),
                    3,
                    cx,
                    |s, _, cx| s.open(Wifi, cx),
                ))
                .child(click(
                    at(346., 0., 30., 39.).child(icon(15., 20., "\u{e713}", 14., SUB)),
                    4,
                    cx,
                    |s, _, cx| s.open(Settings, cx),
                ))
                .child(at(379., 13., 1., 14.).bg(rgb(EDGE)));
            if self.banner {
                root = root
                    .child(at(0., 40., 420., 45.).bg(rgb(0xdbe7e8)))
                    .child(strong(txt(
                        16.,
                        62.,
                        265.,
                        "发现新版本 v0.1.40（正式版）",
                        12.,
                        INK,
                    )))
                    .child(button(312., 48., 44., 28., "更新", true))
                    .child(click(
                        button(362., 48., 42., 28., "以后", false),
                        5,
                        cx,
                        |s, _, _| s.banner = false,
                    ))
            }
        }
        let h = if send { 430. } else { 378. };
        let mut body = div()
            .relative()
            .w(px(width))
            .h(px(if send { 499. } else { 690. }))
            .flex_shrink_0()
            .child(strong(txt(16., 27., 150., "附近的设备", 13., INK)))
            .child(panel(width - 190., 12., 174., 30., 8., CARD));
        for (i, (glyph, title)) in [
            ("\u{eb44}", "雷达"),
            ("\u{e8fd}", "列表"),
            ("\u{f0e2}", "网格"),
        ]
        .into_iter()
        .enumerate()
        {
            let c = if i == self.mode { TEAL } else { SUB };
            body = body.child(click(
                at(width - 187. + 56. * i as f32, 15., 56., 24.)
                    .rounded(px(6.))
                    .when(i == self.mode, |s| {
                        s.bg(rgb(TINT)).font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(icon(14., 12., glyph, 12., c))
                    .child(txt(23., 12., 32., title, 12., c)),
                10 + i,
                cx,
                move |s, _, _| s.mode = i,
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
            return root
                .child(at(0., top, width, 499.).child(body))
                .child(at(0., 599., 440., 51.).bg(rgb(CARD)))
                .child(txt(
                    16.,
                    625.,
                    250.,
                    "点击设备即可发送 · Win+Shift+D",
                    12.,
                    SUB,
                ))
                .child(click(
                    button(280., 610., 86., 30., "打开主窗口", false),
                    13,
                    cx,
                    |s, _, cx| s.open(Main, cx),
                ))
                .child(click(
                    button(374., 610., 50., 30., "关闭", false),
                    14,
                    cx,
                    |_, w, _| w.remove_window(),
                ));
        }
        body = body
            .child(
                panel(16., 444., width - 32., 52., 10., CARD)
                    .border_dashed()
                    .border_color(rgb(0xd4d4d4)),
            )
            .child(icon(35., 470., "\u{e7c3}", 14., SUB))
            .child(txt(
                50.,
                462.,
                202.,
                "拖放文件到这里，或直接拖到上方设",
                12.,
                SUB,
            ))
            .child(txt(50., 478., 70., "备上", 12., SUB))
            .child(click(
                button(width - 160., 456., 82., 28., "+ 添加文件", false),
                15,
                cx,
                |s, _, cx| {
                    if s.demo {
                        s.open(Send, cx)
                    }
                },
            ))
            .child(button(width - 74., 456., 46., 28., "粘贴", false))
            .child(panel(16., 510., 134., 30., 8., CARD))
            .child(click(
                txt(width - 65., 525., 60., "全部历史", 12., TEAL),
                16,
                cx,
                |s, _, cx| s.open(History, cx),
            ));
        for (i, t) in ["最近收到", "最近发送"].into_iter().enumerate() {
            body = body.child(click(
                at(19. + i as f32 * 64., 513., 64., 24.)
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
        for (i, r) in self
            .records
            .iter()
            .filter(|r| r.sent == (self.tab == 1))
            .take(3)
            .enumerate()
        {
            body = body.child(self.row(r, i, 548. + 48. * i as f32, width - 32., false, cx))
        }
        let viewport = height - top - 44.;
        if viewport < 690. {
            let pos = -f32::from(self.scroll.offset().y) * viewport / 690.;
            root = root.child(
                at(413.5, top + pos, 5., viewport * viewport / 690.)
                    .rounded_full()
                    .bg(rgb(0xcccccc)),
            );
        }
        root.child(
            at(0., top, width, height - top - 44.)
                .id("scroll")
                .track_scroll(&self.scroll)
                .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.notify()))
                .overflow_y_scroll()
                .child(body),
        )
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
            |s, _, cx| s.open(Settings, cx),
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
