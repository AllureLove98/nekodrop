// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use serde_json::json;
const KEYS: [&str; 13] = [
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
        if patch == json!({}) || self.demo {
            w.remove_window();
            return;
        }
        let Some(l) = self.live.clone() else { return };
        self.prefs.busy = true;
        cx.spawn_in(w, async move |weak, cx| {
            let result = l.request("save", patch).await;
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
            1 => {
                list = list
                    .child(card(16., 127., "网络与 AirDrop 模式"))
                    .child(panel(31., 59., 490., 72., 8., TINT).border_color(rgb(TEAL)))
                    .child(strong(txt(54., 80., 390., "启用 AirDrop", 13., INK)))
                    .child(copy(
                        54.,
                        96.,
                        410.,
                        "保持附近设备可见。关闭后，其他局域网互传协议仍可使用。",
                    ))
                    .child(self.switch(0, 76., cx));
                for (i, (key, name, desc)) in [
                    (6, "显示传输速度", "发送和接收时显示实时传输速度。"),
                    (11, "保留原始时间", "保留发送方提供的文件时间。"),
                    (12, "自动复制收到的文本", "收到文本或链接后，复制到剪贴板。"),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = 154. + i as f32 * 90.;
                    list = list
                        .child(card(y, 80., name))
                        .child(copy(31., y + 38., 423., desc))
                        .child(self.switch(key, y + 29., cx))
                }
            }
            2 => return self.apple_section(cx),
            3 => {
                list = list.h(px(960.));
                for (key, y, h, title, desc) in [
                    (
                        5,
                        16.,
                        82.,
                        "启用 OPPO 互传（同局域网）　 实验性",
                        "纯用户态蓝牙发现 + 局域网直传，无需额外驱动。支持 OPPO / 一加 / 真我手机双向互传；请保持手机与电脑处于同一 Wi-Fi 局域网。",
                    ),
                    (
                        1,
                        384.,
                        81.,
                        "启用 LocalSend 互传（同局域网）　 实验性",
                        "和装了 LocalSend 的手机、电脑互传（安卓、iPhone、Mac、Windows、Linux 都行），需要在同一个 Wi-Fi 或局域网里。使用 TCP / UDP 53317 端口。",
                    ),
                    (
                        2,
                        475.,
                        97.,
                        "启用 Quick Share 互传（同局域网）　 实验性",
                        "与 Android 系统 Quick Share 在同一局域网收发文件，无需手机另装应用。接收前请在两台设备核对验证码。请使用「所有人」可见。",
                    ),
                    (
                        3,
                        582.,
                        97.,
                        "启用华为分享（同局域网）　 实验性",
                        "与华为、鸿蒙手机和平板的「华为分享」在同一局域网收发文件，无需手机另装应用。首次传输请在手机的华为分享中选择「所有人可见」。使用 UDP 5684。",
                    ),
                    (
                        4,
                        690.,
                        129.,
                        "启用小米澎湃 OS 互传　 实验性",
                        "电脑 ↔ 手机：首次用小米账号扫码登录后，同一局域网内可直接发现并双向收发。手机 → 电脑请在文件管理中长按文件 → 发送 → 我的笔记本。",
                    ),
                ] {
                    list = list
                        .child(card(y, h, title))
                        .child(copy(31., y + 36., 432., desc))
                        .child(self.switch(key, y + h / 2. - 10., cx))
                }
                list=list.child(card(108.,123.,"找不到手机？导出蓝牙诊断")).child(copy(31.,144.,480.,"OPPO / 一加 / 真我手机没有出现时，请确认已打开蓝牙和互传，并保持屏幕点亮。"))
 .child(card(241.,133.,"使用说明与兼容范围")).child(copy(31.,281.,484.,"· 接收：打开本开关并保持电脑蓝牙开启后，OPPO 系手机系统分享页即可直接看到这台电脑。\n· 发送：打开手机的互传，在 nekodrop 雷达或列表中点击手机即可发送。"))
 .child(card(830.,110.,"中继：按规则转发")).child(copy(31.,865.,450.,"现有转发规则由传输引擎执行。"));
                let mut top = 950.;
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
            6 => {
                list = list
                    .child(card(16., 234., "无线网卡"))
                    .child(txt(
                        31.,
                        67.,
                        484.,
                        "没有自动识别出支持的网卡。可以在下面手动选择网卡和型号。",
                        13.,
                        SUB,
                    ))
                    .child(copy(
                        31.,
                        87.,
                        482.,
                        "只在自动识别失败时使用。选错型号可能无法启动 AirDrop。",
                    ))
                    .child(panel(31., 109., 490., 28., 6., BG))
                    .child(panel(31., 145., 490., 28., 6., BG))
                    .child(card(260., 130., "实验性功能"))
                    .child(copy(31., 300., 470., "网卡高级设置需要 Windows 服务。"))
            }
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
                            35.,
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
                    .child(self.switch(8, 133., cx))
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
}
