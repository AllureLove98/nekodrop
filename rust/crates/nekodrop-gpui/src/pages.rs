// SPDX-License-Identifier: GPL-2.0-only
use super::*;
impl Ui {
    pub(super) fn row(
        &self,
        r: &Record,
        i: usize,
        y: f32,
        width: f32,
        full: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let h = if full {
            56.
        } else if r.failed {
            32.
        } else {
            42.
        };
        let c = if r.failed { RED } else { TEAL };
        let glyph = if r.failed {
            "\u{e946}"
        } else if r.link {
            "\u{e71b}"
        } else if r.sent {
            "\u{e724}"
        } else {
            "\u{e896}"
        };
        let mut row = panel(16., y, width, h, 8., CARD).child(icon(
            if full { 19. } else { 17. },
            h / 2. - 1.,
            glyph,
            14.,
            c,
        ));
        if full {
            let id = r.id.clone();
            row = row
                .child(strong(txt(
                    39.,
                    19.,
                    width - 200.,
                    r.name.clone(),
                    13.,
                    INK,
                )))
                .child(txt(
                    39.,
                    37.,
                    width - 156.,
                    r.detail.clone(),
                    11.,
                    if r.failed { RED } else { SUB },
                ))
                .child(click(
                    icon(width - 26., 27., "\u{e711}", 8., SUB),
                    3000 + i,
                    cx,
                    move |s, _, _| {
                        if s.demo {
                            s.records.retain(|r| r.id != id)
                        } else {
                            s.dispatch(live::Action::Delete(Some(id.clone())))
                        }
                    },
                ))
        } else {
            row = row.child(
                at(34., 0., width - 114., h)
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .child(strong(label(r.peer.clone(), 12., INK)))
                    .child(label(format!(" · {}", r.name), 12., SUB))
                    .when(r.failed, |s| {
                        s.child(label(" · ", 12., SUB))
                            .child(label("传输未完成", 12., RED))
                    })
                    .when(self.demo && !r.failed, |s| {
                        s.child(label(" · 14:37", 12., SUB))
                    }),
            )
        }
        if !r.failed {
            let x = width
                - if full { 41. } else { 12. }
                - if r.sent && full { 48. } else { 0. }
                - if r.link { 66. } else { 44. };
            let path = r.path.clone();
            let copy = if path.is_empty() {
                r.name.clone()
            } else {
                path.clone()
            };
            row = row
                .child(click(
                    icon(x - 17., h / 2. - 1., "\u{e8c8}", 12., SUB),
                    1000 + i,
                    cx,
                    move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(copy.clone())),
                ))
                .child(click(
                    button(
                        x,
                        h / 2. - 14.,
                        if r.link { 66. } else { 44. },
                        if full { 28. } else { 26. },
                        if r.link { "打开链接" } else { "打开" },
                        false,
                    ),
                    2000 + i,
                    cx,
                    move |_, _, cx| {
                        if TransferHistory::is_web_url(&path) {
                            cx.open_url(&path)
                        } else if std::path::Path::new(&path).is_file() {
                            cx.reveal_path(path.as_ref())
                        }
                    },
                ));
            if r.sent && full {
                let path = r.path.clone();
                row = row.child(click(
                    button(width - 85., 13., 44., 28., "再发", false),
                    4000 + i,
                    cx,
                    move |s, _, cx| {
                        if !path.is_empty() {
                            s.stage_files(vec![path.clone()])
                        }
                        s.open(Send, cx)
                    },
                ))
            }
        }
        row
    }
    pub(super) fn history(&self, mut d: Div, cx: &mut Context<Self>) -> Div {
        d = d
            .child(panel(16., 55., 126., 30., 8., CARD))
            .child(self.field(152., 50., 352., 40., "搜索文件名、设备或链接...", cx))
            .child(at(0., 99., 520., 1.).bg(rgb(EDGE)));
        for (i, t) in ["全部", "收到", "发出"].into_iter().enumerate() {
            d = d.child(click(
                at(19. + 40. * i as f32, 58., 40., 24.)
                    .rounded(px(6.))
                    .when(self.tab == i, |s| {
                        s.bg(rgb(TINT)).font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(center(
                        20.,
                        12.,
                        40.,
                        t,
                        12.,
                        if i == self.tab { TEAL } else { SUB },
                    )),
                30 + i,
                cx,
                move |s, _, _| s.tab = i,
            ))
        }
        let query = self.edit.text.trim().to_lowercase();
        let rows = self
            .records
            .iter()
            .filter(|r| {
                query.is_empty()
                    || [&r.name, &r.peer, &r.path]
                        .iter()
                        .any(|s| s.to_lowercase().contains(&query))
            })
            .filter(|r| self.tab == 0 || r.sent == (self.tab == 2))
            .collect::<Vec<_>>();
        let mut list = div()
            .relative()
            .w_full()
            .h(px(20. + 64. * rows.len() as f32));
        for (i, r) in rows.iter().enumerate() {
            list = list.child(self.row(r, i, 12. + 64. * i as f32, 488., true, cx))
        }
        d.child(
            at(0., 100., 520., 476.)
                .id("records")
                .track_scroll(&self.scroll)
                .overflow_y_scroll()
                .child(list.on_scroll_wheel(cx.listener(Self::wheel))),
        )
        .child(
            at(0., 576., 520., 44.)
                .bg(rgb(CARD))
                .border_t_1()
                .border_color(rgb(EDGE)),
        )
        .child(txt(
            16.,
            598.,
            250.,
            format!("共 {} 条记录", rows.len()),
            12.,
            SUB,
        ))
        .child(click(
            txt(448., 598., 65., "清空历史", 12., SUB),
            902,
            cx,
            |s, _, _| {
                if rfd::MessageDialog::new()
                    .set_title("NekoDrop")
                    .set_description("清空全部传输记录？不会删除文件。")
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show()
                    == rfd::MessageDialogResult::Yes
                {
                    if s.demo {
                        s.records.clear()
                    } else {
                        s.dispatch(live::Action::Delete(None))
                    }
                }
            },
        ))
    }
    pub(super) fn settings(&self, mut d: Div, cx: &mut Context<Self>) -> Div {
        let tabs = [
            (16., "常规"),
            (58., "网络与接收"),
            (139., "账号"),
            (181., "互传与中继"),
            (262., "插件"),
            (304., "商店"),
            (346., "网卡与高级"),
            (427., "关于与更新"),
        ];
        d = d.child(at(0., 79., 560., 1.).bg(rgb(EDGE)));
        for (i, (x, t)) in tabs.into_iter().enumerate() {
            let width = t.chars().count() as f32 * 13.;
            if i == self.tab {
                d = d.child(at(x, 77., width, 2.).bg(rgb(TEAL)))
            }
            d = d.child(click(
                txt(
                    x,
                    59.,
                    width + 7.,
                    t,
                    13.,
                    if i == self.tab { INK } else { SUB },
                )
                .when(i == self.tab, |s| s.font_weight(FontWeight::SEMIBOLD)),
                950 + i,
                cx,
                move |s, _, cx| {
                    s.tab = i;
                    if i == 5 && s.prefs.shop.catalog.is_null() {
                        s.fetch(cx)
                    }
                    s.scroll = ScrollHandle::new();
                    s.glide = Default::default();
                    s.start = Instant::now()
                },
            ))
        }
        let mut cards = div().relative().w_full().h(px(680.));
        for (y, h, t) in [
            (16., 109., "本机显示名称"),
            (135., 65., "接收文件保存位置"),
            (210., 50., "按文件类型自动归类接收的文件"),
            (270., 58., "语言 / Language"),
            (338., 112., "主题色"),
            (460., 60., "本机图标"),
            (530., 65., "托盘图标"),
        ] {
            cards = cards
                .child(panel(16., y, 520., h, 8., CARD))
                .child(strong(txt(
                    31.,
                    y + if h == 60. || h == 58. { 29. } else { 24. },
                    318.,
                    t,
                    13.,
                    INK,
                )))
        }
        cards = cards
            .child(txt(
                31.,
                59.,
                480.,
                "附近的 iPhone、Mac、安卓手机和 LocalSend 里看到的这台电脑的名称",
                12.,
                SUB,
            ))
            .child(self.field(31., 74., 490., 36., "本机显示名称", cx))
            .child(txt(31., 178., 380., self.folder.clone(), 12., SUB))
            .child(click(
                button(466., 152., 55., 30., "更改...", false),
                931,
                cx,
                |s, _, _| {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        s.folder = p.to_string_lossy().into_owned()
                    }
                },
            ))
            .child(click(toggle(483., 225., self.sort), 50, cx, |s, _, _| {
                s.sort = !s.sort
            }))
            .child(panel(391., 285., 130., 28., 6., BG))
            .child(txt(401., 299., 100., "简体中文", 12., INK))
            .child(icon(506., 299., "\u{e70d}", 8., SUB))
            .child(txt(31., 380., 155., "按钮、开关和雷达的颜色", 12., SUB))
            .child(txt(233., 371., 70., "跟随系统", 12., SUB))
            .child(at(31., 398., 490., 1.).bg(rgb(EDGE)))
            .child(txt(
                31.,
                423.,
                322.,
                "拖入 .nekotheme 文件即可安装主题",
                11.,
                SUB,
            ))
            .child(button(382., 409., 75., 26., "导入主题...", false))
            .child(txt(467., 423., 60., "主题目录", 12., SUB))
            .child(txt(
                31.,
                572.,
                395.,
                "单色和 Windows 11 的系统图标一样，随任务栏深浅色变化",
                12.,
                SUB,
            ));
        for (i, color) in [
            0x0067c0, 0x5246ed, TEAL, 0xc50f3a, 0x111111, 0xfa5930, 0x1375fe, 0x89a520,
        ]
        .into_iter()
        .enumerate()
        {
            let x = if i == 7 { 198. } else { 310. + 32. * i as f32 };
            cards =
                cards.child(click(
                    at(x - 13., 358., 26., 26.)
                        .rounded_full()
                        .when(self.accent == i, |s| s.border_2().border_color(rgb(INK)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(div().size(px(18.)).rounded_full().bg(rgb(color)).when(
                            i >= 5,
                            |s| {
                                let (from, to) = match i {
                                    5 => (0xff3838, 0x01b2f0),
                                    6 => (0x38c5ff, 0x004cff),
                                    _ => (0x008044, 0xffb200),
                                };
                                s.bg(linear_gradient(
                                    135.,
                                    linear_color_stop(rgb(from), 0.25),
                                    linear_color_stop(rgb(to), 0.75),
                                ))
                            },
                        )),
                    70 + i,
                    cx,
                    move |s, _, _| s.accent = i,
                ))
        }
        cards = cards
            .child(panel(339., 475., 182., 30., 8., CARD))
            .child(panel(435., 548., 86., 30., 8., CARD));
        for (i, (x, y, t, w)) in [
            (342., 478., "自动", 40.),
            (385., 478., "▢ 台式机", 64.),
            (452., 478., "▱ 笔记本", 66.),
            (438., 551., "彩色", 40.),
            (478., 551., "单色", 40.),
        ]
        .into_iter()
        .enumerate()
        {
            let sel = if i < 3 {
                self.hub == i
            } else {
                self.tray == i - 3
            };
            cards = cards.child(click(
                at(x, y, w, 24.)
                    .rounded(px(6.))
                    .when(sel, |s| s.bg(rgb(TINT)).font_weight(FontWeight::SEMIBOLD))
                    .child(center(w / 2., 12., w, t, 12., if sel { TEAL } else { SUB })),
                80 + i,
                cx,
                move |s, _, _| if i < 3 { s.hub = i } else { s.tray = i - 3 },
            ))
        }
        if self.tab != 0 {
            cards = self.section(cx)
        }
        d.child(
            at(0., 80., 560., 584.)
                .id("cards")
                .track_scroll(&self.scroll)
                .overflow_y_scroll()
                .child(cards.on_scroll_wheel(cx.listener(Self::wheel))),
        )
        .child(
            at(
                553.,
                80. - f32::from(self.scroll.offset().y) * 292.
                    / f32::from(self.scroll.max_offset().height).max(1.),
                5.,
                292.,
            )
            .rounded_full()
            .bg(rgb(0xcccccc)),
        )
        .child(
            at(0., 664., 560., 56.)
                .bg(rgb(CARD))
                .border_t_1()
                .border_color(rgb(EDGE)),
        )
        .child(txt(16., 692., 398., self.prefs.message.clone(), 12., SUB))
        .child(click(
            button(422., 675., 58., 35., "取消", false),
            40,
            cx,
            |_, w, _| w.remove_window(),
        ))
        .child(click(
            button(488., 675., 57., 35., "保存", true),
            41,
            cx,
            |s, w, cx| {
                if s.demo || s.live.is_some() && !s.options.is_empty() {
                    s.save(w, cx);
                }
            },
        ))
    }
    pub(super) fn wifi(&self, mut d: Div) -> Div {
        if !self.demo {
            return d.child(txt(16., 64., 388., "未连接传输服务", 12., SUB));
        }
        d = d
            .child(strong(txt(16., 64., 200., "当前连接", 12., SUB)))
            .child(panel(16., 78., 388., 122., 8., 0xdbe7e8).border_color(rgb(TEAL)))
            .child(icon(40., 107., "\u{e701}", 18., TEAL))
            .child(strong(txt(61., 101., 210., "Office-5G", 13., INK)))
            .child(txt(61., 118., 200., "已连接 · WPA2", 12., GREEN))
            .child(button(319., 93., 70., 30., "断开连接", false))
            .child(at(31., 135., 358., 1.).bg(rgb(0xccdadb)))
            .child(txt(31., 153., 176., "IP: 192.168.0.5", 12., SUB))
            .child(txt(305., 153., 92., "网关: 192.168.0.1", 11., SUB))
            .child(txt(31., 177., 150., "打开登录页", 12., TEAL))
            .child(strong(txt(16., 228., 124., "附近的网络", 12., SUB)))
            .child(button(271., 215., 73., 25., "+ 隐藏网络", false))
            .child(button(350., 215., 54., 25., "刷新", false))
            .child(panel(16., 246., 388., 229., 8., CARD))
            .child(strong(txt(16., 499., 270., "已保存的网络（2）", 12., SUB)))
            .child(panel(16., 513., 388., 88., 8., CARD));
        for (i, (name, detail)) in [
            ("Office-5G", "WPA2 · -48 dBm"),
            ("Home-WiFi", "WPA2/WPA3 · -61 dBm"),
            ("Guest-5G", "WPA2 · -70 dBm"),
            ("CoffeeShop-Free", "开放 · -80 dBm"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 246. + 57. * i as f32;
            if i == 0 {
                d = d
                    .child(at(17., y + 1., 386., 56.).rounded_t(px(8.)).bg(rgb(TINT)))
                    .child(at(17., 514., 386., 41.).rounded_t(px(8.)).bg(rgb(TINT)))
                    .child(strong(txt(355., y + 29., 42., "已连接", 12., TEAL)))
            } else {
                d = d
                    .child(button(345., y + 14., 46., 30., "连接", false))
                    .child(at(17., y, 386., 1.).bg(rgb(EDGE)))
            }
            d = d
                .child(icon(
                    36.,
                    y + 29.,
                    ["\u{e701}", "\u{e874}", "\u{e873}", "\u{e872}"][i],
                    13.,
                    SUB,
                ))
                .child(strong(txt(54., y + 22., 200., name, 13., INK)))
                .child(txt(54., y + 38., 230., detail, 11., SUB));
            if i < 3 {
                d = d.child(icon([122., 132., 125.][i], y + 22., "\u{e72e}", 10., SUB))
            }
            if i < 2 {
                d = d.child(
                    at(133. + i as f32 * 10., y + 15., 42., 14.)
                        .rounded_full()
                        .bg(rgb(if i == 0 { CARD } else { TINT }))
                        .child(center(21., 7., 42., "已保存", 10., TEAL)),
                );
                let b = 534. + 44. * i as f32;
                d = d
                    .child(strong(txt(29., b, 162., name, 12., INK)))
                    .child(txt(217., b, 60., "自动连接", 11., SUB))
                    .child(toggle(267., b - 10., i == 0))
                    .child(if i == 1 {
                        button(315., b - 12., 40., 24., "连接", false)
                    } else {
                        txt(
                            320.,
                            b,
                            44.,
                            if i == 0 { "已连接" } else { "连接" },
                            11.,
                            TEAL,
                        )
                    })
                    .child(txt(365., b, 30., "忘记", 11., RED))
            }
        }
        d
    }
}
pub(super) fn toggle(x: f32, y: f32, on: bool) -> Div {
    panel(x, y, 38., 20., 10., if on { TEAL } else { CARD }).child(
        at(if on { 20. } else { 3. }, 3., 12., 12.)
            .rounded_full()
            .bg(rgb(if on { 0xffffff } else { SUB })),
    )
}
