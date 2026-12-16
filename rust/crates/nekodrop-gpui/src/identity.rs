// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use input::Edit;
use nekodrop_win_shell::chrome;
use nekodrop_core::l10n::L;
use serde_json::{Value, json};
fn lbutton(x: f32, y: f32, w: f32, h: f32, t: impl Into<SharedString>, primary: bool) -> Div {
    panel(x, y, w, h, skin::button_radius().min(h / 2.), if primary { TEAL } else { skin::DIALOG })
        .border_color(rgb(if primary { TEAL } else { 0xd6d6d6 }))
        .flex()
        .items_center()
        .justify_center().overflow_hidden().px(px(4.)).child(label(t, 12., if primary { ON_ACCENT } else { INK }).min_w_0().truncate().when(primary, |a| a.font_weight(FontWeight::SEMIBOLD)),
        )
}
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
                                        L::f("set.themeRemoved", &[&id])
                                    } else {
                                        L::f("set.themeInstalled", &[&id])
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
                                let count = v.as_u64().unwrap_or_default();
                                L::f("aid.contactsImported", &[&count])
                            }
                            "appleid_export_log" if v.is_null() => String::new(),
                            "appleid_export_log" => {
                                let path = v.as_str().unwrap_or_default();
                                L::f("aid.logExported", &[&path])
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
        let mut d=div().relative().w_full().h(px(if enabled{960.}else{118.}))
            .child(panel(16.,16.,520.,90.,8.,CARD))
            .child(strong(txt(31.,40.,200.,L::t("aid.on"),13.,INK)))
            .child(txt(238.,40.,80.,L::t("aid.experimental"),11.,SUB))
            .child(at(31.,52.,489.,48.).overflow_hidden().text_size(px(12.)).line_height(px(16.)).text_color(rgb(SUB)).child(L::t("aid.onHint")))
            .child(self.switch(10,47.,cx));
        if !enabled {
            return d;
        }
        d = d
            .child(panel(16., 108., 520., 195., 8., CARD))
            .child(strong(txt(31., 132., 465., L::t("aid.who"), 13., INK)));
        for (i, (y, h, label, hint)) in [
            (
                150.,
                57.,
                L::t("aid.everyone"),
                L::t("aid.everyoneHint"),
            ),
            (
                215.,
                73.,
                L::t("aid.contacts"),
                L::t("aid.contactsHint"),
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
            let mut summary = if let Some(who) = p["email"].as_str().filter(|s| !s.is_empty()) {
                L::f("aid.signedIn", &[&who])
            } else {
                L::t("aid.fromMac")
            };
            if let Some(v) = p["expires"].as_i64() {
                summary.push_str(" · ");
                summary.push_str(&L::f("aid.until", &[&date(v)]));
            }
            summary.push_str(" · ");
            let count = p["contactsCount"].as_u64().unwrap_or_default();
            summary.push_str(&L::f("aid.contactCount", &[&count]));
            summary
        } else if p["name"]=="appleid" {
            L::t("aid.pending")
        } else {
            L::t("aid.none")
        };
        d = d
            .child(panel(16., 313., 520., 151., 8., CARD))
            .child(strong(txt(31., 341., 460., L::t("aid.identity"), 13., INK)))
            .child(txt(31., 366., 489., summary, 12., SUB));
        for (i, (x, y, width, t)) in [
            (31., 386., 155., L::t("aid.signInButton")),
            (194., 386., 155., L::t("aid.importMac")),
            (357., 386., 164., L::t("aid.importContacts")),
            (31., 436., 134., L::t("aid.exportLog")),
            (175., 436., 118., L::t("aid.signOut")),
            (303., 436., 110., "刷新身份".to_string()),
            (423., 436., 98., "重置 ADI".to_string()),
        ]
        .into_iter()
        .enumerate()
        {
            let b = if i < 3 {
                lbutton(x, y, width, 30., t, i == 0)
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
                4 if confirm(&L::t("aid.signOutAsk")) => {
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
        d=d.child(panel(16.,474.,520.,224.,8.,CARD)).child(strong(txt(31.,490.,480.,L::t("aid.headers"),13.,INK)))
            .child(at(31.,502.,489.,48.).overflow_hidden().text_size(px(12.)).line_height(px(16.)).text_color(rgb(SUB)).child(L::t("aid.headersHint")));
        if let Some(fields) = &self.prefs.headers {
            for (i, t) in ["Client Info (X-MMe-Client-Info)", "User Agent"]
                .into_iter()
                .enumerate()
            {
                let y = 566. + i as f32 * 70.;
                d = d
                    .child(txt(31., y, 470., t, 12., SUB))
                    .child(at(31., y + 11., 490., 35.).child(fields[i].clone()))
            }
        }
        d = d.child(panel(16., 708., 520., 236., 8., CARD));
        for (i, key) in ["aid.howAppleId", "aid.howMac"].into_iter().enumerate() {
            d = d.child(
                at(31., [732., 830.][i], 490., [86., 102.][i])
                    .overflow_hidden()
                    .text_size(px(12.))
                    .line_height(px(17.))
                    .text_color(rgb(SUB))
                    .child(L::t(key)),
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
        let sz = size(px(420.), px(if mac { 410. } else { 336. }));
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
                    chrome::owned_dialog_rect(handle, 420, if mac { 410 } else { 336 })
                {
                    placement::place(win, rect);
                }
                placement::install_caption(win,false,false);
                let title = if mac {
                    L::t("aid.macTitle")
                } else {
                    L::t("aid.signInTitle")
                };
                win.set_window_title(&title);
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
            "mac_import_scan" => "正在查找导出文件…".to_owned(),
            "mac_import_apply" => "正在导入…".to_owned(),
            "appleid_export_log" => "正在导出…".to_owned(),
            _ => L::t("aid.working"),
        };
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
                                L::t("aid.pending")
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
                self.status = L::t("aid.codeShort");
                self.error = true;
                cx.notify();
                return;
            }
            ("appleid_submit_2fa", json!({"code":code}))
        } else {
            let secret = self.fields[1].read(cx).text.clone();
            if self.mac {
                if email.is_empty() {
                    self.status = L::t("aid.pickMac");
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
                    self.status = L::t("aid.fill");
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
        let end = if self.mac { 354. } else { 280. };
        let title = if self.mac { L::t("aid.macTitle") } else { L::t("aid.signInTitle") };
        let hint = if self.mac {
            "请选择 Mac 导出的 AirDrop 身份目录。加密私钥需要密码，可同时导入通讯录。".to_string()
        } else {
            L::t("aid.signInHint")
        };
        let mut d=div().size_full().bg(rgb(BG)).font_family("Segoe UI Variable Text").relative()
            .child(at(0.,0.,378.,39.).window_control_area(WindowControlArea::Drag))
            .child(icon(22.,20.,"\u{e77b}",13.,INK))
            .child(strong(txt(38.,20.,337.,title,13.,INK)))
            .child(at(0.,39.,420.,1.).bg(rgb(EDGE)))
            .child(click(at(380.,0.,40.,39.).child(icon(18.,20.,"\u{e8bb}",10.,SUB)),1,cx,|_,w,_|w.remove_window()))
            .child(at(18.,56.,384.,48.).text_size(px(12.)).line_height(px(16.)).text_color(rgb(SUB)).child(hint));
        if self.code {
            d = d.child(
                at(18., 118., 384., 34.)
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(rgb(SUB))
                    .child("验证码已显示在你的 Apple 设备上，输入六位数字即可完成登录。"),
            );
        }
        let labels: [String; 3] = if self.mac {
            [L::t("aid.macFolder"), L::t("aid.passphrase"), L::t("aid.macContacts")]
        } else {
            [L::t("aid.email"), L::t("aid.password"), "验证码".to_string()]
        };
        for i in 0..3 {
            if !self.mac && ((i == 2) != self.code) {
                continue;
            }
            let y = if self.code { 152. } else { 116. + i as f32 * 68. };
            let browse = self.mac && i != 1;
            d = d
                .child(strong(txt(18., y, 375., labels[i].clone(), 13., INK)))
                .child(
                    at(18., y + 12., if browse { 303. } else { 384. }, 36.)
                        .child(self.fields[i].clone()),
                );
            if browse {
                d = d.child(click(
                    lbutton(329., y + 12., 73., 36., L::t("aid.browse"), false),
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
                lbutton(282., end + 11., 58., 34., L::t("set.cancel"), false),
                2,
                cx,
                |_, w, _| w.remove_window(),
            ))
            .child(click(
                lbutton(
                    348.,
                    end + 11.,
                    56.,
                    34.,
                    if self.mac {
                        L::t("aid.import")
                    } else if self.code {
                        L::t("aid.verify")
                    } else {
                        L::t("aid.signIn")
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
                txt(26., end + 28., 148., L::t("aid.exportLog"), 12., SUB),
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
