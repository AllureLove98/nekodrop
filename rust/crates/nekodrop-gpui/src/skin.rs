// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_core::l10n::L;
use nekodrop_win_shell::chrome;
use serde_json::{Value, json};
use std::cell::Cell;

pub const DIALOG: u32 = 0x1000001;
pub const ON_ACCENT: u32 = 0x1000000;
pub fn system() -> (bool, u32) {
    (chrome::apps_use_dark_theme(), chrome::system_accent_rgb())
}
pub fn builtins() -> Vec<Value> {
    let mut all = commands::theme::builtins().to_vec();
    all.sort_by_key(|t| t["order"].as_i64().unwrap_or(100));
    all
}
pub fn id(t: &Value) -> &str {
    t["id"].as_str().unwrap_or_default()
}
pub fn title(t: &Value) -> &str {
    let v = &t["name"];
    v[L::code()]
        .as_str()
        .or_else(|| v["en"].as_str())
        .or_else(|| v["zh"].as_str())
        .or_else(|| v.as_str())
        .unwrap_or_else(|| id(t))
}
fn mix(a: u32, b: u32, k: f32) -> u32 {
    let channel = |shift: u32| {
        let (x, y) = (((a >> shift) & 255) as f32, ((b >> shift) & 255) as f32);
        (x + (y - x) * k.clamp(0., 1.)).round() as u32
    };
    channel(16) << 16 | channel(8) << 8 | channel(0)
}
fn hex(v: &Value, base: u32) -> Option<u32> {
    let h = v.as_str()?.strip_prefix('#')?;
    let c = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        6 => Some(c),
        8 => Some(mix(base, c & 0xffffff, (c >> 24) as f32 / 255.)),
        _ => None,
    }
}
#[derive(Clone, Copy, PartialEq)]
struct Palette {
    accent: u32,
    on: u32,
    subtle: u32,
    bg: u32,
    panel: u32,
    card: u32,
    hover: u32,
    ink: u32,
    sub: u32,
    edge: u32,
    strong: u32,
    success: u32,
    error: u32,
    success_bg: u32,
    bubble: u32,
    dialog: u32,
}
impl Palette {
    fn new(t: &Value, (windows_dark, system): (bool, u32)) -> Self {
        let dark = match t["mode"].as_str() {
            Some("dark") => true,
            Some("light") => false,
            _ => windows_dark,
        };
        let tone = if dark { "dark" } else { "light" };
        let raw = |key: &str| {
            [&t[tone]["colors"][key], &t[tone][key], &t["colors"][key]]
                .into_iter()
                .find(|v| v.is_string())
                .unwrap_or(&Value::Null)
        };
        let choose = |light, night| if dark { night } else { light };
        let bg = hex(raw("MicaSolid"), 0).unwrap_or(choose(BG, 0x202226));
        let a = &t["accent"];
        let light = hex(&a["light"], bg)
            .or_else(|| hex(&a["dark"], bg))
            .unwrap_or(system);
        let orig = if dark {
            hex(&a["dark"], bg).unwrap_or_else(|| mix(light, 0xffffff, 0.45))
        } else {
            light
        };
        let accent = hex(raw("Accent"), bg).unwrap_or(orig);
        let ink = hex(raw("Text"), bg).unwrap_or(choose(INK, 0xffffff));
        let color = |key: &str, fallback: u32| {
            let v = raw(key);
            if let Some(s) = v.as_str().and_then(|s| s.strip_prefix('@')) {
                let (token, amount) = s.split_once(':').unwrap_or((s, "1"));
                let c = match token {
                    "Accent" => accent,
                    "Text" => ink,
                    "MicaSolid" => bg,
                    _ => return fallback,
                };
                return mix(
                    bg,
                    c,
                    amount
                        .parse::<f32>()
                        .ok()
                        .filter(|n| n.is_finite())
                        .unwrap_or(1.),
                );
            }
            hex(v, bg).unwrap_or(fallback)
        };
        let fg = hex(&a[if dark { "darkOn" } else { "lightOn" }], bg).unwrap_or_else(|| {
            choose(
                0xffffff,
                mix(if a["system"] == true { system } else { accent }, 0, 0.75),
            )
        });
        let card = color("Card", mix(bg, 0xffffff, if dark { 0.065 } else { 0.8 }));
        Self {
            accent,
            on: color("OnAccent", fg),
            bg,
            ink,
            card,
            panel: color("RadarBg", mix(bg, 0xffffff, if dark { 0.032 } else { 0.5 })),
            hover: color(
                "CardHover",
                mix(bg, 0xffffff, if dark { 0.11 } else { 0.96 }),
            ),
            dialog: color("DialogSurface", choose(0xffffff, 0x2b2d31)),
            subtle: color(
                "AccentSubtle",
                mix(card, accent, if dark { 0.16 } else { 0.11 }),
            ),
            sub: color("Text2", choose(SUB, 0xc8c8c8)),
            edge: color(
                "Border",
                mix(bg, choose(0, 0xffffff), if dark { 0.09 } else { 0.08 }),
            ),
            strong: color("BorderStrong", choose(0xd1d1d1, 0x525458)),
            success: color("Success", choose(0x0f7b0f, 0x6ccb5f)),
            error: color("Error", choose(RED, 0xff99a4)),
            success_bg: color("SuccessBg", choose(0xdff6dd, 0x0f3214)),
            bubble: color("BubbleFrame", mix(bg, accent, 0.76)),
        }
    }
    fn map(self, key: u32) -> u32 {
        match key {
            BG => self.bg,
            PANEL => self.panel,
            CARD => self.card,
            INK => self.ink,
            SUB => self.sub,
            EDGE => self.edge,
            TEAL => self.accent,
            TINT => self.subtle,
            ON_ACCENT => self.on,
            GREEN => self.success,
            RED => self.error,
            0xdff6dd => self.success_bg,
            0x45958f => self.bubble,
            0xffffff => self.hover,
            DIALOG => self.dialog,
            0xd1d1d1 | 0xd6d6d6 | 0xcecece => self.strong,
            0xe0eceb | 0xdbe7e8 => mix(self.bg, self.accent, 0.11),
            _ => key,
        }
    }
}
// GPUI uses a single UI thread. Resolve once per settings/system transition;
// all windows (including text editors and modal dialogs) share this palette.
thread_local! {static CURRENT:Cell<Option<Palette>>=const{Cell::new(None)};}
pub fn changed(prev: &live::Snapshot, s: &live::Snapshot) -> bool {
    prev.accent != s.accent
        || prev.system != s.system
        || !std::sync::Arc::ptr_eq(&prev.themes, &s.themes)
}
pub fn activate(s: &live::Snapshot) -> bool {
    let theme = s
        .themes
        .iter()
        .find(|t| id(t).eq_ignore_ascii_case(&s.accent))
        .unwrap_or(&Value::Null);
    let next = Some(Palette::new(theme, s.system));
    CURRENT.replace(next) != next
}
pub fn rgb(key: u32) -> Rgba {
    gpui::rgb(CURRENT.get().map_or(key, |p| p.map(key)))
}

fn swatch(t: &Value, sys: (bool, u32)) -> Div {
    let v = &t["swatch"];
    let palette = Palette::new(t, sys);
    let base = hex(v, palette.bg)
        .or_else(|| hex(&v[if sys.0 { "dark" } else { "light" }], palette.bg))
        .unwrap_or(palette.accent);
    let dot = div()
        .size(px(18.))
        .rounded_full()
        .overflow_hidden()
        .bg(gpui::rgb(base));
    if let Some(stops) = v["stops"].as_array() {
        if v["type"] == "bands" {
            // In GPUI overflow_hidden clips to a rectangle, not the corner
            // radius. Clip a complete round quad to each vertical band instead.
            let mut start = 0.;
            let mut bands = Vec::new();
            for stop in stops {
                let end = (stop["end"].as_f64().unwrap_or(1.) as f32).clamp(start, 1.);
                if end > start {
                    bands.push((start, end, hex(&stop["color"], base).unwrap_or(base)))
                }
                start = end;
            }
            if start < 1. {
                bands.push((start, 1., base));
            }
            return div().size(px(18.)).child(
                canvas(
                    |_, _, _| (),
                    move |b, _, window, _| {
                        let dpi = window.scale_factor();
                        let edge = |t: f32| {
                            px(
                                ((f32::from(b.left()) + f32::from(b.size.width) * t) * dpi).round()
                                    / dpi,
                            )
                        };
                        for (lo, hi, color) in bands {
                            let (x, right) = (edge(lo), edge(hi));
                            let mask = ContentMask {
                                bounds: Bounds::new(
                                    point(x, b.top()),
                                    size(right - x, b.size.height),
                                ),
                            };
                            window.with_content_mask(Some(mask), |w| {
                                w.paint_quad(
                                    fill(b, gpui::rgb(color)).corner_radii(b.size.width * 0.5),
                                );
                            });
                        }
                    },
                )
                .size_full(),
            );
        } else if !stops.is_empty() {
            // A GPUI linear_gradient has only two stops. Generate a local vector
            // disc from numeric channels, never concatenate supplied XML.
            let coord = |key: &str, i: usize, default: f64| {
                v[key][i].as_f64().unwrap_or(default).clamp(0., 1.)
            };
            let mut svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="72" height="72" viewBox="0 0 18 18"><defs><linearGradient id="g" x1="{}" y1="{}" x2="{}" y2="{}">"#,
                coord("start", 0, 0.),
                coord("start", 1, 0.),
                coord("end", 0, 1.),
                coord("end", 1, 1.)
            );
            for stop in stops.iter().take(128) {
                let offset = stop["offset"].as_f64().unwrap_or_default().clamp(0., 1.);
                // GPUI 0.2.2 SVG ImageDecoder hands RGBA to the BGRA atlas
                // without the channel swap used by its PNG path.
                let color = hex(&stop["color"], base).unwrap_or(base).swap_bytes() >> 8;
                svg.push_str(&format!(
                    r##"<stop offset="{offset}" stop-color="#{color:06x}"/>"##
                ));
            }
            svg.push_str(
                r#"</linearGradient></defs><circle cx="9" cy="9" r="9" fill="url(#g)"/></svg>"#,
            );
            return div().size(px(18.)).child(
                img(std::sync::Arc::new(Image::from_bytes(
                    ImageFormat::Svg,
                    svg.into_bytes(),
                )))
                .size_full(),
            );
        }
    }
    dot
}
impl Ui {
    pub fn theme_extra(&self) -> f32 {
        if self.state.themes.is_empty() {
            -122.
        } else {
            self.state.themes.len().saturating_sub(9).div_ceil(10) as f32 * 30.
        }
    }
    pub fn theme_controls(&self, mut cards: Div, cx: &mut Context<Self>) -> Div {
        if self.state.themes.is_empty() {
            return cards;
        }
        let selected = self
            .state
            .themes
            .iter()
            .find(|t| id(t).eq_ignore_ascii_case(&self.accent));
        let choice = selected.map_or("", id);
        let custom = selected.is_some_and(|v| v["_custom"] == true);
        let dy = self.theme_extra();
        cards = cards
            .child(
                panel(16., 338., 520., 112. + dy, 8., CARD).drag_over::<ExternalPaths>(
                    |style, drop, _, _| {
                        let paths = Ui::paths(drop);
                        if paths.len() == 1
                            && (paths[0].to_ascii_lowercase().ends_with(".nekotheme")
                                || paths[0].to_ascii_lowercase().ends_with(".nekotheme.json"))
                        {
                            style.border_color(rgb(TEAL))
                        } else {
                            style
                        }
                    },
                ),
            )
            .child(strong(txt(31., 362., 136., "主题色", 13., INK)))
            .child(txt(31., 380., 155., "按钮、开关和雷达的颜色", 12., SUB))
            .child(at(31., 398. + dy, 490., 1.).bg(rgb(EDGE)))
            .child(txt(
                31.,
                423. + dy,
                if custom { 270. } else { 322. },
                "拖入 .nekotheme 文件即可安装主题",
                11.,
                SUB,
            ))
            .child(click(
                button(382., 409. + dy, 75., 26., "导入主题...", false),
                17001,
                cx,
                |s, _, cx| s.perform("import_theme_dialog", Value::Null, cx),
            ))
            .child(click(
                txt(467., 423. + dy, 60., "主题目录", 12., SUB),
                17002,
                cx,
                |s, _, cx| s.perform("open_themes", Value::Null, cx),
            ));
        if custom {
            let key = choice.to_owned();
            let caption = title(selected.unwrap()).to_string();
            cards = cards.child(click(
                button(319., 409. + dy, 57., 26., "移除", false),
                17003,
                cx,
                move |s, _, cx| {
                    if identity::confirm(&format!("移除主题「{caption}」？")) {
                        s.perform("remove_custom_theme", json!({"id":key}), cx)
                    }
                },
            ));
        }
        let mut x = 185.;
        let mut y = 358.;
        for (i, t) in self.state.themes.iter().enumerate() {
            let key = id(t).to_owned();
            let active = key == choice;
            let width = if key.is_empty() { 72. } else { 26. };
            if x + width > 524. {
                y += 30.;
                x = 185.;
            }
            let control = if key.is_empty() {
                at(x, y, width, 26.)
                    .rounded(px(6.))
                    .when(active, |s| s.bg(rgb(TINT)))
                    .child(center(
                        width / 2.,
                        13.,
                        width,
                        "跟随系统",
                        12.,
                        if active { TEAL } else { SUB },
                    ))
            } else {
                at(x, y, width, 26.)
                    .rounded_full()
                    .when(active, |s| s.border_2().border_color(rgb(INK)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(swatch(t, self.state.system))
            };
            x += width
                + if key == "colourful" {
                    10.
                } else if key.is_empty() {
                    4.
                } else {
                    6.
                };
            cards = cards.child(click(control, 18000 + i, cx, move |s, _, _| {
                s.accent = key.clone()
            }));
        }
        cards
    }
}

#[cfg(test)]
mod tests {
    use super::{BG, EDGE, ON_ACCENT, Palette, TEAL, builtins, id, json, mix};
    #[test]
    fn mode_system_and_palette() {
        let find = |key: &str| builtins().into_iter().find(|v| id(v) == key).unwrap();
        let light = (false, 0x113355);
        let dark = (true, 0x113355);
        assert_eq!(Palette::new(&find(""), light).map(TEAL), 0x113355);
        let rose = Palette::new(&find("rose"), dark);
        assert_eq!(rose.map(TEAL), 0xfb7185);
        assert_eq!(rose.map(ON_ACCENT), 0x2e050e);
        let ink = Palette::new(&find("ink"), dark);
        assert_eq!(ink.map(BG), 0xffffff);
        assert_eq!(ink.map(TEAL), 0x111111);
        let overrides = json!({"mode":"dark","colors":{"Text":"#FFFFFF","Accent":"#112233"},
            "dark":{"colors":{"Accent":"#123ABC","Border":"@Text:0.18"}}});
        let p = Palette::new(&overrides, light);
        assert_eq!(p.map(TEAL), 0x123abc);
        assert_eq!(p.map(EDGE), mix(0x202226, 0xffffff, 0.18));
        assert_eq!(
            builtins().iter().map(id).collect::<Vec<_>>(),
            [
                "colourful",
                "",
                "blue",
                "indigo",
                "teal",
                "rose",
                "ink",
                "comic",
                "macos"
            ]
        );
    }
}
