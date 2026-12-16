// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_core::l10n::L;
use nekodrop_win_shell::hotkey::{format_display, try_parse_combo, DEFAULT_HOTKEY};
use serde_json::{json, Value};

#[derive(Default, Clone)]
pub struct General {
    pub targets: targets::Targets,
    pub focus: Option<FocusHandle>,
    startup: Option<bool>,
    hotkey: Option<bool>,
    keys: Option<String>,
    pub recording: bool,
}

fn combo(key: &str, m: Modifiers) -> Option<String> {
    let mut parts = Vec::new();
    for (flag, label) in [
        (m.control, "Ctrl"),
        (m.alt, "Alt"),
        (m.shift, "Shift"),
        (m.platform, "Win"),
    ] {
        if flag {
            parts.push(label)
        }
    }
    if parts.is_empty() {
        return None;
    }
    let k = match key {
        "escape" => return None,
        "." => "OemPeriod".into(),
        "," => "OemComma".into(),
        "-" => "OemMinus".into(),
        "=" | "+" => "OemPlus".into(),
        "pageup" => "PageUp".into(),
        "pagedown" => "PageDown".into(),
        _ if key.len() == 1 && key.as_bytes()[0].is_ascii_digit() => format!("D{key}"),
        _ => {
            let mut text = key.to_string();
            text.get_mut(..1)?.make_ascii_uppercase();
            text
        }
    };
    parts.push(&k);
    let combo = parts.join("+");
    try_parse_combo(&combo).map(|_| combo)
}
impl General {
    pub fn patch(&self, s: &live::Snapshot, p: &mut Value) {
        self.targets.patch(&s.default_devices, p);
        if let Some(v) = self.startup.filter(|v| *v != s.startup) {
            p["StartWithWindows"] = json!(v);
        }
        if let Some(v) = self.hotkey.filter(|v| *v != s.global_hotkey) {
            p["Hotkey"] = json!(v);
        }
        if let Some(v) = self.keys.as_ref().filter(|v| *v != &s.hotkey_keys) {
            p["HotkeyKeys"] = json!(v);
        }
    }
}

impl Ui {
    pub(super) fn launch_controls(&self, mut cards: Div, y: f32, cx: &mut Context<Self>) -> Div {
        let g = &self.prefs.general;
        let startup = g.startup.unwrap_or(self.state.startup);
        let hotkey = g.hotkey.unwrap_or(self.state.global_hotkey);
        let raw = g.keys.as_ref().unwrap_or(&self.state.hotkey_keys);
        let current = if try_parse_combo(raw).is_some() {
            raw.as_str()
        } else {
            DEFAULT_HOTKEY
        };
        let display = if g.recording {
            L::t("set.hotkeyPress")
        } else {
            format_display(current)
        };
        let hint = if g.recording {
            L::t("set.hotkeyRecordTip")
        } else {
            L::t("set.hotkeyHint")
        };
        let custom = current != DEFAULT_HOTKEY;
        cards = cards
            .child(panel(16., y, 520., 191., 8., CARD))
            .child(strong(txt(
                31.,
                y + 25.,
                430.,
                L::t("set.startup"),
                13.,
                INK,
            )))
            .child(click(
                pages::toggle(483., y + 15., startup),
                89600,
                cx,
                move |s, _, _| s.prefs.general.startup = Some(!startup),
            ))
            .child(at(31., y + 48., 490., 1.).bg(rgb(EDGE)))
            .child(strong(txt(
                31.,
                y + 76.,
                116.,
                L::t("set.hotkey"),
                13.,
                INK,
            )))
            .child(click(
                pages::toggle(483., y + 66., hotkey),
                89601,
                cx,
                move |s, _, _| s.prefs.general.hotkey = Some(!hotkey),
            ))
            .child(txt(
                31.,
                y + 102.,
                478.,
                hint,
                12.,
                if g.recording { TEAL } else { SUB },
            ))
            .child(at(31., y + 123., 490., 1.).bg(rgb(EDGE)))
            .child(strong(txt(
                31.,
                y + 145.,
                432.,
                L::t("set.showSpeed"),
                13.,
                INK,
            )))
            .child(txt(
                31.,
                y + 165.,
                436.,
                L::t("set.showSpeedHint"),
                12.,
                SUB,
            ))
            .child(self.switch(6, y + 135., cx));
        if let Some(focus) = g.focus.as_ref() {
            let handle = focus.clone();
            let edit_handle = handle.clone();
            let recorder = panel(
                150.,
                y + 62.,
                120.,
                28.,
                skin::button_radius(),
                skin::DIALOG,
            )
            .when(g.recording, |d| d.border_color(rgb(TEAL)))
            .child(center(60., 14., 118., display, 11., INK))
            .track_focus(focus)
            .on_mouse_down_out(cx.listener(|s, _, w, cx| {
                if s.prefs.general.recording {
                    s.prefs.general.recording = false;
                    w.blur();
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                let g = &mut s.prefs.general;
                if !g.recording {
                    return;
                }
                cx.stop_propagation();
                w.prevent_default();
                if e.keystroke.key == "escape" {
                    // Esc cancels and keeps the previous draft value: only an
                    // accepted chord writes `keys`.
                    g.recording = false;
                    w.blur();
                    cx.notify();
                    return;
                }
                let Some(v) = combo(&e.keystroke.key, e.keystroke.modifiers) else {
                    return;
                };
                g.keys = Some(v);
                g.recording = false;
                w.blur();
                cx.notify();
            }));
            cards = cards
                .child(click(recorder, 89603, cx, move |s, w, _| {
                    s.prefs.general.recording = true;
                    w.focus(&handle);
                }))
                .child(click(
                    panel(274., y + 62., 56., 28., skin::button_radius(), skin::DIALOG)
                        .when(g.recording, |d| d.border_color(rgb(TEAL)))
                        .child(center(
                            28.,
                            14.,
                            56.,
                            if g.recording { "录制中" } else { "修改" },
                            11.,
                            INK,
                        )),
                    89604,
                    cx,
                    move |s, w, _| {
                        s.prefs.general.recording = true;
                        w.focus(&edit_handle);
                    },
                ));
            if custom {
                cards = cards.child(click(
                    panel(334., y + 62., 92., 28., skin::button_radius(), skin::DIALOG)
                        .child(center(46., 14., 92., L::t("set.hotkeyReset"), 11., SUB)),
                    89602,
                    cx,
                    |s, w, _| {
                        let g = &mut s.prefs.general;
                        g.recording = false;
                        g.keys = Some(DEFAULT_HOTKEY.into());
                        w.blur()
                    },
                ));
            }
        }
        cards
    }
}

#[cfg(test)]
mod tests {
    use super::{combo, json, live, General, Modifiers};
    #[test]
    fn shortcuts_and_settings_patch() {
        let mut m = Modifiers::default();
        assert!(combo("k", m).is_none());
        m.control = true;
        m.alt = true;
        assert_eq!(combo("k", m).as_deref(), Some("Ctrl+Alt+K"));
        assert_eq!(combo("7", m).as_deref(), Some("Ctrl+Alt+D7"));
        assert_eq!(combo("f8", m).as_deref(), Some("Ctrl+Alt+F8"));
        assert!(combo("escape", m).is_none());
        assert!(combo("shift", m).is_none());
        let state = live::Snapshot {
            hotkey_keys: "Ctrl+Shift+Y".into(),
            ..Default::default()
        };
        let mut g = General::default();
        let mut patch = json!({});
        g.patch(&state, &mut patch);
        assert_eq!(patch, json!({}));
        g.hotkey = Some(true);
        g.startup = Some(true);
        g.patch(&state, &mut patch);
        assert_eq!(patch, json!({"Hotkey":true,"StartWithWindows":true}));
    }
}
