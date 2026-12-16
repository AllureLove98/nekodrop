// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use identity::confirm;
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
    ("", "全部"),
    ("ui", "界面"),
    ("protocol", "协议"),
    ("account", "账号"),
    ("integration", "联动"),
    ("tool", "工具"),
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
fn grants(v: &Value) -> String {
    strings(&v["permissions"]).join("、")
}
fn describe(v: &Value) -> String {
    format!(
        "{} {} · {}\n{}\n权限：{}\n来源：{}（{}）",
        text(v, "name"),
        text(v, "version"),
        text(v, "author"),
        text(v, "description"),
        grants(v),
        text(v, "source"),
        if v["reviewed"] == true {
            "已审查"
        } else {
            "未审查"
        }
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
            .add_filter("插件包", &["zip", "nekoplugin"])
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
        let mut d=div().relative().w_full()
     .child(panel(16.,16.,520.,82.,8.,CARD))
     .child(strong(txt(31.,40.,310.,"本机的模块",13.,INK)))
     .child(at(31.,52.,490.,39.).text_size(px(12.)).line_height(px(16.)).text_color(rgb(SUB)).child("AirDrop 是核心，始终安装。其他部分可以随时加装或卸掉，改动需要管理员权限，完成后请重启 nekodrop。"));
        let mut y = 108.;
        if !plugins.is_empty() {
            let updates = items(&self.prefs.shop.catalog["plugins"])
                .iter()
                .filter(|v| v["update"] == true)
                .cloned()
                .collect::<Vec<_>>();
            d = d.child(click(
                button(16., y, 95., 29., "检查更新", false),
                2350,
                cx,
                |s, _, cx| s.fetch(cx),
            ));
            if !updates.is_empty() {
                d = d.child(click(
                    button(120., y, 100., 29., "全部更新", true),
                    2351,
                    cx,
                    move |s, _, cx| {
                        if confirm(&format!(
                            "确认更新以下插件？\n{}",
                            updates
                                .iter()
                                .map(describe)
                                .collect::<Vec<_>>()
                                .join("\n\n")
                        )) {
                            s.perform("update_all_plugins", json!({"entries":updates}), cx)
                        }
                    },
                ));
            }
            y += 39.;
        }
        d = d.child(panel(16., y, 246., 30., 8., CARD));
        for (i, (_, label)) in CATS.iter().enumerate() {
            let on = self.prefs.shop.category == i;
            d = d.child(click(
                center(
                    39. + 40. * i as f32,
                    y + 15.,
                    39.,
                    *label,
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
        }
        y += 40.;
        if want.len() != orig.len() || !orig.iter().all(|k| want.contains(k)) {
            let modules = want.clone();
            d = d
                .child(panel(16., y, 520., 52., 8., CARD))
                .child(txt(31., y + 26., 270., "模块列表有未应用的更改", 13., INK))
                .child(click(
                    button(370., y + 10., 68., 32., "放弃", false),
                    2060,
                    cx,
                    |u, _, _| u.prefs.shop.pending = None,
                ))
                .child(click(
                    button(447., y + 10., 74., 32., "应用", true),
                    2061,
                    cx,
                    move |u, _, cx| {
                        if !Modules::VIEWS
                            .iter()
                            .any(|v| modules.iter().any(|x| x == v))
                        {
                            u.prefs.message = "请至少保留一种设备视图".into();
                            return;
                        }
                        if confirm("应用模块变更？需要管理员权限。") {
                            u.perform("set_builtin_modules", json!({"modules":modules}), cx)
                        }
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
            let pos = 44. + title.chars().count() as f32 * 13.;
            let on = want.contains(&id);
            let changed = orig.contains(&id) != on;
            d = d
                .child(panel(16., y, 520., 65., 8., CARD))
                .child(strong(txt(31., y + 23., pos - 35., title, 13., INK)))
                .child(txt(pos, y + 23., 49., "官方", 11., SUB))
                .child(txt(31., y + 43., 389., desc, 12., SUB))
                .child(txt(
                    422.,
                    y + 33.,
                    51.,
                    if installed.is_null() {
                        "读取中"
                    } else if changed {
                        "待应用"
                    } else if on {
                        "已安装"
                    } else {
                        "未安装"
                    },
                    12.,
                    SUB,
                ))
                .child(click(
                    button(
                        475.,
                        y + 18.,
                        46.,
                        30.,
                        if changed {
                            "撤销"
                        } else if on {
                            "卸载"
                        } else {
                            "安装"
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
                    format!("权限：{}", grants(v)),
                    11.,
                    SUB,
                ));
            if !v["error"].is_string() {
                let key = id.clone();
                d = d.child(click(
                    button(
                        400.,
                        y + 9.,
                        56.,
                        28.,
                        if enabled { "停用" } else { "启用" },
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
                button(465., y + 9., 56., 28., "卸载", false),
                base + 1,
                cx,
                move |s, _, cx| {
                    if confirm(&format!("确认卸载 {name}？")) {
                        s.perform("remove_plugin", json!({"id":remove}), cx)
                    }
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
            button(16., y, 154., 33., "从文件安装插件...", false),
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
            format!("共 {plugins} 个模块、{themes} 个主题。")
        } else {
            format!("共 {plugins} 个模块。")
        }
    }
    pub fn store(&self, cx: &mut Context<Self>) -> Div {
        let mut d = div()
            .relative()
            .w_full()
            .child(panel(16., 16., 520., 106., 8., CARD))
            .child(strong(txt(31., 39., 310., "模块商店", 13., INK)))
            .child(txt(
                31.,
                71.,
                474.,
                "官方源和自定义仓库 · 安装前请核对来源与权限。",
                12.,
                SUB,
            ))
            .child(txt(31., 93., 474., self.store_status(), 11., SUB))
            .child(click(
                button(330., 25., 118., 29., "从文件安装...", false),
                2250,
                cx,
                |s, _, cx| s.package_file(cx),
            ))
            .child(click(
                button(456., 25., 65., 29., "刷新", false),
                2251,
                cx,
                |s, _, cx| s.fetch(cx),
            ));
        let sources = strings(&self.prefs.installed["sources"]);
        let mut y = 132.;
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
                "来源 · zheznanohana/nekodrop-store",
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
                    button(460., y, 60., 27., "移除", false),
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
                    button(430., y, 91., 35., "添加来源", false),
                    2252,
                    cx,
                    |s, _, cx| {
                        let Some(field) = &s.prefs.shop.source else {
                            return;
                        };
                        let Some(repo) = StoreCatalog::normalize_repo(&field.read(cx).text) else {
                            s.prefs.message = "请输入 GitHub 仓库 owner/repo".into();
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
                    "正在读取商店…"
                } else {
                    "这里还没有模块。"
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
                            "已审查"
                        } else {
                            "未审查"
                        }
                    ),
                    11.,
                    SUB,
                ));
            if has && !update {
                d = d.child(txt(453., y + 23., 68., "已安装", 12., SUB))
            } else {
                d = d.child(click(
                    button(
                        454.,
                        y + 10.,
                        66.,
                        28.,
                        if update { "更新" } else { "安装" },
                        true,
                    ),
                    100000 + i,
                    cx,
                    move |s, _, cx| {
                        if s.prefs.busy {
                            return;
                        }
                        if confirm(&format!("确认安装？\n{}", describe(&entry))) {
                            s.perform("install_store_plugin", json!({"entry":entry}), cx)
                        }
                    },
                ))
            }
            y += 102.;
        }
        let themes = items(&self.prefs.shop.catalog["themes"]);
        if !themes.is_empty() && !self.state.themes.is_empty() {
            d = d.child(strong(txt(18., y + 16., 480., "主题", 14., INK)));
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
                    d = d.child(txt(453., y + 33., 68., "已安装", 12., SUB));
                } else {
                    d = d.child(click(
                        button(
                            454.,
                            y + 19.,
                            66.,
                            28.,
                            if local.is_some() { "更新" } else { "安装" },
                            true,
                        ),
                        200000 + i,
                        cx,
                        move |s, _, cx| {
                            if s.prefs.busy {
                                return;
                            }
                            if confirm(&format!(
                                "安装并应用主题「{}」？\\n来源：{}",
                                text(&entry, "name"),
                                text(&entry, "source")
                            )) {
                                s.perform("install_store_theme", json!({"entry":entry}), cx)
                            }
                        },
                    ));
                }
                y += 78.;
            }
        }
        d.h(px(y + 15.))
    }
}
