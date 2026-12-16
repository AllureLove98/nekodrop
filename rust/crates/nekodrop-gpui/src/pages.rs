// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_core::{history::TransferRecord, media_and_folders::SendRules};

fn existing_items(record: &TransferRecord) -> Vec<String> {
    if record.is_link() && SendRules::is_sendable_url(&record.url) {
        return vec![record.url.clone()];
    }
    record
        .paths
        .iter()
        .filter(|p| std::path::Path::new(p).exists())
        .cloned()
        .collect()
}

fn history_actions(sent: bool, failed: bool, has_payload: bool) -> (bool, bool) {
    (!failed && has_payload, sent && has_payload)
}

impl Ui {
    fn history_payload(&self, id: &str) -> Option<&TransferRecord> {
        self.state.history.iter().find(|item| item.id == id)
    }
    fn missing_history_item(&mut self) {
        self.state.error = nekodrop_core::l10n::L::t("clip.missing");
    }
}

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
        let has_payload = self
            .history_payload(&r.id)
            .map_or(self.demo || !r.path.is_empty(), |v| {
                v.is_link() || !v.paths.is_empty()
            });
        let (can_open, can_resend) = history_actions(r.sent, r.failed, has_payload);
        // The action strip is right-aligned; the text column stops short of its
        // leftmost control instead of running underneath it.
        let open_w = if r.link { 66. } else { 44. };
        let open_x = width
            - if full { 41. } else { 12. }
            - if r.sent && full { 48. } else { 0. }
            - open_w;
        let strip_x = if can_open {
            open_x - 26.
        } else if full && can_resend {
            width - 85.
        } else {
            width - 46.
        };
        let text_w = strip_x - 47.;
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
                .child(strong(txt(39., 19., text_w, r.name.clone(), 13., INK)))
                .child(txt(
                    39.,
                    37.,
                    text_w,
                    r.detail.clone(),
                    11.,
                    if r.failed { RED } else { SUB },
                ))
                .child(click(
                    at(width - 46., 8., 44., 40.)
                        .child(icon(22., 20., "\u{e711}", 8., SUB)),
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
        if can_open {
            let x = open_x;
            let copy_id = r.id.clone();
            let open_id = r.id.clone();
            row = row
                .child(click(
                    icon(x - 17., h / 2. - 1., "\u{e8c8}", 12., SUB),
                    1000 + i,
                    cx,
                    move |s, _, _| {
                        let Some(item) = s.history_payload(&copy_id) else {
                            s.missing_history_item();
                            return;
                        };
                        let paths = item
                            .paths
                            .iter()
                            .map(std::path::PathBuf::from)
                            .collect::<Vec<_>>();
                        let result = nekodrop_win_shell::clipboard::set_clipboard_dual(
                            &paths,
                            item.is_link().then_some(item.url.as_str()),
                            item.is_received(),
                        );
                        if !result.ok {
                            s.state.error = result.error;
                        }
                    },
                ))
                .child(click(
                    button(
                        x,
                        h / 2. - 14.,
                        open_w,
                        if full { 28. } else { 26. },
                        if r.link { "打开链接" } else { "打开" },
                        false,
                    ),
                    2000 + i,
                    cx,
                    move |s, _, cx| {
                        let Some(item) = s.history_payload(&open_id) else {
                            s.missing_history_item();
                            return;
                        };
                        if item.is_link() && TransferHistory::is_web_url(&item.url) {
                            cx.open_url(&item.url);
                        } else if let Some(path) = item
                            .paths
                            .iter()
                            .map(std::path::Path::new)
                            .find(|p| p.exists())
                        {
                            if path.is_dir() {
                                let _ =
                                    std::process::Command::new("explorer.exe").arg(path).spawn();
                            } else {
                                cx.reveal_path(path);
                            }
                        } else {
                            s.missing_history_item();
                        }
                    },
                ));
        }
        if full && can_resend {
            let id = r.id.clone();
            row = row.child(click(
                button(width - 85., 13., 44., 28., "再发", false),
                4000 + i,
                cx,
                move |s, _, cx| {
                    let files = s
                        .history_payload(&id)
                        .map(existing_items)
                        .unwrap_or_default();
                    if files.is_empty() {
                        s.missing_history_item();
                        return;
                    }
                    s.dispatch(live::Action::Clear);
                    s.stage_files(files);
                    s.open(Send, cx)
                },
            ));
        }
        row
    }
    pub(super) fn history(&self, mut d: Div, cx: &mut Context<Self>) -> Div {
        d = d
            .child(panel(16., 55., 126., 30., 8., CARD))
            .child(self.field(152., 50., 352., 40., "搜索文件名、设备或链接...", cx))
            .child(at(0., 99., 520., 1.).bg(rgb(EDGE)));
        for (i, t) in ["全部", "收到", "发送"].into_iter().enumerate() {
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
        let overflow = f32::from(self.scroll.max_offset().height);
        let thumb = (476. * 476. / (476. + overflow)).max(28.);
        d.child(
            at(0., 100., 520., 476.)
                .id("records")
                .track_scroll(&self.scroll)
                .overflow_y_scroll()
                .when(rows.is_empty(), |s| {
                    // HistoryWindow.xaml:53 EmptyText Margin="0,48,0,0";
                    // windows.css .nd-history-empty margin-top:48px.
                    s.child(center(260., 58., 480., "暂无匹配的传输记录", 12., SUB))
                })
                .child(list.on_scroll_wheel(cx.listener(Self::wheel))),
        )
        .child(
            at(
                513.,
                100. - f32::from(self.scroll.offset().y) * (476. - thumb) / overflow.max(1.),
                5.,
                if overflow > 0. { thumb } else { 0. },
            )
            .rounded_full()
            .bg(rgb(0xcccccc)),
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
        .when(!self.records.is_empty(), |d| {
            d.child(click(
                txt(439., 598., 65., "清空历史", 12., SUB),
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
        })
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
        if !self.state.themes.is_empty() {
            d = d.on_drop(cx.listener(|s, drop: &ExternalPaths, _, cx| {
                let paths = Self::paths(drop);
                if paths.len() == 1 {
                    let name = paths[0].to_ascii_lowercase();
                    if name.ends_with(".nekotheme") || name.ends_with(".nekotheme.json") {
                        cx.stop_propagation();
                        s.perform("theme_file", serde_json::json!({"path":paths[0]}), cx);
                    }
                }
            }));
        }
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
                    s.flush_fields(cx);
                    s.prefs.shop.fields.open = None;
                    s.prefs.hardware.open=None;
                    s.prefs.network.picking=false;
                    s.prefs.general.targets.open=false;
                    if i==6{s.fetch_cards()}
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
        let dy = self.theme_extra();
        let show_float = self.prefs.installed["modules"].as_array()
            .map_or(self.demo, |list| list.iter().any(|v| v == "dragfloat"));
        let finder_y = 806. + dy + if show_float { 144. } else { 0. };
        let mut cards = div().relative().w_full().h(px(812. + dy + if show_float { 144. } else { 0. } + 114.));
        for (y, h, t) in [
            (16., 109., "本机显示名称"),
            (135., 65., "接收文件保存位置"),
            (210., 50., "按文件类型自动归类接收的文件"),
            (270., 58., "语言 / Language"),
            (460. + dy, 60., "本机图标"),
            (530. + dy, 65., "托盘图标"),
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
            .child(txt(
                31.,
                572. + dy,
                395.,
                "单色和 Windows 11 的系统图标一样，随任务栏深浅色变化",
                12.,
                SUB,
            ));
        if self.tab == 0 {
            cards = self.launch_controls(self.theme_controls(cards, cx),605.+dy,cx);
        }
        cards = cards
            .child(panel(339., 475. + dy, 182., 30., 8., CARD))
            .child(panel(435., 548. + dy, 86., 30., 8., CARD));
        for (i, (x, y, t, w)) in [
            (342., 478. + dy, "自动", 40.),
            (385., 478. + dy, "台式机", 64.),
            (452., 478. + dy, "笔记本", 66.),
            (438., 551. + dy, "彩色", 40.),
            (478., 551. + dy, "单色", 40.),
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
                    .child(if matches!(i, 1 | 2) {
                        let c = if sel { TEAL } else { SUB };
                        div()
                            .child(icon(
                                11.,
                                12.,
                                if i == 1 { "\u{e7f4}" } else { "\u{e7f8}" },
                                12.,
                                c,
                            ))
                            .child(txt(21., 12., w - 21., t, 12., c))
                    } else {
                        center(w / 2., 12., w, t, 12., if sel { TEAL } else { SUB })
                    }),
                80 + i,
                cx,
                move |s, _, _| if i < 3 { s.hub = i } else { s.tray = i - 3 },
            ))
        }
        if self.tab != 0 {
            cards = self.section(cx)
        } else if show_float {
            use nekodrop_core::l10n::L;
            let y = 806. + dy;
            let enabled = self.options.get(13) == Some(&true);
            let edge = self.float_choice.unwrap_or_else(|| match self.state.float_dock.as_str() {
                "custom" => "custom", "left" => "left", "top" => "top", "bottom" => "bottom", _ => "right",
            });
            let desc = |y, w, key| at(15., y, w, 39.).text_color(rgb(SUB))
                .text_size(px(11.)).line_height(px(16.)).child(L::t(key));
            let mut row = at(0., 68., 520., 64.)
                .child(strong(txt(15., 12., 248., L::t("set.dragFloatDock"), 12., INK)))
                .child(desc(24., 247., "set.dragFloatDockHint"))
                .child(panel(272., 12., 233., 30., 8., CARD));
            for (i, side) in ["right", "left", "top", "bottom"].into_iter().enumerate() {
                let sel = edge == side;
                let b = at(275. + i as f32 * 57., 15., 56., 24.).rounded(px(6.))
                    .when(sel, |b| b.bg(rgb(TINT)).font_weight(FontWeight::SEMIBOLD))
                    .child(center(28.,12.,56.,L::t(&format!("set.dragFloatDock.{side}")),12.,if sel { TEAL } else { SUB }));
                row = if enabled { row.child(click(b, 86500 + i, cx, move |s,_,_| s.float_choice = Some(side))) }
                    else { row.child(b) };
            }
            cards = cards.child(panel(16., y, 520., 134., 8., CARD)
                .child(strong(txt(15., 21., 425., L::t("set.dragFloat"), 13., INK)))
                .child(desc(34., 439., "set.dragFloatHint"))
                .child(row.opacity(if enabled {1.} else {0.45})))
                .child(self.switch(13,y+16.,cx));
        }
        if self.tab == 0 {
            use nekodrop_core::l10n::L;
            cards = cards
                .child(panel(16., finder_y, 520., 104., 8., CARD))
                .child(strong(txt(31., finder_y + 26., 400., L::t("set.finderLook"), 13., INK)))
                .child(
                    at(31., finder_y + 40., 420., 56.)
                        .overflow_hidden()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(rgb(SUB))
                        .child(L::t("set.finderLookHint")),
                )
                .child(click(
                    toggle(483., finder_y + 16., self.finder_look),
                    87,
                    cx,
                    move |s, _, _| s.finder_look = !s.finder_look,
                ));
        }
        if self.tab==0 {
            cards=self.target_card(cards,finder_y + 114.,cx);
        }
        let overflow=f32::from(self.scroll.max_offset().height);
        let thumb=(584.*584./(584.+overflow)).max(28.);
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
                80. - f32::from(self.scroll.offset().y) * (584.-thumb)/overflow.max(1.),
                5.,
                if overflow>0.{thumb}else{0.},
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
            |s, w, cx| {
                s.flush_fields(cx);
                w.remove_window()
            },
        ))
        .child(click(
            button(488., 675., 57., 35., "保存", true),
            41,
            cx,
            |s, w, cx| {
                if s.demo || s.live.is_some() && !s.options.is_empty() {
                    s.flush_fields(cx);
                    s.save(w, cx);
                }
            },
        ))
    }
}
pub(super) fn toggle(x: f32, y: f32, on: bool) -> Div {
    panel(x, y, 38., 20., 10., if on { TEAL } else { CARD }).child(
        at(if on { 20. } else { 3. }, 3., 12., 12.)
            .rounded_full()
            .bg(rgb(if on { ON_ACCENT } else { SUB })),
    )
}

#[cfg(test)]
mod history_tests {
    use super::{TransferRecord, existing_items, history_actions};

    #[test]
    fn failed_sent_record_can_retry_but_not_copy() {
        assert_eq!(history_actions(true, true, true), (false, true));
        assert_eq!(history_actions(false, true, true), (false, false));
        assert_eq!(history_actions(true, false, false), (false, false));
        assert_eq!(history_actions(false, false, true), (true, false));
    }

    #[test]
    fn retry_preserves_order_and_directories_after_missing_first_path() {
        let root = tempfile::tempdir().unwrap();
        let a = root.path().join("a.txt");
        std::fs::write(&a, b"test").unwrap();
        let mut record = TransferRecord::default();
        record.paths = vec![
            root.path().join("gone").display().to_string(),
            a.display().to_string(),
            root.path().display().to_string(),
        ];
        assert_eq!(existing_items(&record), record.paths[1..]);
        record.url = "https://example.org/".to_owned();
        assert_eq!(existing_items(&record), vec![record.url.clone()]);
    }
}
