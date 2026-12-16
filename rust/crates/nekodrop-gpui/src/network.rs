// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_core::l10n::L;
use serde_json::{json, Value};

const MODES: [&str; 3] = ["concurrent", "ondemand", "off"];
const ACCEPT: [&str; 3] = ["off", "contacts", "everyone"];
const IDLE: [u64; 4] = [15, 30, 60, 90];
fn label_button(x: f32, y: f32, w: f32, h: f32, t: String, primary: bool) -> Div {
    panel(
        x,
        y,
        w,
        h,
        skin::button_radius().min(h / 2.),
        if primary { TEAL } else { skin::DIALOG },
    )
    .border_color(rgb(if primary { TEAL } else { 0xd6d6d6 }))
    .flex()
    .items_center()
    .justify_center().overflow_hidden().px(px(4.)).child(label(t, 12., if primary { ON_ACCENT } else { INK }).min_w_0().truncate().when(primary, |a| a.font_weight(FontWeight::SEMIBOLD)),
    )
}

#[derive(Clone, Default)]
pub struct Preferences {
    mode: Option<usize>,
    keep: Option<bool>,
    quick: Option<bool>,
    idle: Option<usize>,
    accept: Option<usize>,
    original: Option<bool>,
    heic: Option<bool>,
    added: Vec<String>,
    removed: Vec<String>,
    pub picking: bool,
}
impl Preferences {
    fn devices(&self, s: &live::Snapshot) -> Vec<String> {
        let mut list = s
            .trusted
            .iter()
            .filter(|v| !self.removed.contains(v))
            .cloned()
            .collect::<Vec<_>>();
        for v in &self.added {
            if !list.contains(v) {
                list.push(v.clone())
            }
        }
        list
    }
    pub fn collect(&self, s: &live::Snapshot, patch: &mut Value, out: &mut Vec<Value>) {
        let frame = &s.wifi;
        if let Some(i) = self.mode {
            if frame["mode"] != MODES[i] {
                out.push(json!({"do":"mode","mode":MODES[i]}))
            }
        }
        if let Some(v) = self.keep {
            if v != (frame["keepWindowsMac"] != false) {
                out.push(json!({"do":"keep-windows-mac","on":v}))
            }
        }
        if let Some(v) = self.quick {
            if v != (frame["quickReleaseOnDemand"] == true) {
                out.push(json!({"do":"quick-release-ondemand","on":v}))
            }
        }
        if let Some(i) = self.idle {
            if frame["idleSeconds"].as_u64().unwrap_or(90) != IDLE[i] {
                out.push(json!({"do":"idle-seconds","seconds":IDLE[i]}))
            }
        }
        if let Some(i) = self.accept {
            if s.auto_accept != ACCEPT[i] {
                patch["AutoAcceptMode"] = json!(ACCEPT[i]);
                patch["Ask"] = json!(i != 2)
            }
        }
        if let Some(v) = self.original {
            if v != s.original_media {
                patch["MediaFormat"] = json!(if v { "original" } else { "compatible" })
            }
        }
        if let Some(v) = self.heic {
            if v != s.heic {
                patch["AutoConvertHeic"] = json!(v)
            }
        }
        let list = self.devices(s);
        if list != s.trusted {
            patch["AlwaysAccept"] = json!(list)
        }
    }
}
fn paragraph(x: f32, y: f32, w: f32, h: f32, key: &str) -> Div {
    at(x, y, w, h)
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(rgb(SUB))
        .child(L::t(key))
}
fn segment(
    x: f32,
    y: f32,
    width: f32,
    items: &[(String, f32)],
    chosen: usize,
    group: usize,
    cx: &mut Context<Ui>,
) -> Div {
    let mut bar = panel(x, y, width, 30., 8., CARD);
    let mut left = 2.;
    for (i, (title, size)) in items.iter().enumerate() {
        let selected = chosen == i;
        let row = at(left, 2., *size, 24.)
            .rounded(px(6.))
            .when(selected, |v| {
                v.bg(rgb(TINT)).font_weight(FontWeight::SEMIBOLD)
            })
            .child(center(
                *size / 2.,
                12.,
                *size,
                title.clone(),
                12.,
                if selected { TEAL } else { SUB },
            ));
        bar = bar.child(click(row, 83000 + group * 10 + i, cx, move |s, _, _| {
            let n = &mut s.prefs.network;
            match group {
                0 => n.idle = Some(i),
                1 => n.accept = Some(i),
                _ => n.original = Some(i == 1),
            }
        }));
        left += size;
    }
    bar
}
impl Ui {
    pub fn network_page(&self, cx: &mut Context<Self>) -> Div {
        let n = &self.prefs.network;
        let state = &self.state;
        let frame = &state.wifi;
        let selected = n.mode.unwrap_or_else(|| {
            MODES
                .iter()
                .position(|k| frame["mode"] == *k)
                .unwrap_or_default()
        });
        let mut d = div()
            .relative()
            .w_full()
            .child(panel(16., 16., 520., 522., 8., CARD))
            .child(strong(txt(31., 40., 460., L::t("set.network"), 13., INK)));
        for (i, (y, h)) in [(59., 73.), (140., 89.), (237., 57.)]
            .into_iter()
            .enumerate()
        {
            let key = format!("mode.{}", MODES[i]);
            let on = i == selected;
            let mut row = panel(31., y, 490., h, 8., if on { TINT } else { CARD })
                .border_color(rgb(if on { TEAL } else { EDGE }))
                .child(
                    at(11., 12., 14., 14.)
                        .rounded_full()
                        .border(px(1.5))
                        .border_color(rgb(if on { TEAL } else { SUB })),
                )
                .child(strong(txt(34., 19., 438., L::t(&key), 13., INK)))
                .child(paragraph(34., 30., 445., h - 31., &format!("{key}.hint")));
            if on {
                row = row.child(radar::disc(18., 19., 3., TEAL))
            }
            d = d.child(click(row, 83100 + i, cx, move |s, _, _| {
                s.prefs.network.mode = Some(i)
            }));
        }
        let keep = n.keep.unwrap_or(frame["keepWindowsMac"] != false);
        let quick = n.quick.unwrap_or(frame["quickReleaseOnDemand"] == true);
        let idle = n.idle.unwrap_or_else(|| {
            IDLE.iter()
                .position(|v| *v >= frame["idleSeconds"].as_u64().unwrap_or(90))
                .unwrap_or(3)
        });
        for (i, (key, y)) in [
            ("set.keepMac", 306.),
            ("set.quickRelease", 382.),
            ("set.idleTimeout", 458.),
        ]
        .into_iter()
        .enumerate()
        {
            d = d
                .child(at(31., y, 490., 1.).bg(rgb(EDGE)))
                .child(txt(
                    31.,
                    y + 22.,
                    if i == 2 { 338. } else { 436. },
                    L::t(key),
                    13.,
                    INK,
                ))
                .child(paragraph(
                    31.,
                    y + 32.,
                    if i == 2 { 336. } else { 440. },
                    42.,
                    &format!("{key}.short"),
                ));
        }
        let accept = n.accept.unwrap_or_else(|| {
            ACCEPT
                .iter()
                .position(|v| state.auto_accept == *v)
                .unwrap_or(0)
        });
        let original = n.original.unwrap_or(state.original_media);
        let heic = n.heic.unwrap_or(state.heic);
        d = d
            .child(click(
                pages::toggle(483., 318., keep),
                83110,
                cx,
                move |s, _, _| s.prefs.network.keep = Some(!keep),
            ))
            .child(click(
                pages::toggle(483., 394., quick),
                83111,
                cx,
                move |s, _, _| s.prefs.network.quick = Some(!quick),
            ))
            .child(segment(
                380.,
                482.,
                141.,
                &[
                    ("15s".to_owned(), 34.),
                    ("30s".to_owned(), 34.),
                    ("60s".to_owned(), 34.),
                    ("90s".to_owned(), 33.),
                ],
                idle,
                0,
                cx,
            ))
            .child(panel(16., 548., 520., 100., 8., CARD))
            .child(strong(txt(
                31.,
                578.,
                303.,
                L::t("set.autoAccept"),
                13.,
                INK,
            )))
            .child(segment(
                306.,
                563.,
                215.,
                &[
                    (L::t("set.autoAccept.off"), 48.),
                    (L::t("set.autoAccept.contacts"), 78.),
                    (L::t("set.autoAccept.everyone"), 87.),
                ],
                accept,
                1,
                cx,
            ))
            .child(paragraph(31., 598., 490., 45., "set.autoAcceptHint"))
            .child(panel(16., 658., 520., 344., 8., CARD))
            .child(strong(txt(
                31.,
                682.,
                465.,
                L::t("set.mediaTitle"),
                13.,
                INK,
            )))
            .child(segment(
                335.,
                706.,
                186.,
                &[
                    (L::t("set.media.compatible"), 92.),
                    (L::t("set.media.original"), 88.),
                ],
                usize::from(original),
                2,
                cx,
            ));
        for (i, (key, y)) in [
            ("set.mediaFormat", 705.),
            ("set.autoHeic", 778.),
            ("set.autoCopyText", 853.),
            ("set.preserveTimestamps", 928.),
        ]
        .into_iter()
        .enumerate()
        {
            if i > 0 {
                d = d.child(at(31., y - 11., 490., 1.).bg(rgb(EDGE)))
            }
            d = d
                .child(txt(
                    31.,
                    y + 8.,
                    if i == 0 { 295. } else { 436. },
                    L::t(key),
                    13.,
                    INK,
                ))
                .child(paragraph(
                    31.,
                    y + 20.,
                    if i == 0 { 292. } else { 438. },
                    42.,
                    &format!("{key}Hint"),
                ));
        }
        d = d
            .child(click(
                pages::toggle(483., 779., heic),
                83112,
                cx,
                move |s, _, _| s.prefs.network.heic = Some(!heic),
            ))
            .child(self.switch(12, 854., cx))
            .child(self.switch(11, 929., cx));
        let list = n.devices(state);
        let bottom = 1076. + list.len().max(1) as f32 * 36.;
        d = d
            .h(px(bottom + 16.))
            .child(panel(16., 1012., 520., bottom - 1012., 8., CARD))
            .child(strong(txt(
                31.,
                1041.,
                385.,
                L::f("set.trustedCount", &[&list.len()]),
                13.,
                INK,
            )))
            .child(click(
                label_button(464., 1027., 57., 28., L::t("set.trustedAdd"), false),
                83200,
                cx,
                |s, _, _| s.prefs.network.picking = true,
            ));
        if list.is_empty() {
            d = d.child(txt(31., 1080., 480., L::t("set.trustedNone"), 12., SUB))
        }
        for (i, device) in list.iter().enumerate() {
            let key = device.clone();
            let y = 1062. + i as f32 * 36.;
            d = d
                .child(txt(
                    31.,
                    y + 14.,
                    410.,
                    device.replace('|', " · "),
                    13.,
                    INK,
                ))
                .child(click(
                    button(464., y, 57., 28., "移除", false),
                    83300 + i,
                    cx,
                    move |s, _, _| {
                        let n = &mut s.prefs.network;
                        n.added.retain(|v| v != &key);
                        if !n.removed.contains(&key) {
                            n.removed.push(key.clone())
                        }
                    },
                ));
        }
        if n.picking {
            let recent = state
                .recent
                .iter()
                .filter(|v| !list.contains(v))
                .take(8)
                .collect::<Vec<_>>();
            let h = recent.len().max(1) as f32 * 32. + 8.;
            let mut popup = panel(231., 1024. - h, 290., h, 8., CARD)
                .shadow_lg()
                .occlude();
            if recent.is_empty() {
                popup = popup.child(txt(12., 19., 268., L::t("set.trustedAddNone"), 12., SUB))
            }
            for (i, device) in recent.into_iter().enumerate() {
                let key = device.clone();
                popup = popup.child(click(
                    at(5., 4. + i as f32 * 32., 278., 32.).child(txt(
                        7.,
                        16.,
                        262.,
                        device.replace('|', " · "),
                        13.,
                        INK,
                    )),
                    83500 + i,
                    cx,
                    move |s, _, _| {
                        let n = &mut s.prefs.network;
                        n.removed.retain(|v| v != &key);
                        n.added.push(key.clone());
                        n.picking = false;
                    },
                ));
            }
            d = d
                .child(at(0., 0., 550., bottom + 16.).occlude().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|s, _, _, cx| {
                        s.prefs.network.picking = false;
                        cx.notify()
                    }),
                ))
                .child(popup)
        }
        d
    }
}
#[cfg(test)]
mod tests {
    use super::{json, Preferences};
    #[test]
    fn saves_explicit_edits_only() {
        let mut s = crate::live::Snapshot::default();
        s.wifi = json!({"mode":"off","idleSeconds":180,"keepWindowsMac":true});
        s.trusted = vec!["Original|Mac".into(), "AddedElsewhere|Phone".into()];
        let mut n = Preferences::default();
        let mut patch = json!({});
        let mut cmds = vec![];
        n.collect(&s, &mut patch, &mut cmds);
        assert!(cmds.is_empty());
        assert_eq!(patch, json!({}));
        n.mode = Some(1);
        n.idle = Some(2);
        n.keep = Some(false);
        n.quick = Some(true);
        n.accept = Some(1);
        n.removed.push("Original|Mac".into());
        n.added.push("Recent|Phone".into());
        n.collect(&s, &mut patch, &mut cmds);
        assert_eq!(cmds,json!([{"do":"mode","mode":"ondemand"},{"do":"keep-windows-mac","on":false},{"do":"quick-release-ondemand","on":true},{"do":"idle-seconds","seconds":60}]).as_array().unwrap().clone());
        assert_eq!(
            patch,
            json!({"AutoAcceptMode":"contacts","Ask":true,"AlwaysAccept":["AddedElsewhere|Phone","Recent|Phone"]})
        );
    }
}
