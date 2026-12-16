// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_core::l10n::L;
use nekodrop_core::relay::{Relay, RelayEnd, RelayRule};
use nekodrop_core::settings::Settings;
use serde_json::json;
const KEYS: [&str; 14] = [
    "Discoverable",
    "LocalSendOn",
    "QuickShareOn",
    "HuaweiShareOn",
    "XiaomiShareOn",
    "MtaOn",
    "ShowTransferSpeed",
    "CheckUpdates",
    "PreviewUpdates",
    "DeleteInstallerAfterInstall",
    "AppleIdOn",
    "PreserveTimestamps",
    "AutoCopyReceivedText",
    "DragFloatWindow",
];
fn copy(x: f32, y: f32, w: f32, t: &'static str) -> Div {
    at(x, y, w, 68.)
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(rgb(SUB))
        .child(t)
}
impl Ui {
    pub fn save(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let mut patch = json!({});
        self.prefs.general.patch(&self.state,&mut patch);
        let name = self.edit.text.trim();
        if !name.is_empty() && name != self.name && name.chars().count() <= 64 {
            patch["DeviceName"] = json!(name);
            patch["DeviceNameFromPc"] = json!(null)
        }
        if self.accent != self.state.accent
            && self.state.themes.iter().any(|t| skin::id(t) == self.accent)
        {
            patch["Accent"] = json!(self.accent);
        }
        if self.hub != self.state.hub {
            patch["HubIcon"] = json!(["auto", "desktop", "laptop"][self.hub]);
        }
        if let Some(edge) = self.float_choice {
            patch["DragFloatDock"] = json!(edge);
            for k in ["DragFloatAnchor", "DragFloatX", "DragFloatY"] {
                patch[k] = json!(-1.0);
            }
        }
        if self.tray != self.state.tray {
            patch["TrayIcon"] = json!(["colour", "mono"][self.tray]);
        }
        if self.contacts != self.state.contacts {
            patch["Receive"] = json!(if self.contacts {
                "contacts"
            } else {
                "everyone"
            });
        }
        if self.sort != self.state.sort {
            patch["SortReceivedFiles"] = json!(self.sort)
        }
        if self.finder_look != self.state.finder_look {
            patch["FinderLook"] = json!(self.finder_look);
        }
        if self.folder != self.state.folder && !self.folder.is_empty() {
            patch["SaveFolder"] = json!(self.folder)
        }
        for (i, (old, new)) in self.state.options.iter().zip(&self.options).enumerate() {
            if old != new {
                patch[KEYS[i]] = json!(new)
            }
        }
        if self.prefs.busy {
            return;
        }
        if let Some([info, agent]) = &self.prefs.headers {
            let info = info.read(cx).text.trim();
            let agent = agent.read(cx).text.trim();
            if info.chars().count() > 256 || agent.chars().count() > 256 {
                self.prefs.message = "请求头不能超过 256 个字符".into();
                return;
            }
            if info != self.state.client_info {
                patch["AppleIdClientInfo"] = json!(info)
            }
            if agent != self.state.user_agent {
                patch["AppleIdUserAgent"] = json!(agent)
            }
        }
        if !self.options.get(10).copied().unwrap_or(false) && self.state.contacts {
            patch["Receive"] = json!("everyone");
        }
        let mut commands=match self.prefs.hardware.commands(&self.state.wifi){
            Ok(v)=>v,
            Err(e)=>{self.prefs.message=e;return}
        };
        self.prefs.network.collect(&self.state,&mut patch,&mut commands);
        {
            let relay = with_relay(self, |d| d.clone());
            if relay.rules != relay.base {
                patch["RelayRules"] = json!(Relay::save(&relay.rules));
            }
            if relay.keep != relay.keep_base {
                patch["MtaRelayKeepLocal"] = json!(relay.keep);
            }
            if let Some(on) = relay.on {
                if on != self.state.relay_on {
                    patch["RelayOn"] = json!(on);
                }
            }
        }
        if (patch == json!({}) && commands.is_empty()) || self.demo {
            w.remove_window();
            return;
        }
        let Some(l) = self.live.clone() else { return };
        self.prefs.busy = true;
        cx.spawn_in(w, async move |weak, cx| {
            let result = async{
                if !commands.is_empty(){l.request("hardware_options",json!(commands)).await?;}
                if patch!=json!({}){l.request("save", patch).await?;}
                Ok::<_,String>(())
            }.await;
            let _ = weak.update_in(cx, |ui, w, cx| {
                ui.prefs.busy = false;
                match result {
                    Ok(_) => w.remove_window(),
                    Err(e) => {
                        ui.prefs.message = e;
                        cx.notify()
                    }
                }
            });
        })
        .detach();
    }
    pub(super) fn switch(&self, index: usize, y: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let on = self.options.get(index).copied().unwrap_or(false);
        click(
            pages::toggle(483., y, on),
            800 + index,
            cx,
            move |s, _, _| {
                if let Some(v) = s.options.get_mut(index) {
                    *v = !*v
                }
            },
        )
    }
    pub fn section(&self, cx: &mut Context<Self>) -> Div {
        let mut list = div().relative().w_full().h(px(584.));
        let card = |y, h, title| {
            panel(16., y, 520., h, 8., CARD).child(strong(txt(14., 23., 464., title, 13., INK)))
        };
        match self.tab {
            1 => return self.network_page(cx),
            2 => return self.apple_section(cx),
            3 => {
                let has=|id:&str|self.prefs.installed["modules"].as_array().map_or(self.demo,|v|v.iter().any(|m|m==id));
                let mut top=16.;
                for (key, module, h, title, desc) in [
                    (
                        5,
                        "mta",
                        82.,
                        "启用 OPPO 互传（同局域网）　 实验性",
                        "纯用户态蓝牙发现 + 局域网直传，无需额外驱动。支持 OPPO / 一加 / 真我手机双向互传；请保持手机与电脑处于同一 Wi-Fi 局域网。",
                    ),
                    (
                        1,
                        "localsend",
                        81.,
                        "启用 LocalSend 互传（同局域网）　 实验性",
                        "和装了 LocalSend 的手机、电脑互传（安卓、iPhone、Mac、Windows、Linux 都行），需要在同一个 Wi-Fi 或局域网里。使用 TCP / UDP 53317 端口。",
                    ),
                    (
                        2,
                        "quickshare",
                        97.,
                        "启用 Quick Share 互传（同局域网）　 实验性",
                        "与 Android 系统 Quick Share 在同一局域网收发文件，无需手机另装应用。接收前请在两台设备核对验证码。请使用「所有人」可见。",
                    ),
                    (
                        3,
                        "huaweishare",
                        97.,
                        "启用华为分享（同局域网）　 实验性",
                        "与华为、鸿蒙手机和平板的「华为分享」在同一局域网收发文件，无需手机另装应用。首次传输请在手机的华为分享中选择「所有人可见」。使用 UDP 5684。",
                    ),
                    (
                        4,
                        "xiaomi",
                        129.,
                        "启用小米澎湃 OS 互传　 实验性",
                        "电脑 ↔ 手机：首次用小米账号扫码登录后，同一局域网内可直接发现并双向收发。手机 → 电脑请在文件管理中长按文件 → 发送 → 我的笔记本。",
                    ),
                ] {
                    if !has(module){continue}
                    let y=top;
                    if module=="xiaomi"{
                        let (next,height)=self.xiaomi_card(list,y,title,desc,cx);
                        list=next;
                        top+=height+10.;
                        continue
                    }
                    top+=h+10.;
                    list = list
                        .child(card(y, h, title))
                        .child(copy(31., y + 36., 432., desc))
                        .child(self.switch(key, y + h / 2. - 10., cx));
                }
                if has("relay"){
                    let (next,height)=self.relay_card(list,top,cx);
                    list=next;
                    top+=height+10.;
                }
                if let Some(plugins) = self.prefs.installed["plugins"].as_array() {
                    for (i, p) in plugins
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| p["category"] == "protocol")
                    {
                        let (card, height) = self.option_card(i, p, top, true, cx);
                        list = list.child(card);
                        top += height + 10.;
                    }
                }
                list = list.h(px(top + 10.));
            }
            4 => return self.modules(cx),
            5 => return self.store(cx),
            6 => return self.hardware_page(cx),
            7 => {
                let release = self.state.update_tag.clone();
                list = list
                    .child(card(16., 344., "nekodrop 3.2.5-alpha"))
                    .child(txt(
                        31.,
                        61.,
                        393.,
                        if self.state.update_status.is_empty() {
                            "Windows 10 / 11 x64".to_owned()
                        } else {
                            self.state.update_status.clone()
                        },
                        12.,
                        SUB,
                    ))
                    .child(click(
                        button(
                            435.,
                            46.,
                            94.,
                            30.,
                            if release.is_some() {
                                "下载并安装"
                            } else {
                                "立即检查更新"
                            },
                            release.is_some(),
                        ),
                        930,
                        cx,
                        move |ui, _, _| ui.dispatch(live::Action::Update(release.clone())),
                    ))
                    .child(at(31., 80., 490., 1.).bg(rgb(EDGE)))
                    .child(txt(31., 102., 420., "自动检查更新", 13., INK))
                    .child(self.switch(7, 92., cx))
                    .child(txt(31., 134., 420., "包括预览版", 13., INK))
                    .child(self.switch(8, 124., cx))
                    .child(copy(
                        31.,
                        145.,
                        430.,
                        "只提示，不会自行安装。安装前会核对 GitHub 公布的 SHA-256。",
                    ))
                    .child(txt(31., 181., 420., "更新下载源", 13., INK))
                    .child(copy(
                        31.,
                        194.,
                        410.,
                        "自动先试 GitHub，失败再依次试镜像源。",
                    ))
                    .child(at(31., 236., 490., 1.).bg(rgb(EDGE)))
                    .child(txt(31., 257., 430., "安装完成后自动删除安装包", 13., INK))
                    .child(self.switch(9, 255., cx))
                    .child(copy(
                        31.,
                        270.,
                        435.,
                        "只在安装成功时删除，安装失败或中途取消时保留。",
                    ))
            }
            _ => {}
        }
        list
    }

    /// 设置 › 互传与中继 › 中继：按规则转发。
    ///
    /// 卡片自己维护草稿状态（规则表、来源/去向选择、扫描、保留本地），
    /// 保存时由 `save()` 写回 `RelayRules` / `MtaRelayKeepLocal` / `RelayOn`。
    pub(super) fn relay_card(
        &self,
        mut list: Div,
        y: f32,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        const X: f32 = 31.;
        const W: f32 = 490.;
        const ID: usize = 920_000;
        const RAIL: u32 = 0xc4c9cf;
        const WARN: u32 = 0xbf6a02;
        const PALETTE: [u32; 4] = [TEAL, 0x2e9e5b, 0xd08010, 0x8e5bd6];
        let draft = with_relay(self, |d| d.clone());
        let ends = self.relay_ends(&draft.rules);
        let settings = self.relay_settings();
        let blockers = draft
            .rules
            .iter()
            .map(|r| Relay::blocker(r, &settings))
            .collect::<Vec<_>>();

        // 流程图：左列来源、中间本机、右列去向，最多画四行。
        let mut srcs: Vec<RelayEnd> = Vec::new();
        let mut tgts: Vec<RelayEnd> = Vec::new();
        for r in &draft.rules {
            if !srcs.iter().any(|e| e.same(&r.from)) {
                srcs.push(r.from.clone());
            }
            if !tgts.iter().any(|e| e.same(&r.to)) {
                tgts.push(r.to.clone());
            }
        }
        srcs.truncate(4);
        tgts.truncate(4);
        let rows = srcs.len().max(tgts.len()).max(1);
        let lane = 46.;
        let rows_h = lane * rows as f32 - 10.;
        let flow_h = 18. + rows_h + 24.;

        let mut rules_h = 0.;
        for why in &blockers {
            rules_h += if why.is_empty() { 34. } else { 52. } + 6.;
        }
        if draft.rules.is_empty() {
            rules_h = 26.;
        }

        let fy = y + 88.;
        let py = fy + flow_h + rules_h + 8.;
        let by = py + 38.;
        let sy = by + 36.;
        let sep = sy + 38.;
        let ky = sep + 12.;
        let h = ky + 64. - y;

        list = list.child(panel(16., y, 520., h, 8., CARD));
        list = list.child(strong(txt(X, y + 22., 340., L::t("relay.title"), 13., INK)));
        let on = draft.on.unwrap_or(self.state.relay_on);
        list = list.child(click(
            pages::toggle(X + 436., y + 13., on),
            ID + 5,
            cx,
            move |s, _, _| {
                with_relay(s, |d| {
                    d.on = Some(!on);
                    d.status.clear();
                })
            },
        ));
        list = list.child(para(X, y + 34., 440., 48., L::t("relay.hint"), 11., SUB));

        // 列标题与连线
        list = list.child(txt(X, fy, 130., L::t("relay.colFrom"), 10.5, SUB));
        list = list.child(center(276., fy, 92., L::t("relay.colPc"), 10.5, SUB));
        list = list.child(txt(358., fy, 130., L::t("relay.colTo"), 10.5, SUB));
        let t0 = fy + 18.;
        let mid = t0 + rows_h / 2.;
        let lane_y = |i: usize| t0 + i as f32 * lane + 18.;
        if !srcs.is_empty() {
            let top = lane_y(0) - 1.;
            let bot = lane_y(srcs.len() - 1);
            list = list.child(at(213., top - 1., 2., bot - top + 2.).bg(rgb(RAIL)));
            list = list.child(at(214., mid - 1., 16., 2.).bg(rgb(RAIL)));
            for i in 0..srcs.len() {
                list = list.child(at(194., lane_y(i) - 1., 20., 2.).bg(rgb(RAIL)));
            }
        }
        if !tgts.is_empty() {
            let top = lane_y(0) - 1.;
            let bot = lane_y(tgts.len() - 1);
            list = list.child(at(322., mid - 1., 18., 2.).bg(rgb(RAIL)));
            list = list.child(at(339., top - 1., 2., bot - top + 2.).bg(rgb(RAIL)));
            for i in 0..tgts.len() {
                list = list.child(at(340., lane_y(i) - 1., 18., 2.).bg(rgb(RAIL)));
            }
        }
        list = list.child(panel(230., mid - 21., 92., 42., 8., CARD));
        list = list.child(center(276., mid, 88., "nekodrop", 11.5, INK));
        for (i, e) in srcs.iter().enumerate() {
            let by = lane_y(i) - 18.;
            list = list
                .child(panel(X, by, 163., 36., 6., PANEL))
                .child(txt(X + 9., by + 13., 145., e.name.clone(), 12., INK))
                .child(txt(
                    X + 9.,
                    by + 26.,
                    145.,
                    RelayEnd::protocol_label(&e.protocol),
                    10.,
                    SUB,
                ));
        }
        for (i, e) in tgts.iter().enumerate() {
            let by = lane_y(i) - 18.;
            list = list
                .child(
                    panel(358., by, 163., 36., 6., PANEL)
                        .border_color(rgb(PALETTE[i % PALETTE.len()])),
                )
                .child(txt(367., by + 13., 145., e.name.clone(), 12., INK))
                .child(txt(
                    367.,
                    by + 26.,
                    145.,
                    RelayEnd::protocol_label(&e.protocol),
                    10.,
                    SUB,
                ));
        }
        if draft.rules.is_empty() {
            list = list.child(center(
                276.,
                t0 + rows_h / 2.,
                470.,
                L::t("relay.noRulesFlow"),
                11.5,
                SUB,
            ));
        }
        list = list.child(txt(
            X,
            t0 + rows_h + 6.,
            470.,
            L::t("relay.others"),
            10.5,
            SUB,
        ));

        // 规则表
        let mut ry = fy + flow_h;
        if draft.rules.is_empty() {
            list = list.child(txt(X, ry + 13., W, L::t("relay.noRules"), 11.5, SUB));
            ry += 26.;
        }
        for (i, r) in draft.rules.iter().enumerate() {
            let why = &blockers[i];
            let rh = if why.is_empty() { 34. } else { 52. };
            let line = if why.is_empty() { 17. } else { 15. };
            list = list.child(panel(X, ry, W, rh, 6., PANEL));
            list = list.child(
                at(X, ry + 7., 3., rh - 14.)
                    .rounded(px(2.))
                    .bg(rgb(PALETTE[i % PALETTE.len()])),
            );
            list = list.child(txt(
                X + 13.,
                ry + line,
                306.,
                format!("{} → {}", r.from.name, r.to.name),
                12.5,
                INK,
            ));
            list = list.child(
                at(360., ry + line - 9., 118., 18.)
                    .flex()
                    .items_center()
                    .justify_end()
                    .child(label(
                        format!(
                            "{} · {}",
                            RelayEnd::protocol_label(&r.from.protocol),
                            RelayEnd::protocol_label(&r.to.protocol)
                        ),
                        9.5,
                        SUB,
                    )),
            );
            if !why.is_empty() {
                list = list.child(txt(
                    X + 13.,
                    ry + 34.,
                    430.,
                    format!("⚠ {why}"),
                    10.5,
                    WARN,
                ));
            }
            list = list.child(click(
                center(X + W - 16., ry + rh / 2., 22., "✕", 12., SUB),
                ID + i,
                cx,
                move |s, _, _| {
                    with_relay(s, |d| {
                        if i < d.rules.len() {
                            d.rules.remove(i);
                        }
                        d.status.clear();
                    })
                },
            ));
            ry += rh + 6.;
        }

        // 来源 / 去向
        let (ft, fc) = match &draft.from {
            Some(e) => (e.label(), INK),
            None => (L::t("relay.from"), SUB),
        };
        let (tt, tc) = match &draft.to {
            Some(e) => (e.label(), INK),
            None => (L::t("relay.to"), SUB),
        };
        let open_from = draft.open == Some(0);
        let open_to = draft.open == Some(1);
        list = list.child(panel(X, py, 205., 30., 6., if open_from { TINT } else { PANEL }));
        list = list.child(txt(X + 10., py + 15., 168., ft, 12., fc));
        list = list.child(icon(X + 188., py + 15., "\u{e70d}", 9., SUB));
        list = list.child(click(at(X, py, 205., 30.), ID + 100, cx, move |s, _, _| {
            with_relay(s, |d| d.open = if d.open == Some(0) { None } else { Some(0) });
        }));
        list = list.child(center(251., py + 15., 24., "→", 12., SUB));
        list = list.child(panel(266., py, 205., 30., 6., if open_to { TINT } else { PANEL }));
        list = list.child(txt(276., py + 15., 168., tt, 12., tc));
        list = list.child(icon(455., py + 15., "\u{e70d}", 9., SUB));
        list = list.child(click(at(266., py, 205., 30.), ID + 101, cx, move |s, _, _| {
            with_relay(s, |d| d.open = if d.open == Some(1) { None } else { Some(1) });
        }));

        // 添加 / 双向 / 扫描
        list = list.child(click(
            chip(X, by, 96., 30., L::t("relay.add"), true),
            ID + 102,
            cx,
            move |s, _, _| relay_push(s, false),
        ));
        list = list.child(click(
            chip(135., by, 112., 30., L::t("relay.addBoth"), false),
            ID + 103,
            cx,
            move |s, _, _| relay_push(s, true),
        ));
        let scanning = draft.scanning;
        let mut scan = chip(255., by, 118., 30., L::t("relay.scan"), false);
        if scanning {
            scan = scan.opacity(0.45);
        }
        list = list.child(click(scan, ID + 104, cx, move |s, _, cx| {
            if with_relay(s, |d| d.scanning) {
                return;
            }
            with_relay(s, |d| {
                d.scanning = true;
                d.status.clear();
            });
            if let Some(l) = s.live.clone() {
                l.send(live::Action::Look(true, true));
            }
            cx.spawn(async move |weak, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(8))
                    .await;
                let _ = weak.update(cx, |ui, cx| {
                    with_relay(ui, |d| d.scanning = false);
                    cx.notify()
                });
            })
            .detach();
        }));

        if !draft.rules.is_empty() {
            let working = blockers.iter().filter(|b| b.is_empty()).count();
            let note = if working == draft.rules.len() {
                L::f("relay.rulesCount", &[&draft.rules.len()])
            } else {
                L::f("relay.rulesSome", &[&working, &draft.rules.len()])
            };
            list = list.child(
                at(373., by + 12., 148., 18.)
                    .flex()
                    .items_center()
                    .justify_end()
                    .child(label(note, 10.5, SUB)),
            );
        }
        let (st, sc) = if scanning {
            (L::t("relay.scanning"), TEAL)
        } else {
            (draft.status.clone(), SUB)
        };
        list = list.child(para(X, sy, W, 34., st, 11., sc));

        // 保留本地
        list = list.child(at(X, sep, W, 1.).bg(rgb(EDGE)));
        let keep = draft.keep;
        list = list.child(click(
            pages::toggle(X, ky, keep),
            ID + 6,
            cx,
            move |s, _, _| {
                with_relay(s, |d| d.keep = !d.keep);
            },
        ));
        list = list.child(strong(txt(X + 50., ky + 10., 430., L::t("mta.keepLocal"), 12., INK)));
        list = list.child(para(
            X + 50.,
            ky + 24.,
            430.,
            38.,
            L::t("mta.keepLocalHint"),
            11.,
            SUB,
        ));

        // 设备下拉
        if let Some(which) = draft.open {
            let pick_x = if which == 0 { X } else { 266. };
            let n = ends.len().min(6);
            let mh = if ends.is_empty() {
                34.
            } else {
                8. + n as f32 * 30.
            };
            // 下面放不下就往上翻，别被卡片边界切掉。
            let pm = if py + 34. + mh > y + h {
                (py - mh - 4.).max(y + 4.)
            } else {
                py + 34.
            };
            list = list.child(
                at(16., y, 520., h).occlude().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|s, _, _, _| {
                        with_relay(s, |d| d.open = None);
                    }),
                ),
            );
            let mut menu = panel(pick_x, pm, 205., mh, 6., CARD)
                .shadow_md()
                .occlude()
                .id(("relay-picker", which as usize));
            if ends.is_empty() {
                menu = menu.child(txt(10., 17., 185., L::t("def.noNearby"), 11.5, SUB));
            }
            for (i, e) in ends.iter().take(6).enumerate() {
                let opt = e.clone();
                let sel = if which == 0 {
                    draft.from.as_ref().is_some_and(|v| v.same(&opt))
                } else {
                    draft.to.as_ref().is_some_and(|v| v.same(&opt))
                };
                let mut row = at(4., 4. + i as f32 * 30., 197., 30.);
                if sel {
                    row = row.bg(rgb(TINT)).rounded(px(5.));
                }
                let id = ID + if which == 0 { 200 + i } else { 300 + i };
                let entry = click(row, id, cx, move |s, _, _| {
                    let opt = opt.clone();
                    with_relay(s, |d| {
                        if which == 0 {
                            d.from = Some(opt);
                        } else {
                            d.to = Some(opt);
                        }
                        d.open = None;
                        d.status.clear();
                    })
                });
                menu = menu.child(entry.child(txt(10., 15., 179., e.label(), 12., INK)));
            }
            list = list.child(menu);
        }
        (list, h)
    }

    /// 中继可选的设备端点：已有规则里的端点 + 当前发现的设备。
    fn relay_ends(&self, rules: &[RelayRule]) -> Vec<RelayEnd> {
        let mut out: Vec<RelayEnd> = Vec::new();
        let mut push = |e: RelayEnd| {
            if !out.iter().any(|v| v.same(&e)) {
                out.push(e);
            }
        };
        for r in rules {
            push(r.from.clone());
            push(r.to.clone());
        }
        for d in &self.state.devices {
            let Some(obj) = d.as_object() else { continue };
            let flag = |k: &str| obj.get(k).and_then(|v| v.as_bool()).unwrap_or(false);
            if flag("forAsk") || flag("stale") {
                continue;
            }
            let Some(id) = obj.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            let name = obj.get("name").and_then(|v| v.as_str()).unwrap_or(id);
            let protocol = match obj.get("protocol").and_then(|v| v.as_str()) {
                None | Some("") => RelayEnd::AIRDROP,
                Some(RelayEnd::XIAOMI_LYRA) => RelayEnd::XIAOMI,
                Some(v) => v,
            };
            if !RelayEnd::supports(protocol) {
                continue;
            }
            let key = if protocol == RelayEnd::LOCAL_SEND { id } else { name };
            push(RelayEnd::new(protocol, key, name));
        }
        out
    }

    /// 用界面上尚未保存的开关值拼一份设置，供 `Relay::blocker` 判断规则可用性。
    fn relay_settings(&self) -> Settings {
        let o = |i: usize| self.options.get(i).copied().unwrap_or(false);
        Settings {
            discoverable: o(0),
            local_send_on: o(1),
            quick_share_on: o(2),
            huawei_share_on: o(3),
            xiaomi_share_on: o(4),
            mta_on: o(5),
            ..Settings::default()
        }
    }
}

/// 中继编辑器草稿。`Ui` 不能加字段，状态就跟着这里走；
/// 每个设置窗口一个 `owner`，换窗口时从磁盘重新读。
#[derive(Clone, Default)]
struct RelayDraft {
    owner: u64,
    rules: Vec<RelayRule>,
    base: Vec<RelayRule>,
    keep: bool,
    keep_base: bool,
    on: Option<bool>,
    from: Option<RelayEnd>,
    to: Option<RelayEnd>,
    open: Option<u8>,
    status: String,
    scanning: bool,
}

impl RelayDraft {
    fn load(ui: &Ui, owner: u64) -> Self {
        let mut d = Self {
            owner,
            ..Self::default()
        };
        if ui.demo {
            let air = |n: &str| RelayEnd::new(RelayEnd::AIRDROP, n, n);
            d.rules = vec![
                RelayRule {
                    from: air("iPhone"),
                    to: air("MacBook Air"),
                },
                RelayRule {
                    from: air("iPhone 15 Pro Max"),
                    to: air("iPad Pro"),
                },
            ];
            d.on = Some(true);
            d.keep = true;
            d.from = Some(air("iPhone"));
            d.to = Some(air("MacBook Air"));
        } else if let Ok(paths) = AppPaths::discover() {
            if let Ok(s) = SettingsRepository(paths.settings).load() {
                d.rules = Relay::load(&s.relay_rules);
                d.keep = s.mta_relay_keep_local;
                d.on = Some(s.relay_on);
            }
        }
        d.base = d.rules.clone();
        d.keep_base = d.keep;
        d
    }
}

static RELAY: std::sync::Mutex<Option<RelayDraft>> = std::sync::Mutex::new(None);

fn relay_mark(ui: &Ui) -> u64 {
    ui.prefs
        .headers
        .as_ref()
        .map_or(0, |h| h[0].entity_id().as_u64())
}

fn with_relay<T>(ui: &Ui, f: impl FnOnce(&mut RelayDraft) -> T) -> T {
    let mark = relay_mark(ui);
    let mut slot = RELAY.lock().unwrap_or_else(|e| e.into_inner());
    let stale = match slot.as_ref() {
        Some(d) => mark != 0 && d.owner != mark,
        None => true,
    };
    if stale {
        *slot = Some(RelayDraft::load(ui, mark));
    }
    let draft = slot.get_or_insert_with(RelayDraft::default);
    f(draft)
}

/// 添加规则（`both` 时同时加一条反向规则），结果写进状态行。
fn relay_push(ui: &mut Ui, both: bool) {
    with_relay(ui, |d| {
        let (Some(from), Some(to)) = (d.from.clone(), d.to.clone()) else {
            d.status = L::t("relay.pickBoth");
            return;
        };
        if from.same(&to) {
            d.status = L::t("relay.samePair");
            return;
        }
        match Relay::add(
            &mut d.rules,
            RelayRule {
                from: from.clone(),
                to: to.clone(),
            },
        ) {
            None => d.status = L::t("relay.samePair"),
            Some(true) => d.status = L::f("relay.replaced", &[&from.name, &to.name]),
            Some(false) => d.status = L::f("relay.replacedSome", &[&from.name, &to.name]),
        }
        if both {
            Relay::add(&mut d.rules, RelayRule { from: to, to: from });
        }
    });
}

fn para(x: f32, y: f32, w: f32, h: f32, t: String, size: f32, c: u32) -> Div {
    at(x, y, w, h)
        .text_size(px(size))
        .line_height(px(size + 4.))
        .text_color(rgb(c))
        .child(t)
}

fn chip(x: f32, y: f32, w: f32, h: f32, t: String, primary: bool) -> Div {
    panel(x, y, w, h, 6., if primary { TEAL } else { skin::DIALOG })
        .border_color(rgb(if primary { TEAL } else { 0xd6d6d6 }))
        .flex()
        .items_center()
        .justify_center()
        .child(label(t, 12., if primary { ON_ACCENT } else { INK }))
}
