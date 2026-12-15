// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_core::{relay::Relay, settings::Settings as Config};
use serde_json::json;

pub fn has_battery() -> bool {
    static BATTERY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *BATTERY.get_or_init(|| {
        use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        // SAFETY: SYSTEM_POWER_STATUS contains only integer fields.
        let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        // SAFETY: the output buffer is a live SYSTEM_POWER_STATUS for this call.
        unsafe { GetSystemPowerStatus(&mut status) != 0 && status.BatteryFlag & 128 == 0 }
    })
}
pub fn relay_label(s: &Config) -> String {
    let rules = Relay::load(&s.relay_rules);
    let n = rules.len();
    if n == 0 {
        return String::new();
    }
    let valid = Relay::working(&rules, s).len();
    if valid < n {
        format!("{valid} / {n} 条规则可用")
    } else if n == 1 {
        format!("{} → {}", rules[0].from.name, rules[0].to.name)
    } else {
        format!("{n} 条规则")
    }
}
fn auto_patch(enabled: bool) -> serde_json::Value {
    json!({"AutoAcceptMode":if enabled{"everyone"}else{"off"},"Ask":!enabled})
}
// GPUI receives raw service state, not the desktop projection's "air" field.
fn channel_tip(wifi: &serde_json::Value, demo: bool) -> String {
    if wifi["modeChanging"] == true {
        return "正在切换…".into();
    }
    if let Some(note) = wifi["modeNotice"].as_str().filter(|v| !v.is_empty()) {
        return note.to_owned();
    }
    if !demo && (wifi.is_null() || wifi["radio"] == "service_stopped") {
        return "服务未连接".into();
    }
    if wifi["mode"] == "off" {
        return "已暂停".into();
    }
    if demo || matches!(wifi["radio"].as_str(), Some("on" | "ready")) {
        return match wifi["channel"].as_u64().filter(|c| *c > 0) {
            Some(channel) => format!("已就绪 · 信道 {channel}"),
            None => "已就绪".into(),
        };
    }
    "等待连接".into()
}

impl Ui {
    pub fn quick_menu(&self, root: Div, w: &Window, cx: &mut Context<Self>) -> Div {
        let Some(start) = self.quick_popup else {
            return root;
        };
        let fade = if self.still {
            1.
        } else {
            (start.elapsed().as_secs_f32() / 0.15).min(1.)
        };
        if fade < 1. {
            w.request_animation_frame()
        }
        let allow = self.options.first() == Some(&true);
        let auto = self.state.auto_accept.as_str();
        let accept = matches!(auto, "contacts" | "everyone");
        let description = match auto {
            "everyone" => "全部",
            "contacts" => "仅限联系人",
            _ => "关闭",
        };
        let mut menu = div()
            .child(strong(txt(12., 22., 190., "允许接收", 12., INK)))
            .child(click(
                pages::toggle(212., 12., allow),
                71101,
                cx,
                move |s, _, _| {
                    if s.demo {
                        s.options[0] = !allow
                    } else {
                        s.dispatch(live::Action::Settings(json!({"Discoverable":!allow})))
                    }
                },
            ))
            .child(strong(txt(12., 50., 190., "自动同意接收", 12., INK)))
            .child(txt(12., 66., 190., description, 11., SUB))
            .child(click(
                pages::toggle(212., 48., accept),
                71102,
                cx,
                move |s, _, _| {
                    if s.demo {
                        s.state.auto_accept = if accept { "off" } else { "everyone" }.into()
                    } else if accept || identity::confirm("允许自动接收所有人发送的文件？")
                    {
                        s.dispatch(live::Action::Settings(auto_patch(!accept)))
                    }
                },
            ));
        let mut y = 84.;
        if !self.state.relay_label.is_empty() {
            let on = self.state.relay_on;
            menu = menu
                .child(strong(txt(12., 92., 190., "中继", 12., INK)))
                .child(txt(
                    12.,
                    108.,
                    190.,
                    self.state.relay_label.clone(),
                    11.,
                    SUB,
                ))
                .child(click(
                    pages::toggle(212., 90., on),
                    71103,
                    cx,
                    move |s, _, _| s.dispatch(live::Action::Settings(json!({"RelayOn":!on}))),
                ));
            y += 42.;
        }
        menu = menu.child(at(12., y, 238., 1.).bg(rgb(EDGE))).child(txt(
            12.,
            y + 16.,
            230.,
            "联网方式",
            11.,
            SUB,
        ));
        y += 28.;
        let wifi = &self.state.wifi;
        let mode = wifi["mode"]
            .as_str()
            .unwrap_or(if self.demo { "concurrent" } else { "off" });
        for (i, (key, label)) in [
            ("concurrent", "同时上网和传文件（推荐）"),
            ("ondemand", "传文件时临时接管网卡"),
            ("off", "暂停 AirDrop"),
        ]
        .into_iter()
        .enumerate()
        {
            let on = key == mode;
            let mut row = at(12., y, 238., 32.).rounded(px(6.)).child(
                at(8., 10., 12., 12.)
                    .rounded_full()
                    .border(px(1.5))
                    .border_color(rgb(if on { TEAL } else { SUB })),
            );
            let text = txt(28., 16., 208., label, 12., if on { TEAL } else { INK });
            row = if on {
                row.child(radar::disc(14., 16., 3., TEAL))
                    .child(strong(text))
            } else {
                row.child(text)
            };
            menu = menu.child(click(row, 71110 + i, cx, move |s, _, _| {
                if s.demo {
                    s.state.wifi["mode"] = json!(key)
                } else {
                    s.dispatch(live::Action::Service(json!({"do":"mode","mode":key})))
                }
            }));
            y += 32.;
        }
        let status = channel_tip(wifi, self.demo);
        menu = menu
            .child(at(12., y + 8., 238., 1.).bg(rgb(EDGE)))
            .child(
                at(12., y + 17., 136., 32.)
                    .text_size(px(11.))
                    .line_height(px(15.))
                    .text_color(rgb(SUB))
                    .overflow_hidden()
                    .child(status),
            )
            .child(click(
                txt(154., y + 24., 98., "生成诊断报告…", 11., TEAL),
                71120,
                cx,
                |s, _, _| {
                    s.quick_popup = None;
                    s.dispatch(live::Action::Report)
                },
            ));
        root.child(div().absolute().size_full().occlude().on_mouse_down(
            MouseButton::Left,
            cx.listener(|s, _, _, cx| {
                s.quick_popup = None;
                cx.notify()
            }),
        ))
        .child(
            panel(110., 47., 264., y + 54., 12., BG)
                .occlude()
                .shadow_lg()
                .opacity(fade)
                .child(menu),
        )
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn channel_tip_uses_service_frames_and_never_invents_a_channel() {
        use super::channel_tip;
        use serde_json::json;
        let mut frame = json!({"radio":"on","mode":"concurrent","channel":149});
        assert_eq!(channel_tip(&frame, false), "已就绪 · 信道 149");
        frame["channel"] = json!(0);
        assert_eq!(channel_tip(&frame, false), "已就绪");
        frame["mode"] = json!("off");
        assert_eq!(channel_tip(&frame, false), "已暂停");
        assert_eq!(channel_tip(&frame, true), "已暂停");
        frame["modeChanging"] = json!(true);
        assert_eq!(channel_tip(&frame, false), "正在切换…");
        assert_eq!(channel_tip(&json!(null), false), "服务未连接");
    }

    #[test]
    fn auto_accept_legacy_switch_stays_consistent() {
        for enabled in [true, false] {
            let p = super::auto_patch(enabled);
            assert_eq!(p["Ask"], !enabled);
            assert_eq!(p["AutoAcceptMode"] == "everyone", enabled)
        }
    }
}
