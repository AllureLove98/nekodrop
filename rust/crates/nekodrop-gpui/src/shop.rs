// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_contracts::plugin_manifest::permissions;
use nekodrop_core::{l10n::L, modules::Modules, store::StoreCatalog};
use serde_json::{Value, json};

#[derive(Default, Clone)]
pub struct Shop {
    pub fields: module_fields::Fields,
    pub pending: Option<Vec<String>>,
    pub catalog: Value,
    pub source: Option<Entity<input::Edit>>,
    category: usize,
}
const CATS: [(&str, &str); 6] = [
    ("", "store.cat.all"),
    ("ui", "store.cat.ui"),
    ("protocol", "store.cat.protocol"),
    ("account", "store.cat.account"),
    ("integration", "store.cat.integration"),
    ("tool", "store.cat.tool"),
];
fn items(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn strings(v: &Value) -> Vec<String> {
    items(v)
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
fn text_width(t: &str, size: f32) -> f32 {
    t.chars()
        .map(|c| if (c as u32) >= 0x2E80 { size } else { 0.55 * size })
        .sum()
}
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
fn button_w(t: &str) -> f32 {
    text_width(t, 12.) + 16.
}
fn grants(v: &Value) -> String {
    strings(&v["permissions"]).join(&L::t("store.listSep"))
}
fn describe(v: &Value) -> String {
    let source = if v["reviewed"] == true {
        format!("{} · {}", text(v, "source"), L::t("store.reviewed"))
    } else {
        L::f("store.fromSource", &[&text(v, "source")])
    };
    format!(
        "{} {} · {}\n{}\n{}\n{}",
        text(v, "name"),
        L::f("store.detail.version", &[&text(v, "version")]),
        L::f("store.detail.publisher", &[&text(v, "author")]),
        text(v, "description"),
        L::f("store.detail.permissions", &[&grants(v)]),
        source,
    )
}
fn official() -> &'static [Value] {
    static M: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    macro_rules! load {($($m:literal),*)=>{vec![$(serde_json::from_str(include_str!(concat!("../../../../app/client/modules/",$m,"/plugin.json"))).expect($m)),*]}}
    M.get_or_init(|| {
        load!(
            "themes",
            "dragfloat",
            "finder",
            "radar",
            "list",
            "grid",
            "quickshare",
            "huaweishare",
            "xiaomi",
            "localsend",
            "mta",
            "relay",
            "clash"
        )
    })
}
impl Ui {
    pub fn fetch(&mut self, cx: &mut Context<Self>) {
        if self.prefs.installed.is_null() {
            return;
        }
        self.perform(
            "fetch_store_catalog",
            json!({"sources":self.prefs.installed["sources"]}),
            cx,
        )
    }
    fn package_file(&mut self, cx: &mut Context<Self>) {
        if self.prefs.busy {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(L::t("store.fileFilter"), &["zip", "nekoplugin"])
            .pick_file()
        {
            self.perform("install_plugin_file", json!({"path":path}), cx)
        }
    }
    pub fn modules(&self, cx: &mut Context<Self>) -> Div {
        let installed = &self.prefs.installed;
        let plugins = items(&installed["plugins"]);
        let orig = strings(&installed["modules"]);
        let want = self.prefs.shop.pending.as_ref().unwrap_or(&orig);
        let hint = L::t("store.hint");
        let hint_lines = (text_width(&hint, 12.) / 490.).ceil().max(1.) as usize;
        let hint_h = hint_lines as f32 * 16.;
        let header_h = 52. + hint_h;
        let mut d=div().relative().w_full()
     .child(panel(16.,16.,520.,header_h,8.,CARD))
     .child(strong(txt(31.,38.,310.,L::t("store.installedTitle"),13.,INK)))
     .child(at(31.,49.,490.,hint_h).text_size(px(12.)).line_height(px(15.)).text_color(rgb(SUB)).child(hint));
        let mut y = 16. + header_h + 10.;
        if !plugins.is_empty() {
            let updates = items(&self.prefs.shop.catalog["plugins"])
                .iter()
                .filter(|v| v["update"] == true)
                .cloned()
                .collect::<Vec<_>>();
            let check_label = L::t("store.checkUpdates");
            let check_w = button_w(&check_label);
            d = d.child(click(
                label_button(16., y, check_w, 29., check_label, false),
                2350,
                cx,
                |s, _, cx| s.fetch(cx),
            ));
            if !updates.is_empty() {
                let update_label = L::f("store.updateAll", &[&updates.len()]);
                let update_w = button_w(&update_label);
                d = d.child(click(
                    label_button(16. + check_w + 6., y, update_w, 29., update_label, true),
                    2351,
                    cx,
                    move |_s, w, cx| {
                        let ask = format!(
                            "{}\n\n{}",
                            L::f("store.updateAsk", &[&updates.len()]),
                            updates
                                .iter()
                                .map(describe)
                                .collect::<Vec<_>>()
                                .join("\n\n")
                        );
                        let entries = json!({"entries":updates});
                        confirm::open(cx, w, ask, L::t("store.updateNow"), move |s, cx| {
                            s.perform("update_all_plugins", entries, cx)
                        });
                    },
                ));
            }
            y += 39.;
        }
        d = d.child(panel(16., y, 520., 30., 8., CARD));
        let mut chip_x = 16.;
        for (i, (_, key)) in CATS.iter().enumerate() {
            let on = self.prefs.shop.category == i;
            let label = L::t(key);
            let chip_w = (text_width(&label, 12.) + 18.).max(39.);
            d = d.child(click(
                center(
                    chip_x + chip_w / 2.,
                    y + 15.,
                    chip_w,
                    label,
                    12.,
                    if on { TEAL } else { INK },
                )
                .when(on, |s| {
                    s.bg(rgb(TINT))
                        .rounded(px(6.))
                        .font_weight(FontWeight::SEMIBOLD)
                }),
                2000 + i,
                cx,
                move |s, _, _| s.prefs.shop.category = i,
            ));
            chip_x += chip_w;
        }
        y += 40.;
        if want.len() != orig.len() || !orig.iter().all(|k| want.contains(k)) {
            let modules = want.clone();
            let added = want.iter().filter(|k| !orig.contains(k)).count();
            let removed = orig.iter().filter(|k| !want.contains(k)).count();
            let discard = L::t("store.discard");
            let apply = L::t("store.apply");
            let apply_w = button_w(&apply);
            let apply_x = 524. - apply_w;
            let discard_w = button_w(&discard);
            let discard_x = apply_x - 6. - discard_w;
            d = d
                .child(panel(16., y, 520., 52., 8., CARD))
                .child(txt(
                    31.,
                    y + 26.,
                    discard_x - 6. - 31.,
                    L::f("store.pending", &[&added, &removed]),
                    13.,
                    INK,
                ))
                .child(click(
                    label_button(discard_x, y + 10., discard_w, 32., discard, false),
                    2060,
                    cx,
                    |u, _, _| u.prefs.shop.pending = None,
                ))
                .child(click(
                    label_button(apply_x, y + 10., apply_w, 32., apply, true),
                    2061,
                    cx,
                    move |u, w, cx| {
                        if !Modules::VIEWS
                            .iter()
                            .any(|v| modules.iter().any(|x| x == v))
                        {
                            u.prefs.message = L::t("store.needView");
                            return;
                        }
                        let payload = json!({"modules": modules});
                        confirm::open(
                            cx,
                            w,
                            "应用模块变更？需要管理员权限。",
                            L::t("store.apply"),
                            move |u, cx| u.perform("set_builtin_modules", payload, cx),
                        );
                    },
                ));
            y += 62.;
        }
        let cat = CATS[self.prefs.shop.category].0;
        for (i, v) in official().iter().enumerate() {
            if !cat.is_empty() && text(v, "category") != cat {
                continue;
            }
            let id = text(v, "module").to_string();
            let title = L::t(text(v, "name").trim_start_matches('@'));
            let desc = L::t(text(v, "description").trim_start_matches('@'));
            let on = want.contains(&id);
            let changed = orig.contains(&id) != on;
            let heading = at(31., y + 13., 294., 20.)
                .flex()
                .items_center()
                .gap(px(6.))
                .overflow_hidden()
                .child(
                    strong(label(title, 13., INK))
                        .min_w_0()
                        .truncate(),
                )
                .child(
                    div()
                        .flex_none()
                        .child(label(L::t("store.firstParty"), 11., SUB)),
                );
            d = d
                .child(panel(16., y, 520., 65., 8., CARD))
                .child(heading)
                .child(txt(31., y + 43., 389., desc, 12., SUB))
                .child(txt(
                    330.,
                    y + 13.,
                    141.,
                    if installed.is_null() {
                        L::t("store.online.loading")
                    } else if changed {
                        "待应用".to_owned()
                    } else if on {
                        L::t("store.installed")
                    } else {
                        "未安装".to_owned()
                    },
                    11.,
                    SUB,
                ))
                .child(click(
                    label_button(
                        473.,
                        y + 18.,
                        48.,
                        30.,
                        if changed {
                            L::t("store.discard")
                        } else if on {
                            L::t("store.remove")
                        } else {
                            L::t("store.add")
                        },
                        !on && !changed,
                    ),
                    2100 + i,
                    cx,
                    move |s, _, _| {
                        if s.prefs.busy || s.prefs.installed.is_null() {
                            return;
                        }
                        let v = s
                            .prefs
                            .shop
                            .pending
                            .get_or_insert_with(|| strings(&s.prefs.installed["modules"]));
                        if v.contains(&id) {
                            v.retain(|x| x != &id)
                        } else {
                            v.push(id.clone())
                        }
                    },
                ));
            y += 75.;
        }
        for (i, v) in plugins.iter().enumerate() {
            if !cat.is_empty() && text(v, "category") != cat {
                continue;
            }
            let id = text(v, "id").to_owned();
            let enabled = v["enabled"] == true;
            let perms = strings(&v["permissions"])
                .into_iter()
                .filter(|p| permissions::OPTIONAL.contains(&p.as_str()))
                .collect::<Vec<_>>();
            let h = 90. + perms.len() as f32 * 34.;
            let base = 3000 + i * 128;
            let name = text(v, "name").to_owned();
            d = d
                .child(panel(16., y, 520., h, 8., CARD))
                .child(strong(txt(
                    31.,
                    y + 21.,
                    310.,
                    format!("{}  {}", name, text(v, "version")),
                    13.,
                    INK,
                )))
                .child(txt(
                    31.,
                    y + 45.,
                    466.,
                    if v["error"].is_string() {
                        text(v, "error")
                    } else {
                        text(v, "description")
                    }
                    .to_owned(),
                    12.,
                    SUB,
                ))
                .child(txt(
                    31.,
                    y + 68.,
                    468.,
                    L::f("store.detail.permissions", &[&grants(v)]),
                    11.,
                    SUB,
                ));
            if !v["error"].is_string() {
                let key = id.clone();
                d = d.child(click(
                    label_button(
                        400.,
                        y + 9.,
                        56.,
                        28.,
                        if enabled {
                            "停用".to_owned()
                        } else {
                            L::t("store.enable")
                        },
                        false,
                    ),
                    base,
                    cx,
                    move |s, _, cx| {
                        s.perform("plugin_enabled", json!({"id":key,"enabled":!enabled}), cx)
                    },
                ));
            }
            let remove = id.clone();
            d = d.child(click(
                label_button(458., y + 9., 64., 28., L::t("store.uninstall"), false),
                base + 1,
                cx,
                move |_s, w, cx| {
                    let payload = json!({"id": remove});
                    confirm::open(
                        cx,
                        w,
                        L::f("store.uninstallAsk", &[&name]),
                        L::t("store.uninstall"),
                        move |s, cx| s.perform("remove_plugin", payload, cx),
                    );
                },
            ));
            for (j, perm) in perms.into_iter().enumerate() {
                let allow = strings(&v["grantedPermissions"]).contains(&perm);
                let key = id.clone();
                let top = y + 93. + j as f32 * 34.;
                d = d
                    .child(txt(31., top + 10., 360., perm.clone(), 12., INK))
                    .child(click(
                        pages::toggle(483., top, allow),
                        base + 2 + j,
                        cx,
                        move |s, _, cx| {
                            s.perform(
                                "set_plugin_permission",
                                json!({"id":key,"perm":perm,"allowed":!allow}),
                                cx,
                            )
                        },
                    ));
            }
            y += h + 10.;
            if text(v, "category") != "protocol" && !items(&v["settings"]).is_empty() {
                let (card, height) = self.option_card(i, v, y, false, cx);
                d = d.child(card);
                y += height + 10.;
            }
        }
        d.child(click(
            label_button(16., y, 154., 33., L::t("store.fromFile"), false),
            2200,
            cx,
            |s, _, cx| s.package_file(cx),
        ))
        .h(px(y + 55.))
    }
    // 商店状态行：来源错误、目录里共几个模块和主题、操作是否还在跑。对齐 SettingsWindow 的 OnlineStatus。
    fn store_status(&self) -> String {
        let catalog = &self.prefs.shop.catalog;
        if self.prefs.installed.is_null() {
            return String::new();
        }
        if self.prefs.busy {
            return if catalog.is_null() {
                String::new()
            } else {
                "正在处理…".to_owned()
            };
        }
        if catalog.is_null() {
            return self.prefs.message.clone();
        }
        if let Some(error) = catalog["errors"]
            .as_object()
            .and_then(|m| m.values().next())
            .and_then(Value::as_str)
        {
            let more = catalog["errors"]
                .as_object()
                .map_or(0, |m| m.len().saturating_sub(1));
            return if more > 0 {
                format!("{error}（另有 {more} 个来源没读到）")
            } else {
                error.to_owned()
            };
        }
        let plugins = items(&catalog["plugins"]).len();
        let themes = items(&catalog["themes"]).len();
        if themes > 0 {
            L::f("store.online.countThemes", &[&plugins, &themes])
        } else {
            L::f("store.online.count", &[&plugins])
        }
    }
    pub fn store(&self, cx: &mut Context<Self>) -> Div {
        let hint = L::t("store.online.hint");
        let hint_lines = (text_width(&hint, 12.) / 474.).ceil().max(1.) as usize;
        let hint_h = hint_lines as f32 * 16.;
        let header_h = 74. + hint_h;
        let refresh = L::t("store.refresh");
        let refresh_w = button_w(&refresh);
        let refresh_x = 524. - refresh_w;
        let from_file = L::t("store.fromFile");
        let from_file_w = button_w(&from_file);
        let from_file_x = refresh_x - 6. - from_file_w;
        let mut d = div()
            .relative()
            .w_full()
            .child(panel(16., 16., 520., header_h, 8., CARD))
            .child(strong(txt(
                31.,
                39.,
                from_file_x - 6. - 31.,
                L::t("store.title"),
                13.,
                INK,
            )))
            .child(click(
                label_button(from_file_x, 25., from_file_w, 29., from_file, false),
                2250,
                cx,
                |s, _, cx| s.package_file(cx),
            ))
            .child(click(
                label_button(refresh_x, 25., refresh_w, 29., refresh, false),
                2251,
                cx,
                |s, _, cx| s.fetch(cx),
            ))
            .child(
                at(31., 58., 474., hint_h)
                    .text_size(px(12.))
                    .line_height(px(15.))
                    .text_color(rgb(SUB))
                    .child(hint),
            )
            .child(txt(
                31.,
                58. + hint_h + 14.,
                474.,
                self.store_status(),
                11.,
                SUB,
            ));
        let sources = strings(&self.prefs.installed["sources"]);
        let mut y = 16. + header_h + 10.;
        d = d
            .child(panel(
                16.,
                y,
                520.,
                106. + sources.len() as f32 * 35.,
                8.,
                CARD,
            ))
            .child(strong(txt(
                31.,
                y + 22.,
                400.,
                format!("{} · zheznanohana/nekodrop-store", L::t("store.source.title")),
                13.,
                INK,
            )));
        y += 44.;
        for (i, repo) in sources.iter().enumerate() {
            let mut next = sources.clone();
            next.remove(i);
            d = d
                .child(txt(31., y + 14., 380., repo.clone(), 12., INK))
                .child(click(
                    label_button(460., y, 60., 27., L::t("store.source.remove"), false),
                    60000 + i,
                    cx,
                    move |s, _, cx| s.perform("save", json!({"StoreSources":next}), cx),
                ));
            y += 35.;
        }
        if let Some(field) = &self.prefs.shop.source {
            d = d
                .child(at(31., y, 391., 35.).child(field.clone()))
                .child(click(
                    label_button(430., y, 91., 35., L::t("store.source.add"), false),
                    2252,
                    cx,
                    |s, _, cx| {
                        let Some(field) = &s.prefs.shop.source else {
                            return;
                        };
                        let Some(repo) = StoreCatalog::normalize_repo(&field.read(cx).text) else {
                            s.prefs.message = L::t("store.source.bad");
                            return;
                        };
                        let mut next = strings(&s.prefs.installed["sources"]);
                        if repo.eq_ignore_ascii_case(StoreCatalog::OFFICIAL_REPO)
                            || next.iter().any(|v| v.eq_ignore_ascii_case(&repo))
                        {
                            s.prefs.message = "该来源已存在".into();
                            return;
                        }
                        next.push(repo);
                        s.perform("save", json!({"StoreSources":next}), cx)
                    },
                ));
        }
        y += 73.;
        let list = items(&self.prefs.shop.catalog["plugins"]);
        if list.is_empty() {
            d = d.child(txt(
                31.,
                y + 14.,
                475.,
                if self.prefs.busy {
                    L::t("store.online.loading")
                } else {
                    L::t("store.online.empty")
                },
                13.,
                SUB,
            ));
            y += 42.;
        }
        for (i, v) in list.iter().enumerate() {
            let entry = v.clone();
            let has = items(&self.prefs.installed["plugins"])
                .iter()
                .any(|p| p["id"] == v["id"]);
            let update = v["update"] == true;
            d = d
                .child(panel(16., y, 520., 92., 8., CARD))
                .child(strong(txt(
                    31.,
                    y + 22.,
                    368.,
                    format!("{}  {}", text(v, "name"), text(v, "version")),
                    13.,
                    INK,
                )))
                .child(txt(
                    31.,
                    y + 46.,
                    473.,
                    text(v, "description").to_owned(),
                    12.,
                    SUB,
                ))
                .child(txt(
                    31.,
                    y + 69.,
                    473.,
                    format!(
                        "{} · {} · {}",
                        text(v, "author"),
                        text(v, "source"),
                        if v["reviewed"] == true {
                            L::t("store.reviewed")
                        } else {
                            L::t("store.notReviewed")
                        }
                    ),
                    11.,
                    SUB,
                ));
            if has && !update {
                d = d.child(txt(453., y + 23., 68., L::t("store.installed"), 12., SUB))
            } else {
                let (label, x, w) = if update {
                    (L::f("store.update", &[&text(v, "version")]), 400., 120.)
                } else {
                    (L::t("store.add"), 454., 66.)
                };
                d = d.child(click(
                    label_button(x, y + 10., w, 28., label.clone(), true),
                    100000 + i,
                    cx,
                    move |s, w, cx| {
                        if s.prefs.busy {
                            return;
                        }
                        let ask = format!(
                            "{}\n\n{}",
                            L::f("store.installAsk", &[&text(&entry, "name")]),
                            describe(&entry)
                        );
                        let payload = json!({"entry": entry});
                        confirm::open(cx, w, ask, label.clone(), move |s, cx| {
                            s.perform("install_store_plugin", payload, cx)
                        });
                    },
                ))
            }
            y += 102.;
        }
        let themes = items(&self.prefs.shop.catalog["themes"]);
        if !themes.is_empty() && !self.state.themes.is_empty() {
            d = d.child(strong(txt(18., y + 16., 480., L::t("store.cat.theme"), 14., INK)));
            y += 38.;
            for (i, t) in themes.iter().enumerate() {
                let entry = t.clone();
                let local = self
                    .state
                    .themes
                    .iter()
                    .find(|v| skin::id(v).eq_ignore_ascii_case(text(t, "id")));
                d = d
                    .child(panel(16., y, 520., 68., 8., CARD))
                    .child(strong(txt(
                        31.,
                        y + 20.,
                        390.,
                        format!("{}  {}", text(t, "name"), text(t, "version")),
                        13.,
                        INK,
                    )))
                    .child(txt(
                        31.,
                        y + 46.,
                        390.,
                        format!("{} · {}", text(t, "author"), text(t, "source")),
                        11.,
                        SUB,
                    ));
                if local.is_some_and(|v| v["version"] == t["version"]) {
                    d = d.child(txt(453., y + 33., 68., L::t("store.installed"), 12., SUB));
                } else {
                    let (label, x, w) = if local.is_some() {
                        (L::f("store.update", &[&text(t, "version")]), 400., 120.)
                    } else {
                        (L::t("store.add"), 454., 66.)
                    };
                    d = d.child(click(
                        label_button(x, y + 19., w, 28., label.clone(), true),
                        200000 + i,
                        cx,
                        move |s, w, cx| {
                            if s.prefs.busy {
                                return;
                            }
                            let ask = format!(
                                "安装并应用主题「{}」？\n来源：{}",
                                text(&entry, "name"),
                                text(&entry, "source")
                            );
                            let payload = json!({"entry": entry});
                            confirm::open(cx, w, ask, label.clone(), move |s, cx| {
                                s.perform("install_store_theme", payload, cx)
                            });
                        },
                    ));
                }
                y += 78.;
            }
        }
        d.h(px(y + 15.))
    }
}
