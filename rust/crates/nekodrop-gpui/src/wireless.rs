// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use live::Action;
use serde_json::json;

use input::Edit;
use serde_json::Value;
use nekodrop_core::l10n::L;

// Same look as main::button, but takes an owned (localized) label.
fn lbutton(x: f32, y: f32, w: f32, h: f32, t: impl Into<SharedString>, primary: bool) -> Div {
    panel(x, y, w, h, skin::button_radius().min(h / 2.), if primary { TEAL } else { skin::DIALOG })
        .border_color(rgb(if primary { TEAL } else { 0xd6d6d6 }))
        .flex()
        .items_center()
        .justify_center().overflow_hidden().px(px(4.)).child(label(t, 12., if primary { ON_ACCENT } else { INK }).min_w_0().truncate().when(primary, |a| a.font_weight(FontWeight::SEMIBOLD)),
        )
}
// Rough per-character width, matching the truncation estimate used across the UI.
fn char_w(c: char, size: f32) -> f32 {
    if (c as u32) >= 0x2E80 { size } else { 0.55 * size }
}
// Greedy wrap so longer translated sentences are not cut off by txt()'s ellipsis.
fn wrap(text: &str, width: f32, size: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        let mut w = 0.;
        for ch in para.chars() {
            let cw = char_w(ch, size);
            if w + cw > width && !line.is_empty() {
                if ch.is_whitespace() {
                    out.push(line.clone());
                    line.clear();
                    w = 0.;
                    continue;
                }
                if let Some(idx) = line.rfind(' ') {
                    if idx > 0 && line[..idx].chars().count() > 10 {
                        let tail = line[idx + 1..].to_owned();
                        out.push(line[..idx].to_owned());
                        line = tail;
                        w = line.chars().map(|c| char_w(c, size)).sum();
                    } else {
                        out.push(line.clone());
                        line.clear();
                        w = 0.;
                    }
                } else {
                    out.push(line.clone());
                    line.clear();
                    w = 0.;
                }
            }
            line.push(ch);
            w += cw;
        }
        out.push(line);
    }
    let lines: Vec<String> = out.into_iter().map(|l| l.trim().to_owned()).filter(|l| !l.is_empty()).collect();
    if lines.is_empty() { vec![String::new()] } else { lines }
}
fn para(x: f32, y: f32, w: f32, text: &str, size: f32, color: u32) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .flex()
        .flex_col()
        .children(wrap(text, w, size).into_iter().map(|l| label(l, size, color)))
}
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
fn security(sec: &str) -> String {
    match sec {
        "open" => L::t("wifi.sec.open"),
        "wpa2-psk" => "WPA2".to_owned(),
        "wpa2/3-psk" => "WPA2/WPA3".to_owned(),
        "wpa3-sae" => "WPA3".to_owned(),
        "owe" => L::t("wifi.sec.owe"),
        "802.1x" => L::t("wifi.sec.enterprise"),
        "wep" => "WEP".to_owned(),
        _ => sec.to_owned(),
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
                    L::t("wifi.needConcurrent")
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
            return d.child(center(210., 145., 370., L::t("status.noService"), 14., SUB));
        }
        if !retained && (wifi["mode"] != "concurrent" || cannot) {
            let note = if cannot { L::t("wifi.cardNoConcurrent") } else { L::t("wifi.needConcurrent") };
            let lines = wrap(&note, 360., 12.);
            let h = lines.len() as f32 * 17.;
            let y = if cannot { (150. - h / 2.).max(70.) } else { 186. - 10. - h };
            d = d.child(para(30., y, 360., &note, 12., SUB));
            if !cannot {
                d = d.child(click(
                    lbutton(50., 186., 320., 32., L::t("wifi.switchMode"), true),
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
            L::f("wifi.connectingTo", &[&ssid])
        } else {
            L::t("wifi.notConnected")
        };
        let sec = wifi["networks"]
            .as_array()
            .and_then(|a| a.iter().find(|n| n["ssid"] == ssid))
            .and_then(|v| v["security"].as_str())
            .unwrap_or_default();
        let detail = if connected {
            if sec.is_empty() {
                L::t("wifi.connected")
            } else {
                format!("{} · {}", L::t("wifi.connected"), security(sec))
            }
        } else if wifi["radio"] == "on" {
            L::t("wifi.pick")
        } else {
            L::t("wifi.radioOff")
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
        let failed_lines = wrap(&L::t("wifi.portal.openFailed"), 358., 11.);
        if self.wlan.portal_failed {
            py += failed_lines.len() as f32 * 16.;
        }
        let address = py;
        let card = if connected { address + 18. - 78. } else { 56. };
        let mut top = if connected { 78. + card + 46. } else { 180. };
        d = d
            .child(strong(txt(16., 64., 200., L::t("wifi.current"), 12., SUB)))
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
                240.,
                fit(w, &heading, 239., 14., FontWeight::SEMIBOLD),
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
                .child(
                    txt(
                        211.,
                        153.,
                        178.,
                        format!("{}: {gw}", L::t("wifi.gateway")),
                        11.,
                        SUB,
                    )
                    .justify_end(),
                );
            if !portal.is_empty() {
                d = d.child(txt(31., 177., 358., L::t("wifi.portal.hint"), 11., SUB));
            }
            let open = target.clone();
            let copy = target.clone();
            d = d
                .child(click(
                    txt(31., actions, 120., L::t("wifi.openLogin"), 12., TEAL),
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
                        160.,
                        actions,
                        90.,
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
                d = d.child(para(
                    31.,
                    actions + 19.,
                    358.,
                    &L::t("wifi.portal.openFailed"),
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
                lbutton(16., top - 32., 260., 30., L::t("wifi.switchMode"), true),
                939,
                cx,
                |s, _, _| s.dispatch(Action::Service(json!({"do":"mode","mode":"concurrent"}))),
            ));
        }
        if !ssid.is_empty() {
            d = d.child(click(
                lbutton(305., 93., 84., 30., L::t("wifi.disconnect"), false),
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
            let err_lines = wrap(err, 388., 12.);
            let h = err_lines.len() as f32 * 17.;
            d = d.child(para(16., top - 32., 388., err, 12., RED));
            top += h + 6.;
        }
        d = d
            .child(strong(txt(
                16.,
                top - 18.,
                200.,
                if scan {
                    format!("{} · {}", L::t("wifi.nearby"), L::t("wifi.scanning"))
                } else {
                    L::t("wifi.nearby")
                },
                12.,
                SUB,
            )))
            .child(click(
                lbutton(271., top - 31., 73., 25., L::t("wifi.hiddenShort"), false),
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
                    lbutton(344., top - 31., 60., 25., L::t("wifi.refresh"), false),
                    933,
                    cx,
                    |s, _, _| s.dispatch(Action::Service(json!({"do":"wifi-scan"}))),
                ))
            } else {
                lbutton(344., top - 31., 60., 25., L::t("wifi.refresh"), false).opacity(0.5)
            });
        let mut rows = Vec::new();
        let mut y = 0.;
        if self.wlan.hidden {
            rows.push(
                panel(16., 0., 388., 113., 8., CARD)
                    .child(txt(
                        12.,
                        16.,
                        350.,
                        format!("{} / {}", L::t("wifi.ssid"), L::t("wifi.password")),
                        12.,
                        SUB,
                    ))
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
                        lbutton(314., 68., 60., 32., L::t("wifi.connect"), true),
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
                    .child(center(194., 25., 350., L::t("wifi.empty"), 12., SUB))
                    .child(click(
                        lbutton(146., 46., 96., 30., L::t("wifi.rescan"), false),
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
                            label(L::t("wifi.savedTag"), 10., TEAL)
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
                row = row.child(strong(txt(328., 29., 49., L::t("wifi.connected"), 12., TEAL)))
            } else {
                row = row.child(click(
                    lbutton(322., 13., 54., 30., L::t("wifi.connect"), false),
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
                            lbutton(322., 59., 52., 32., L::t("wifi.connect"), true),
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
                        .child(txt(57., 109., 150., L::t("wifi.autoConnect"), 12., SUB));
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
                L::f("wifi.savedCount", &[&known.len()]),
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
                        104.,
                        fit(w, &name, 103., 12., FontWeight::SEMIBOLD),
                        12.,
                        INK,
                    )))
                    .child(txt(120., 22., 127., L::t("wifi.autoConnect"), 11., SUB))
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
                        strong(txt(291., 22., 56., L::t("wifi.connected"), 11., TEAL))
                    } else {
                        div().child(click(
                            lbutton(293., 9., 53., 25., L::t("wifi.connect"), false),
                            20000 + i,
                            cx,
                            move |s, _, _| {
                                s.dispatch(Action::Service(join(&connect, "", None, true)))
                            },
                        ))
                    })
                    .child(click(
                        txt(348., 22., 37., L::t("wifi.forget"), 11., RED),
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
