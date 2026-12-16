// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use live::Action;
use serde_json::json;

use input::Edit;
use serde_json::Value;
// The sign-in page the reference opens when the service reports none of its own
// (ui/src/views/WifiView.ts openPortal, app/client/WifiWindow.xaml.cs PortalUrl).
const PORTAL_FALLBACK: &str = "http://www.msftconnecttest.com/redirect";
#[derive(Clone, Default)]
pub struct Form {
    fields: Option<[Entity<Edit>; 3]>,
    expanded: Option<String>,
    hidden: bool,
    auto: bool,
    focus: bool,
    error: String,
    portal_failed: bool,
    portal_copied: bool,
}
pub fn example() -> Value {
    json!({"radio":"on","mode":"concurrent","wifi":"connected","ssid":"Office-5G","networks":[
 {"ssid":"Office-5G","dbm":-48,"security":"wpa2-psk","saved":true,"connected":true},
 {"ssid":"Home-WiFi","dbm":-61,"security":"wpa2/3-psk","saved":true},
 {"ssid":"Guest-5G","dbm":-70,"security":"wpa2-psk"},
 {"ssid":"CoffeeShop-Free","dbm":-80,"security":"open"}],
 "known":[{"ssid":"Office-5G","auto":true},{"ssid":"Home-WiFi","auto":false}]})
}
pub fn title(v: &Value) -> &str {
    connected_ssid(v).unwrap_or("Wi-Fi")
}
// Measure the visible label only. The SSID passed to the service must stay intact.
pub fn fit(w: &Window, name: &str, width: f32, size: f32, weight: FontWeight) -> String {
    let mut style = w.text_style();
    style.font_family = "Segoe UI Variable Text".into();
    style.font_weight = weight;
    let shape = |s: &str| {
        w.text_system().shape_line(
            s.to_owned().into(),
            px(size),
            &[style.to_run(s.len())],
            None,
        )
    };
    let mut text = name.replace(['\r', '\n', '\t'], " ");
    let line = shape(&text);
    if line.width > px(width) {
        let cut = line.index_for_x(px(width) - shape("…").width).unwrap_or(0);
        text.truncate(cut);
        text.push('…');
    }
    text
}
fn connected_ssid(v: &Value) -> Option<&str> {
    let mode = v["effectiveMode"].as_str().or_else(|| v["mode"].as_str());
    if v["wifi"] == "connected"
        && (v["stationRetained"] == true || mode == Some("concurrent") && v["radio"] == "on")
    {
        if let Some(ssid) = v["ssid"].as_str().filter(|s| !s.is_empty()) {
            return Some(ssid);
        }
    }
    None
}
// The sign-in page the service saw on the connected captive network, "" when it
// reports none (`portalUrl` on the state, as the desktop bridge reads it in
// rust/crates/nekodrop-desktop/src/desktop/radio.rs:167).
fn portal_url(v: &Value) -> String {
    v["portalUrl"].as_str().unwrap_or_default().trim().to_owned()
}
fn security(sec: &str) -> &str {
    match sec {
        "open" => "开放",
        "wpa2-psk" => "WPA2",
        "wpa2/3-psk" => "WPA2/WPA3",
        "wpa3-sae" => "WPA3",
        "owe" => "增强开放",
        "802.1x" => "企业级",
        "wep" => "WEP",
        _ => sec,
    }
}
fn join(name: &str, password: &str, auto: Option<bool>, hidden: bool) -> Value {
    let mut v = json!({"do":"wifi-connect","hidden":hidden,"ssid":name});
    if !password.is_empty() {
        v["password"] = json!(password)
    }
    if let Some(a) = auto {
        v["auto"] = json!(a)
    }
    v
}
impl Form {
    pub fn init(&mut self, cx: &mut App) {
        self.fields = Some([
            Edit::make(cx, String::new(), true),
            Edit::make(cx, String::new(), false),
            Edit::make(cx, String::new(), true),
        ]);
        self.auto = true;
    }
    fn expand(&mut self, name: Option<String>, cx: &mut App) {
        if let Some(f) = &self.fields {
            f[0].update(cx, |v, cx| {
                v.reset(String::new());
                cx.notify()
            });
        }
        self.auto = true;
        self.focus = name.is_some();
        self.expanded = name;
    }
    pub fn refresh(&mut self, old: &live::Snapshot, new: &live::Snapshot, cx: &mut App) {
        if old.wifi["portalUrl"] != new.wifi["portalUrl"] || old.wifi["ssid"] != new.wifi["ssid"] {
            self.portal_failed = false;
            self.portal_copied = false;
        }
        if old.wifi_reply.0 != new.wifi_reply.0 {
            let reply = &new.wifi_reply.1;
            let err = reply["error"].as_str().unwrap_or_default();
            if err == "password needed" {
                self.expand(reply["ssid"].as_str().map(str::to_owned), cx);
                self.error.clear();
            } else {
                self.error = if err == "needs concurrent mode" {
                    "需要同时上网和 AirDrop 模式".into()
                } else {
                    err.to_owned()
                };
            }
        }
        if new.wifi["wifi"] == "connected"
            && self.expanded.as_deref() == new.wifi["ssid"].as_str()
            && self.expanded.is_some()
        {
            self.expand(None, cx)
        }
        if old.wifi["ssid"] != new.wifi["ssid"] && new.wifi["wifi"] == "connected" {
            self.error.clear();
        }
    }
}
impl Ui {
    fn submit_wifi(&mut self, hidden: bool, cx: &mut Context<Self>) {
        let f = self.wlan.fields.as_ref().unwrap();
        let name = if hidden {
            f[1].read(cx).text.trim().to_owned()
        } else {
            self.wlan.expanded.clone().unwrap_or_default()
        };
        if name.is_empty() || name.encode_utf16().count() > 32 {
            self.wlan.error = "网络名称需要 1 到 32 个字符".into();
            cx.notify();
            return;
        }
        let field = &f[if hidden { 2 } else { 0 }];
        let cmd = join(
            &name,
            &field.read(cx).text,
            Some(hidden || self.wlan.auto),
            hidden,
        );
        field.update(cx, |v, c| {
            v.reset(String::new());
            c.notify()
        });
        if hidden {
            self.wlan.hidden = false
        } else {
            self.wlan.expanded = None
        }
        self.wlan.error.clear();
        self.dispatch(Action::Service(cmd));
        cx.notify()
    }
    pub fn wireless(&mut self, mut d: Div, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let wifi = &self.state.wifi;
        let ssid = wifi["ssid"].as_str().unwrap_or_default();
        let connected = wifi["wifi"] == "connected";
        let retained = wifi["stationRetained"] == true;
        let cannot = wifi["mode"] == "concurrent"
            && wifi["effectiveMode"] == "ondemand"
            && wifi["concurrentFallback"]
                .as_str()
                .unwrap_or_default()
                .is_empty();
        if wifi.is_null() {
            return d.child(center(210., 145., 370., "服务未连接", 14., SUB));
        }
        if !retained && (wifi["mode"] != "concurrent" || cannot) {
            d = d.child(center(
                210.,
                152.,
                376.,
                if cannot {
                    "此网卡不能同时使用 Wi-Fi 和 AirDrop"
                } else {
                    "需要切换到同时上网和 AirDrop 模式"
                },
                13.,
                SUB,
            ));
            if !cannot {
                d = d.child(click(
                    button(132., 186., 156., 32., "切换到同时上网模式", true),
                    939,
                    cx,
                    |s, _, _| s.dispatch(Action::Service(json!({"do":"mode","mode":"concurrent"}))),
                ))
            }
            return d;
        }
        let fields = self.wlan.fields.clone().unwrap();
        if std::mem::take(&mut self.wlan.focus) {
            w.focus(fields[0].read(cx).focus.as_ref().unwrap())
        }
        let scan = wifi["scanning"] == true;
        let heading = if connected {
            ssid.to_owned()
        } else if !ssid.is_empty() {
            format!("正在连接 {ssid}")
        } else {
            "未连接".to_owned()
        };
        let sec = wifi["networks"]
            .as_array()
            .and_then(|a| a.iter().find(|n| n["ssid"] == ssid))
            .and_then(|v| v["security"].as_str())
            .unwrap_or_default();
        let detail = if connected {
            if sec.is_empty() {
                "已连接".into()
            } else {
                format!("已连接 · {}", security(sec))
            }
        } else if wifi["radio"] == "on" {
            "请选择网络".to_owned()
        } else {
            "无线网卡未开启".to_owned()
        };
        // The sign-in page this network reports, and the address the action opens.
        let portal = portal_url(wifi);
        let target = if portal.is_empty() {
            PORTAL_FALLBACK.to_owned()
        } else {
            portal.clone()
        };
        // Rows of the current-connection card, counted down from the IP line.
        let mut py = 177.;
        if !portal.is_empty() {
            py += 19.;
        }
        let actions = py;
        py += 19.;
        if self.wlan.portal_failed {
            py += 19.;
        }
        let address = py;
        let card = if connected { address + 18. - 78. } else { 56. };
        let mut top = if connected { 78. + card + 46. } else { 180. };
        d = d
            .child(strong(txt(16., 64., 200., "当前连接", 12., SUB)))
            .child(
                panel(
                    16.,
                    78.,
                    388.,
                    card,
                    8.,
                    if connected { 0xdbe7e8 } else { CARD },
                )
                .border_color(rgb(if connected { TEAL } else { EDGE })),
            )
            .child(icon(
                40.,
                107.,
                "\u{e701}",
                18.,
                if connected { TEAL } else { SUB },
            ))
            .child(strong(txt(
                61.,
                101.,
                250.,
                fit(w, &heading, 249., 14., FontWeight::SEMIBOLD),
                14.,
                INK,
            )))
            .child(txt(
                61.,
                118.,
                245.,
                detail,
                12.,
                if connected { GREEN } else { SUB },
            ));
        if connected {
            let (ip, gw) = &self.state.address;
            d = d
                .child(at(31., 135., 358., 1.).bg(rgb(0xccdadb)))
                .child(txt(31., 153., 165., format!("IP: {ip}"), 11., SUB))
                .child(txt(211., 153., 178., format!("网关: {gw}"), 11., SUB).justify_end());
            if !portal.is_empty() {
                d = d.child(txt(31., 177., 358., "此网络可能需要网页登录。", 11., SUB));
            }
            let open = target.clone();
            let copy = target.clone();
            d = d
                .child(click(
                    txt(31., actions, 82., "打开登录页", 12., TEAL),
                    932,
                    cx,
                    move |s, _, cx| {
                        if connected_ssid(&s.state.wifi).is_none() {
                            return;
                        }
                        if TransferHistory::is_web_url(&open) {
                            s.wlan.portal_failed = false;
                            cx.open_url(&open)
                        } else {
                            // Nothing a browser can take: keep the address on screen.
                            s.wlan.portal_failed = true
                        }
                    },
                ))
                .child(click(
                    txt(
                        121.,
                        actions,
                        82.,
                        if self.wlan.portal_copied {
                            "已复制"
                        } else {
                            "复制地址"
                        },
                        12.,
                        if self.wlan.portal_copied { GREEN } else { TEAL },
                    ),
                    940,
                    cx,
                    move |s, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                        s.wlan.portal_copied = true;
                    },
                ));
            if self.wlan.portal_failed {
                d = d.child(txt(
                    31.,
                    actions + 19.,
                    358.,
                    "登录页未能打开。请将下方网址复制到浏览器中。",
                    11.,
                    RED,
                ));
            }
            d = d
                .child(panel(31., address - 10., 358., 20., 5., TINT))
                .child(txt(
                    37.,
                    address,
                    346.,
                    fit(w, &target, 345., 11., FontWeight::NORMAL),
                    11.,
                    SUB,
                ));
        }
        if retained {
            return d.child(click(
                button(16., top - 32., 154., 30., "切换到同时上网模式", true),
                939,
                cx,
                |s, _, _| s.dispatch(Action::Service(json!({"do":"mode","mode":"concurrent"}))),
            ));
        }
        if !ssid.is_empty() {
            d = d.child(click(
                button(319., 93., 70., 30., "断开连接", false),
                934,
                cx,
                |s, _, _| s.dispatch(Action::Service(json!({"do":"wifi-disconnect"}))),
            ))
        }
        let err = if self.wlan.error.is_empty() {
            wifi["wifiError"].as_str().unwrap_or_default()
        } else {
            &self.wlan.error
        };
        if !err.is_empty() {
            d = d.child(txt(16., top - 32., 388., err.to_owned(), 12., RED));
            top += 26.;
        }
        d = d
            .child(strong(txt(
                16.,
                top - 18.,
                160.,
                if scan {
                    "附近的网络 · 正在扫描…"
                } else {
                    "附近的网络"
                },
                12.,
                SUB,
            )))
            .child(click(
                button(271., top - 31., 73., 25., "+ 隐藏网络", false),
                935,
                cx,
                |s, _, cx| {
                    s.wlan.hidden = !s.wlan.hidden;
                    if !s.wlan.hidden {
                        if let Some(fields) = &s.wlan.fields {
                            fields[2].update(cx, |v, _| v.reset(String::new()))
                        }
                    }
                },
            ))
            .child(if !scan && wifi["radio"] == "on" {
                div().child(click(
                    button(350., top - 31., 54., 25., "刷新", false),
                    933,
                    cx,
                    |s, _, _| s.dispatch(Action::Service(json!({"do":"wifi-scan"}))),
                ))
            } else {
                button(350., top - 31., 54., 25., "刷新", false).opacity(0.5)
            });
        let mut rows = Vec::new();
        let mut y = 0.;
        if self.wlan.hidden {
            rows.push(
                panel(16., 0., 388., 113., 8., CARD)
                    .child(txt(12., 16., 350., "网络名称 (SSID) 和密码", 12., SUB))
                    .child(at(12., 29., 362., 32.).child(fields[1].clone()))
                    .child(
                        at(12., 68., 300., 32.)
                            .child(fields[2].clone())
                            .on_key_down(cx.listener(|s, e: &KeyDownEvent, _, cx| {
                                if e.keystroke.key == "enter" {
                                    s.submit_wifi(true, cx)
                                }
                            })),
                    )
                    .child(click(
                        button(320., 68., 54., 32., "连接", true),
                        936,
                        cx,
                        |s, _, cx| s.submit_wifi(true, cx),
                    )),
            );
            y += 121.;
        }
        if wifi["networks"].as_array().is_none_or(Vec::is_empty) && !scan {
            rows.push(
                panel(16., y, 388., 92., 8., CARD)
                    .child(center(194., 25., 350., "没有找到附近的网络", 12., SUB))
                    .child(click(
                        button(146., 46., 96., 30., "重新扫描", false),
                        937,
                        cx,
                        |s, _, _| s.dispatch(Action::Service(json!({"do":"wifi-scan"}))),
                    )),
            );
            y += 98.;
        }
        for (i, n) in wifi["networks"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            let name = n["ssid"].as_str().unwrap_or_default().to_owned();
            let sec = n["security"].as_str().unwrap_or("open");
            let dbm = n["dbm"].as_i64().unwrap_or(-90);
            let bars = match dbm {
                -55.. => "\u{e701}",
                -67.. => "\u{e874}",
                -78.. => "\u{e873}",
                _ => "\u{e872}",
            };

            let expanded = self.wlan.expanded.as_ref() == Some(&name) && n["connected"] != true;
            let open = matches!(sec, "open" | "owe");
            let saved = n["saved"] == true;
            let mut row = panel(
                16.,
                y,
                388.,
                if expanded { 136. } else { 58. },
                6.,
                if n["connected"] == true { TINT } else { CARD },
            )
            .child(icon(20., 28., bars, 15., SUB))
            .child(
                at(37., 9., 268., 22.)
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(
                        label(name.clone(), 13., INK)
                            .max_w(px(190.))
                            .overflow_hidden()
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .when(!open, |v| {
                        v.child(label("\u{e72e}", 10., SUB).font_family("Segoe Fluent Icons"))
                    })
                    .when(saved, |v| {
                        v.child(
                            label("已保存", 10., TEAL)
                                .bg(rgb(CARD))
                                .rounded(px(7.))
                                .px(px(6.)),
                        )
                    }),
            )
            .child(txt(
                37.,
                37.,
                255.,
                format!("{} · {dbm} dBm", security(sec)),
                11.,
                SUB,
            ));
            if n["connected"] == true {
                row = row.child(strong(txt(332., 29., 45., "已连接", 12., TEAL)))
            } else {
                row = row.child(click(
                    button(328., 13., 46., 30., "连接", false),
                    10000 + i,
                    cx,
                    move |s, _, cx| {
                        s.wlan.error.clear();
                        if saved || open {
                            s.dispatch(Action::Service(join(&name, "", None, false)))
                        } else {
                            let next =
                                (s.wlan.expanded.as_ref() != Some(&name)).then(|| name.clone());
                            s.wlan.expand(next, cx);
                        }
                    },
                ));
                if expanded {
                    row = row
                        .child(
                            at(12., 59., 302., 32.)
                                .child(fields[0].clone())
                                .on_key_down(cx.listener(|s, e: &KeyDownEvent, _, cx| {
                                    if e.keystroke.key == "enter" {
                                        s.submit_wifi(false, cx)
                                    }
                                })),
                        )
                        .child(click(
                            button(322., 59., 52., 32., "连接", true),
                            16000 + i,
                            cx,
                            |s, _, cx| s.submit_wifi(false, cx),
                        ))
                        .child(click(
                            pages::toggle(12., 99., self.wlan.auto),
                            18000 + i,
                            cx,
                            |s, _, _| s.wlan.auto = !s.wlan.auto,
                        ))
                        .child(txt(57., 109., 150., "自动连接", 12., SUB));
                }
            }
            rows.push(row);
            y += if expanded { 137. } else { 59. };
        }
        if let Some(known) = wifi["known"].as_array() {
            rows.push(strong(txt(
                16.,
                y + 25.,
                320.,
                format!("已保存的网络（{}）", known.len()),
                12.,
                SUB,
            )));
            y += 40.;
            for (i, n) in known.iter().enumerate() {
                let name = n["ssid"].as_str().unwrap_or_default().to_owned();
                let auto = n["auto"] != false;
                let target = name.clone();
                let connect = name.clone();
                let current = connected && ssid == name;
                rows.push(
                    panel(
                        16.,
                        y,
                        388.,
                        44.,
                        6.,
                        if connected && name == ssid {
                            TINT
                        } else {
                            CARD
                        },
                    )
                    .child(strong(txt(
                        12.,
                        22.,
                        167.,
                        fit(w, &name, 166., 12., FontWeight::SEMIBOLD),
                        12.,
                        INK,
                    )))
                    .child(txt(201., 22., 60., "自动连接", 11., SUB))
                    .child(click(
                        pages::toggle(251., 11., auto),
                        12000 + i,
                        cx,
                        move |s, _, _| {
                            s.dispatch(Action::Service(
                                json!({"do":"wifi-auto","ssid":target,"on":!auto}),
                            ))
                        },
                    ))
                    .child(if current {
                        strong(txt(305., 22., 41., "已连接", 11., TEAL))
                    } else {
                        div().child(click(
                            button(298., 9., 40., 25., "连接", false),
                            20000 + i,
                            cx,
                            move |s, _, _| {
                                s.dispatch(Action::Service(join(&connect, "", None, true)))
                            },
                        ))
                    })
                    .child(click(
                        txt(348., 22., 37., "忘记", 11., RED),
                        14000 + i,
                        cx,
                        move |s, _, _| {
                            if rfd::MessageDialog::new()
                                .set_title("NekoDrop")
                                .set_description(format!("忘记网络 {name}？"))
                                .set_buttons(rfd::MessageButtons::YesNo)
                                .show()
                                == rfd::MessageDialogResult::Yes
                            {
                                s.dispatch(Action::Service(json!({"do":"wifi-forget","ssid":name})))
                            }
                        },
                    )),
                );
                y += 44.;
            }
        }
        d.child(
            at(0., top, 420., 636. - top)
                .id("wifi-list")
                .track_scroll(&self.scroll)
                .overflow_y_scroll()
                .child(div().relative().w_full().h(px(y + 10.)).children(rows)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{example, join, json, title};
    #[test]
    fn title_follows_connection() {
        let mut v = example();
        assert_eq!(title(&v), "Office-5G");
        v["ssid"] = json!("新网络");
        assert_eq!(title(&v), "新网络");
        v["wifi"] = json!("joining");
        assert_eq!(title(&v), "Wi-Fi");
        v["wifi"] = json!("connected");
        v["effectiveMode"] = json!("ondemand");
        assert_eq!(title(&v), "Wi-Fi");
        v["stationRetained"] = json!(true);
        assert_eq!(title(&v), "新网络");
        v["radio"] = json!("off");
        v["stationRetained"] = json!(false);
        assert_eq!(title(&v), "Wi-Fi");
    }
    #[test]
    fn join_command() {
        assert_eq!(
            join("a", "", None, false),
            json!({"do":"wifi-connect","ssid":"a","hidden":false})
        );
        assert_eq!(
            join("b", "pw", Some(false), false),
            json!({"do":"wifi-connect","ssid":"b","password":"pw","auto":false,"hidden":false})
        );
        assert_eq!(
            join("c", "", Some(true), true),
            json!({"do":"wifi-connect","ssid":"c","hidden":true,"auto":true})
        );
    }
}
