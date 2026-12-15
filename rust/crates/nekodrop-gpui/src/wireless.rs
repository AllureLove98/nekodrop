// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use live::Action;
use serde_json::json;
impl Ui {
    pub fn wireless(&self, mut d: Div, cx: &mut Context<Self>) -> Div {
        let wifi = &self.state.wifi;
        let ssid = wifi["ssid"].as_str().unwrap_or_default();
        let connected = wifi["wifi"] == "connected";
        let heading = if connected {
            ssid
        } else if wifi.is_null() {
            "服务未连接"
        } else {
            "未连接"
        };
        let subtitle = wifi["wifiError"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or(if connected {
                "已连接"
            } else {
                "未连接到无线网络"
            });
        d = d
            .child(strong(txt(16., 64., 200., "当前连接", 12., SUB)))
            .child(panel(16., 78., 388., 122., 8., 0xdbe7e8).border_color(rgb(TEAL)))
            .child(icon(40., 107., "\u{e701}", 18., TEAL))
            .child(strong(txt(61., 101., 250., heading.to_owned(), 14., INK)))
            .child(txt(
                61.,
                118.,
                245.,
                subtitle.to_owned(),
                12.,
                if connected { GREEN } else { SUB },
            ))
            .child(at(31., 135., 358., 1.).bg(rgb(0xccdadb)))
            .child(click(
                txt(31., 176., 215., "打开 Windows 网络设置", 12., TEAL),
                932,
                cx,
                |_, _, cx| cx.open_url("ms-settings:network-wifi"),
            ))
            .child(strong(txt(16., 228., 124., "附近的网络", 12., SUB)))
            .child(click(
                button(350., 215., 54., 25., "刷新", false),
                933,
                cx,
                |s, _, _| s.dispatch(Action::Service(json!({"do":"wifi-scan"}))),
            ));
        if connected {
            d = d.child(click(
                button(319., 93., 70., 30., "断开连接", false),
                934,
                cx,
                |s, _, _| s.dispatch(Action::Service(json!({"do":"wifi-disconnect"}))),
            ))
        }
        let mut rows = Vec::new();
        let mut y = 0.;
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
            let mut row = panel(
                16.,
                y,
                388.,
                58.,
                6.,
                if n["connected"] == true { TINT } else { CARD },
            )
            .child(icon(20., 28., bars, 13., SUB))
            .child(strong(txt(37., 21., 263., name.clone(), 13., INK)))
            .child(txt(
                37.,
                37.,
                255.,
                format!(
                    "{sec} · {dbm} dBm{}",
                    if n["saved"] == true {
                        " · 已保存"
                    } else {
                        ""
                    }
                ),
                11.,
                SUB,
            ));
            if n["connected"] == true {
                row = row.child(strong(txt(338., 29., 45., "已连接", 12., TEAL)))
            } else {
                let known = n["saved"] == true || matches!(sec, "open" | "owe");
                row = row.child(click(
                    button(328., 13., 46., 30., "连接", false),
                    10000 + i,
                    cx,
                    move |s, _, cx| {
                        if known {
                            s.dispatch(Action::Service(
                                json!({"do":"wifi-connect","hidden":false,"ssid":name}),
                            ))
                        } else {
                            cx.open_url("ms-settings:network-wifi")
                        }
                    },
                ))
            }
            rows.push(row);
            y += 57.;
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
                    .child(strong(txt(12., 22., 167., name.clone(), 12., INK)))
                    .child(txt(201., 22., 60., "自动连接", 11., SUB))
                    .child(click(
                        pages::toggle(251., 11., auto),
                        12000 + i,
                        cx,
                        move |s, _, _| {
                            s.dispatch(Action::Service(
                                json!({"do":"wifi-auto","ssid":target,"auto":!auto}),
                            ))
                        },
                    ))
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
            at(0., 246., 420., 390.)
                .id("wifi-list")
                .overflow_y_scroll()
                .child(div().relative().w_full().h(px(y + 10.)).children(rows)),
        )
    }
}
