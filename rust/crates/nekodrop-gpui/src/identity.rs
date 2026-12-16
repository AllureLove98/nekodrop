// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use input::Edit;
use nekodrop_win_shell::chrome;
use serde_json::{Value, json};
#[derive(Clone, Default)]
pub struct Profile {
    pub general:general::General,
    pub network:network::Preferences,
    pub hardware:hardware::Options,
    pub headers: Option<[Entity<Edit>; 2]>,
    pub initial_headers: Option<[String; 2]>,
    pub identity: Value,
    pub xiaomi: Value,
    pub installed: Value,
    pub shop: shop::Shop,
    pub busy: bool,
    pub message: String,
}
pub(super) fn confirm(text: &str) -> bool {
    rfd::MessageDialog::new()
        .set_title("NekoDrop")
        .set_description(text)
        .set_buttons(rfd::MessageButtons::OkCancel)
        .show()
        == rfd::MessageDialogResult::Ok
}
impl Ui {
    pub fn profile_init(&mut self, cx: &mut Context<Self>) {
        self.prefs.general.focus=Some(cx.focus_handle());
        if self.tab==6{self.fetch_cards()}
        self.prefs.shop.source = Some(Edit::make(cx, String::new(), false));
        self.prefs.headers = Some([
            Edit::make(cx, self.state.client_info.clone(), false),
            Edit::make(cx, self.state.user_agent.clone(), false),
        ]);
        self.read_existing(cx);
    }
    pub fn read_existing(&self, cx: &mut Context<Self>) {
        let Some(l) = self.live.clone() else { return };
        cx.spawn(async move |weak, cx| {
            for name in ["appleid_status", "xiaomi_lyra_status", "installed"] {
                let result = l.request(name, Value::Null).await;
                if weak
                    .update(cx, |ui, cx| {
                        match result {
                            Ok(value) => match name {
                                "appleid_status" => ui.prefs.identity = value,
                                "xiaomi_lyra_status" => ui.prefs.xiaomi = value,
                                _ => {
                                    ui.install_fields(value, cx);
                                    if ui.tab == 5 && ui.prefs.shop.catalog.is_null() {
                                        ui.fetch(cx)
                                    }
                                }
                            },
                            Err(e) => ui.prefs.message = e,
                        }
                        cx.notify()
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach()
    }
    pub fn perform(&mut self, name: &'static str, args: Value, cx: &mut Context<Self>) {
        let Some(l) = self.live.clone() else { return };
        if self.prefs.busy {
            return;
        }
        self.prefs.busy = true;
        self.prefs.message = "正在处理…".into();
        cx.spawn(async move |weak, cx| {
            let result = l.request(name, args).await;
            let _ = weak.update(cx, |ui, cx| {
                ui.prefs.busy = false;
                match result {
                    Ok(v) => {
                        ui.prefs.message = match name {
                            "fetch_store_catalog" => {
                                let error = v["errors"]
                                    .as_object()
                                    .and_then(|m| m.values().next())
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_string();
                                ui.prefs.shop.catalog = v;
                                error
                            }
                            "open_themes" => String::new(),
                            "theme_file"
                            | "import_theme_dialog"
                            | "install_store_theme"
                            | "remove_custom_theme" => {
                                if let Some(id) = v["accent"].as_str() {
                                    ui.accent = id.to_string();
                                    ui.prefs.shop.catalog = Value::Null;
                                    if name == "remove_custom_theme" {
                                        "主题已移除".into()
                                    } else {
                                        "主题已安装并应用".into()
                                    }
                                } else {
                                    String::new()
                                }
                            }
                            "set_builtin_modules" => {
                                ui.prefs.shop.pending = None;
                                "模块已应用，重启客户端后生效".to_owned()
                            }
                            "appleid_sign_out" => {
                                if let Some(on) = ui.options.get_mut(10) {
                                    *on = false;
                                }
                                ui.contacts = false;
                                "已删除本机身份".into()
                            }
                            "appleid_import_contacts_vcf" => {
                                format!("已导入 {} 项", v.as_u64().unwrap_or_default())
                            }
                            "appleid_export_log" if v.is_null() => String::new(),
                            "appleid_export_log" => {
                                format!("已导出至 {}", v.as_str().unwrap_or_default())
                            }
                            _ => v.as_str().unwrap_or("操作完成").to_owned(),
                        };
                        if name != "fetch_store_catalog" {
                            if matches!(
                                name,
                                "save"
                                    | "install_store_plugin"
                                    | "remove_plugin"
                                    | "install_plugin_file"
                                    | "update_all_plugins"
                            ) {
                                ui.prefs.shop.catalog = Value::Null;
                            }
                            ui.read_existing(cx)
                        }
                    }
                    Err(e) => ui.prefs.message = e,
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub fn apple_section(&self, cx: &mut Context<Self>) -> Div {
        let p = &self.prefs.identity;
        let signed = p["signedIn"] == true;
        let enabled = self.options.get(10).copied().unwrap_or(false);
        let mut d=div().relative().w_full().h(px(if enabled{948.}else{110.}))
            .child(panel(16.,16.,520.,82.,8.,CARD))
            .child(strong(txt(31.,40.,160.,"Apple ID 与仅限联系人",13.,INK)))
            .child(txt(182.,40.,80.,"实验性",11.,SUB))
            .child(at(31.,52.,432.,41.).overflow_hidden().text_size(px(12.)).line_height(px(16.)).text_color(rgb(SUB)).child("打开后可以登录 Apple ID 或导入 Mac 的证书，让这台电脑像 Mac 一样支持「仅限联系人」。关闭时只用「所有人」，已有的身份保留但不使用。"))
            .child(self.switch(10,47.,cx));
        if !enabled {
            return d;
        }
        d = d
            .child(panel(16., 108., 520., 195., 8., CARD))
            .child(strong(txt(31., 132., 465., "谁可以给我发送", 13., INK)));
        for (i, (y, h, label, hint)) in [
            (
                150.,
                57.,
                "所有人",
                "附近所有设成「所有人（10 分钟）」的 iPhone 和 Mac 都能看到这台电脑",
            ),
            (
                215.,
                73.,
                "仅限联系人",
                "只接收你自己的设备和通讯录里的人；需要先在下面登录 Apple ID 或导入 Mac 的证书",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let active = (i == 1) == self.contacts;
            let row = panel(31., y, 490., h, 8., if active { TINT } else { CARD })
                .border_color(rgb(if active { TEAL } else { EDGE }))
                .child(icon(
                    18.,
                    20.,
                    if active { "\u{eccb}" } else { "\u{ecca}" },
                    14.,
                    if active { TEAL } else { SUB },
                ))
                .child(strong(txt(35., 20., 425., label, 13., INK)))
                .child(
                    at(35., 31., 447., 39.)
                        .overflow_hidden()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(rgb(SUB))
                        .child(hint),
                );
            d = if i == 1 && !signed {
                d.child(row.opacity(0.45))
            } else {
                d.child(click(row, 1800 + i, cx, move |ui, _, _| {
                    ui.contacts = i == 1
                }))
            };
        }
        let summary = if signed {
            let who = p["email"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or("Mac");
            let until = p["expires"]
                .as_i64()
                .map(|v| format!(" · 证书有效期至 {}", date(v)))
                .unwrap_or_default();
            format!(
                "已登录 {who}{until} · {} 个联系人哈希",
                p["contactsCount"].as_u64().unwrap_or_default()
            )
        } else if p["name"]=="appleid" {
            "已保存 Apple 登录会话，正在等待签发 AirDrop 身份".to_string()
        } else {
            "尚未登录 Apple ID 或导入 Mac 证书".to_string()
        };
        d = d
            .child(panel(16., 313., 520., 151., 8., CARD))
            .child(strong(txt(31., 341., 460., "AirDrop 身份", 13., INK)))
            .child(txt(31., 366., 480., summary, 12., SUB));
        for (i, (x, y, width, t)) in [
            (31., 386., 155., "用 Apple ID 登录..."),
            (194., 386., 155., "从 Mac 导入证书..."),
            (357., 386., 164., "导入通讯录（.vcf）..."),
            (31., 436., 115., "导出登录日志..."),
            (156., 436., 115., "退出 / 删除身份"),
            (281., 436., 115., "刷新身份"),
            (406., 436., 115., "重置 ADI"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = if i < 3 {
                button(x, y, width, 30., t, i == 0)
            } else {
                center(x + width / 2., y + 16., width, t, 12., SUB)
            };
            if self.prefs.busy || (i==2 && !signed) || (i==4 && !signed && p["hasLocalState"]!=true)
                || (i==5 && p["name"]!="appleid") || (i == 0 && signed) {
                d = d.child(b.opacity(0.45));
                continue;
            }
            d = d.child(click(b, 1820 + i, cx, move |ui, w, cx| match i {
                0 | 1 => ui.open_login(i == 1, w, cx),
                2 => ui.perform("appleid_import_contacts_vcf", Value::Null, cx),
                3 => ui.perform("appleid_export_log", Value::Null, cx),
                4 if confirm("退出登录并删除此电脑的 AirDrop 身份？") => {
                    ui.perform("appleid_sign_out", Value::Null, cx)
                }
                5 => ui.perform("appleid_refresh", Value::Null, cx),
                6 if confirm(
                    "重置此电脑的 Apple ADI 数据？此操作会影响其他使用它的 Apple 应用。",
                ) =>
                {
                    ui.perform("appleid_reset_adi", Value::Null, cx)
                }
                _ => {}
            }));
        }
        d=d.child(panel(16.,474.,520.,212.,8.,CARD)).child(strong(txt(31.,490.,480.,"登录请求头（高级）",13.,INK)))
            .child(at(31.,502.,490.,40.).overflow_hidden().text_size(px(12.)).line_height(px(16.)).text_color(rgb(SUB)).child("Apple 拒绝登录（HTTP 503、401 或 -22410）时，可以试着自己填这两项。留空使用默认值；改动在下次登录时生效。"));
        if let Some(fields) = &self.prefs.headers {
            for (i, t) in ["Client Info (X-MMe-Client-Info)", "User Agent"]
                .into_iter()
                .enumerate()
            {
                let y = 550. + i as f32 * 70.;
                d = d
                    .child(txt(31., y, 470., t, 12., SUB))
                    .child(at(31., y + 11., 490., 35.).child(fields[i].clone()))
            }
        }
        d = d.child(panel(16., 696., 520., 236., 8., CARD));
        for (i, key) in ["aid.howAppleId", "aid.howMac"].into_iter().enumerate() {
            d = d.child(
                at(31., [720., 818.][i], 490., [86., 102.][i])
                    .overflow_hidden()
                    .text_size(px(12.))
                    .line_height(px(17.))
                    .text_color(rgb(SUB))
                    .child(nekodrop_core::l10n::L::t(key)),
            )
        }
        d
    }
    fn open_login(&self, mac: bool, owner: &mut Window, cx: &mut Context<Self>) {
        let Some(live) = self.live.clone() else {
            return;
        };
        let parent = cx.weak_entity();
        let handle = placement::handle(owner);
        let bounds = owner.bounds();
        let sz = size(px(420.), px(if mac { 410. } else { 326. }));
        let pos = Bounds::new(bounds.center() - point(sz.width / 2., sz.height / 2.), sz);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(pos)),
                titlebar: None,
                is_resizable: false,
                is_minimizable: false,
                kind: WindowKind::PopUp,
                ..Default::default()
            },
            move |win, cx| {
                if let Some(rect) =
                    chrome::owned_dialog_rect(handle, 420, if mac { 410 } else { 326 })
                {
                    placement::place(win, rect);
                }
                placement::install_caption(win,false,false);
                win.set_window_title(if mac {
                    "从 Mac 导入证书"
                } else {
                    "用 Apple ID 登录"
                });
                cx.new(|cx| {
                    let fields = [
                        Edit::make(cx, String::new(), false),
                        Edit::make(cx, String::new(), true),
                        Edit::make(cx, String::new(), false),
                    ];
                    fields[0].read(cx).focus.as_ref().unwrap().focus(win);
                    cx.on_release(move |s: &mut Login, cx| {
                        s.task.take();
                        chrome::set_owner_enabled(handle, true);
                        if !mac {
                            let l = s.live.clone();
                            cx.spawn(async move |_| {
                                let _ = l.request("appleid_cancel", Value::Null).await;
                            })
                            .detach();
                        }
                    })
                    .detach();
                    let mut login = Login {
                        parent,
                        live,
                        fields,
                        mac,
                        code: false,
                        status: String::new(),
                        error: false,
                        task: None,
                    };
                    if mac {
                        login.start("mac_import_scan", Value::Null, win, cx)
                    }
                    login
                })
            },
        );
        if result.is_ok() {
            chrome::set_owner_enabled(handle, false);
        }
    }
}
fn date(epoch: i64) -> String {
    let z = epoch.div_euclid(86400) + 719468;
    let era = z.div_euclid(146097);
    let d = z - era * 146097;
    let y = (d - d / 1460 + d / 36524 - d / 146096) / 365;
    let n = d - (365 * y + y / 4 - y / 100);
    let m = (5 * n + 2) / 153;
    let day = n - (153 * m + 2) / 5 + 1;
    let month = if m < 10 { m + 3 } else { m - 9 };
    let year = y + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
struct Login {
    parent: WeakEntity<Ui>,
    live: live::Live,
    fields: [Entity<Edit>; 3],
    mac: bool,
    code: bool,
    status: String,
    error: bool,
    task: Option<Task<()>>,
}
impl Login {
    fn start(&mut self, name: &'static str, args: Value, w: &mut Window, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.error = false;
        self.status = match name {
            "mac_import_scan" => "正在查找导出文件…",
            "mac_import_apply" => "正在导入…",
            "appleid_export_log" => "正在导出…",
            _ => "正在登录…",
        }
        .to_owned();
        let live = self.live.clone();
        self.task = Some(cx.spawn_in(w, async move |weak, cx| {
            let result = live.request(name, args).await;
            let _ = weak.update_in(cx, |s, w, cx| {
                s.task = None;
                match result {
                    Err(e) => {
                        s.status = e;
                        s.error = true;
                        if name == "appleid_sign_in" {
                            s.code = false;
                        }
                    }
                    Ok(v) if name == "mac_import_scan" => {
                        if let Some(path) = v[0]["path"].as_str() {
                            s.fields[0].update(cx, |a, _| a.reset(path.into()));
                        }
                        s.status = String::new()
                    }
                    Ok(v) if name == "appleid_export_log" => {
                        s.status = v.as_str().unwrap_or_default().to_owned()
                    }
                    Ok(v) if v["phase"] == "needs_2fa" => {
                        s.code = true;
                        s.status.clear();
                        s.fields[2].read(cx).focus.as_ref().unwrap().focus(w)
                    }
                    Ok(v) => {
                        let _ = s.parent.update(cx, |ui, cx| {
                            if let Some(on) = ui.options.get_mut(10) {
                                *on = true
                            }
                            ui.prefs.message = if v["phase"] == "signing_in" {
                                "等待 Apple 签发证书".into()
                            } else {
                                String::new()
                            };
                            if name != "fetch_store_catalog" {
                                if matches!(
                                    name,
                                    "save"
                                        | "install_store_plugin"
                                        | "remove_plugin"
                                        | "install_plugin_file"
                                        | "update_all_plugins"
                                ) {
                                    ui.prefs.shop.catalog = Value::Null;
                                }
                                ui.read_existing(cx)
                            };
                            cx.notify();
                        });
                        w.remove_window()
                    }
                }
                cx.notify()
            });
        }));
        cx.notify();
    }
    fn submit(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        let email = self.fields[0].read(cx).text.trim().to_owned();
        let code = self.fields[2].read(cx).text.trim().to_owned();
        let (name, args) = if self.code {
            if code.len() != 6 || !code.bytes().all(|v| v.is_ascii_digit()) {
                self.status = "请输入六位验证码".into();
                self.error = true;
                cx.notify();
                return;
            }
            ("appleid_submit_2fa", json!({"code":code}))
        } else {
            let secret = self.fields[1].read(cx).text.clone();
            if self.mac {
                if email.is_empty() {
                    self.status = "请选择 Mac 导出目录".into();
                    self.error = true;
                    cx.notify();
                    return;
                }
                (
                    "mac_import_apply",
                    json!({"path":email,"passphrase":secret,"contacts":code}),
                )
            } else {
                if email.is_empty() || secret.is_empty() {
                    self.status = "请输入 Apple ID 和密码".into();
                    self.error = true;
                    cx.notify();
                    return;
                }
                ("appleid_sign_in", json!({"email":email,"password":secret}))
            }
        };
        self.fields[1].update(cx, |e, _| e.reset(String::new()));
        if self.code {
            self.fields[2].update(cx, |e, _| e.reset(String::new()));
        }
        self.start(name, args, w, cx)
    }
}
impl Render for Login {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let end = if self.mac { 354. } else { 270. };
        let mut d=div().size_full().bg(rgb(BG)).font_family("Segoe UI Variable Text").relative()
            .child(at(0.,0.,378.,39.).window_control_area(WindowControlArea::Drag))
            .child(icon(22.,20.,"\u{e77b}",13.,INK))
            .child(strong(txt(38.,20.,337.,if self.mac{"从 Mac 导入证书"}else{"用 Apple ID 登录"},13.,INK)))
            .child(at(0.,39.,420.,1.).bg(rgb(EDGE)))
            .child(click(at(380.,0.,40.,39.).child(icon(18.,20.,"\u{e8bb}",10.,SUB)),1,cx,|_,w,_|w.remove_window()))
            .child(at(18.,56.,384.,39.).text_size(px(12.)).line_height(px(16.)).text_color(rgb(SUB)).child(if self.mac{"请选择 Mac 导出的 AirDrop 身份目录。加密私钥需要密码，可同时导入通讯录。"}else{"登录后这台电脑会像你的 Mac 一样出现在你自己的 iPhone 上，「仅限联系人」也能用。密码不会保存。"}));
        if self.code {
            d = d.child(
                at(18., 118., 384., 34.)
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(rgb(SUB))
                    .child("验证码已显示在你的 Apple 设备上，输入六位数字即可完成登录。"),
            );
        }
        let labels = if self.mac {
            ["证书目录", "私钥密码", "通讯录（可选）"]
        } else {
            ["Apple ID（邮箱或手机号）", "密码", "验证码"]
        };
        for i in 0..3 {
            if !self.mac && ((i == 2) != self.code) {
                continue;
            }
            let y = if self.code { 152. } else { 109. + i as f32 * 68. };
            let browse = self.mac && i != 1;
            d = d
                .child(strong(txt(18., y, 375., labels[i], 13., INK)))
                .child(
                    at(18., y + 12., if browse { 303. } else { 384. }, 36.)
                        .child(self.fields[i].clone()),
                );
            if browse {
                d = d.child(click(
                    button(329., y + 12., 73., 36., "选择...", false),
                    20 + i,
                    cx,
                    move |s, _, cx| {
                        let path = if i == 0 {
                            rfd::FileDialog::new().pick_folder()
                        } else {
                            rfd::FileDialog::new()
                                .add_filter("vCard", &["vcf"])
                                .pick_file()
                        };
                        if let Some(path) = path {
                            s.fields[i]
                                .update(cx, |e, _| e.reset(path.to_string_lossy().into_owned()));
                        }
                    },
                ));
            }
        }
        let busy = self.task.is_some();
        if busy {
            d = d
                .child(at(18., end - 56., 384., 4.).bg(rgb(EDGE)))
                .child(at(18., end - 56., 128., 4.).bg(rgb(TEAL)));
        }
        d = d
            .child(
                at(18., end - 40., 384., 38.)
                    .text_size(px(12.))
                    .line_height(px(14.))
                    .id("status")
                    .overflow_y_scroll()
                    .text_color(rgb(if self.error && !busy { RED } else { SUB }))
                    .child(self.status.clone()),
            )
            .child(
                at(0., end, 420., 56.)
                    .bg(rgb(CARD))
                    .border_t_1()
                    .border_color(rgb(EDGE)),
            )
            .child(click(
                button(282., end + 11., 58., 34., "取消", false),
                2,
                cx,
                |_, w, _| w.remove_window(),
            ))
            .child(click(
                button(
                    348.,
                    end + 11.,
                    56.,
                    34.,
                    if self.mac {
                        "导入"
                    } else if self.code {
                        "验证"
                    } else {
                        "登录"
                    },
                    true,
                )
                .when(busy, |s| s.opacity(0.5)),
                3,
                cx,
                |s, w, cx| s.submit(w, cx),
            ));
        if !self.mac && !busy {
            d = d.child(click(
                txt(26., end + 28., 148., "导出登录日志...", 12., SUB),
                4,
                cx,
                |s, w, cx| s.start("appleid_export_log", Value::Null, w, cx),
            ))
        }
        let _ = w;
        d.id("login")
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                match e.keystroke.key.as_str() {
                    "enter" => s.submit(w, cx),
                    "escape" => w.remove_window(),
                    "tab" => {
                        let n = if s.mac { 3 } else { 2 };
                        let i = s
                            .fields
                            .iter()
                            .position(|f| f.read(cx).focus.as_ref().unwrap().is_focused(w))
                            .unwrap_or_default();
                        let next = if s.code {
                            2
                        } else {
                            (i + if e.keystroke.modifiers.shift {
                                n - 1
                            } else {
                                1
                            }) % n
                        };
                        s.fields[next].read(cx).focus.as_ref().unwrap().focus(w);
                    }
                    _ => return,
                }
                cx.stop_propagation()
            }))
    }
}
