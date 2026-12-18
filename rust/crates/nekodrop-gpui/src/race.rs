// SPDX-License-Identifier: GPL-2.0-only
//! Native, install-gated surface for the Race store integration.
use super::*;
use serde_json::{Value, json};
fn get<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn send(s: &Ui, v: Value) {
    s.dispatch(live::Action::Race(v))
}
fn picker(poster: Option<String>, w: &mut Window, cx: &mut Context<Ui>) {
    cx.spawn_in(w, async move |weak, cx| {
        let dialog = rfd::AsyncFileDialog::new();
        let picked = if poster.is_some() {
            dialog
                .add_filter("PNG", &["png"])
                .set_file_name("nekodrop-race.png")
                .save_file()
                .await
        } else {
            dialog.pick_folder().await
        };
        if let Some(file) = picked {
            let _ = weak.update_in(cx, |s, _, _| {
                if let Some(run) = poster {
                    send(s, json!({"op":"poster","path":file.path(),"run":run}))
                } else {
                    send(s, json!({"op":"folder","folder":file.path()}))
                }
            });
        }
    })
    .detach();
}
fn action(
    g: &mut forms::Group,
    cx: &mut Context<Ui>,
    id: usize,
    y: f32,
    label: &str,
    primary: bool,
    m: Value,
) {
    g.child(click(
        button(386., y - 15., 134., 30., label.to_string(), primary),
        91500 + id,
        cx,
        move |s, _, _| send(s, m.clone()),
    ));
}
pub(super) fn protocol_name(id: &str) -> &str {
    match id {
        "airdrop" => "AirDrop",
        "localsend" => "LocalSend",
        "quickshare" => "Quick Share",
        "mta" => "OPPO 互传",
        "xiaomi" => "小米互传",
        "xiaomi-lyra" => "小米 Lyra",
        "huaweishare" => "华为分享",
        _ => "未启用",
    }
}
impl Ui {
    pub(super) fn race_page(&self, cx: &mut Context<Self>) -> Div {
        let mut top = 16.;
        let mut root = div().relative().w_full();
        let r = &self.state.race;
        if r.is_null() {
            return root;
        }
        let v = &r["view"];
        let f = &r["file"];
        let rec = &v["record"];
        let p = &rec["proof"];
        let run = get(p, "run").to_string();
        let account = get(v, "login");
        let busy = get(r, "busy");
        let notice = get(r, "notice");
        let auth = !account.is_empty();
        let mut group = forms::Group::new();
        if !notice.is_empty() {
            group.row(cx, notice.into(), String::new(), 0., false);
        }
        if !busy.is_empty() {
            group.row(cx, busy.into(), String::new(), 0., false);
        }
        if !auth {
            let code = get(v, "code");
            if code.is_empty() {
                let y = group.row(
                    cx,
                    "连接 GitHub".into(),
                    "登录后可参加竞速，成绩和配置由你决定是否公开。".into(),
                    140.,
                    false,
                );
                if busy.is_empty() {
                    action(
                        &mut group,
                        cx,
                        0,
                        y,
                        "GitHub 登录",
                        true,
                        json!({"op":"login"}),
                    );
                }
            } else {
                let y = group.row(
                    cx,
                    format!("设备码  {code}"),
                    "打开 GitHub 输入设备码，授权后自动返回。".into(),
                    140.,
                    false,
                );
                let code = code.to_owned();
                group.child(click(
                    button(386., y - 15., 134., 30., "复制并打开", true),
                    91501,
                    cx,
                    move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(code.clone()));
                        cx.open_url("https://github.com/login/device");
                    },
                ));
                let y = group.row(cx, "等待授权".into(), String::new(), 140., false);
                action(&mut group, cx, 2, y, "取消", false, json!({"op":"cancel"}));
            }
        } else {
            let y = group.row(
                cx,
                format!("@{account}"),
                "GitHub · 单端核验".into(),
                190.,
                false,
            );
            if busy.is_empty() {
                if !run.is_empty() {
                    group.child(click(
                        button(326., y - 15., 100., 30., "我的成绩", false),
                        91503,
                        cx,
                        |s, _, _| send(s, json!({"op":"history"})),
                    ));
                }
                group.child(click(
                    button(436., y - 15., 84., 30., "退出登录", false),
                    91504,
                    cx,
                    |s, _, _| send(s, json!({"op":"logout"})),
                ));
            }
        }
        root = group.place(root, &mut top);
        if auth && r["result"] == true && !run.is_empty() {
            let mut result = forms::Group::new().title(
                if rec["published"] == true {
                    "已上传的成绩"
                } else {
                    "是否上传本次成绩？"
                }
                .into(),
            );
            let name = if p["dir"] == 0 { "发送" } else { "接收" };
            let speed = 1e9 / p["us"].as_f64().unwrap_or(1.);
            result.row(
                cx,
                format!("{name}   {speed:.2} MB/s"),
                format!(
                    "@{account} · {} · {} · 1 GB · 单端核验",
                    get(p, "card"),
                    protocol_name(get(p, "protocol"))
                ),
                0.,
                false,
            );
            if busy.is_empty() {
                if rec["published"] == true {
                    if rec["shared"] == true {
                        let y = result.row(
                            cx,
                            "本轮调优配置".into(),
                            "撤回后保留成绩。".into(),
                            140.,
                            false,
                        );
                        action(
                            &mut result,
                            cx,
                            5,
                            y,
                            "撤回配置",
                            false,
                            json!({"op":"withdraw","run":run}),
                        );
                    }
                    let y = result.row(
                        cx,
                        "榜单成绩".into(),
                        format!("校验编号 · {}", run.get(..16).unwrap_or("")),
                        140.,
                        false,
                    );
                    action(
                        &mut result,
                        cx,
                        6,
                        y,
                        "撤回成绩",
                        false,
                        json!({"op":"remove","run":run}),
                    );
                } else if rec["removed"] != true {
                    let share = self.race_share == run;
                    let y = result.row(
                        cx,
                        "同时公开本轮调优配置".into(),
                        "可下载 .nekotune，包含传输缓冲、并发数及无线选项。".into(),
                        46.,
                        false,
                    );
                    let key = run.clone();
                    result.child(click(
                        pages::toggle(482., y - 10., share, self.still),
                        91507,
                        cx,
                        move |s, _, cx| {
                            s.race_share = if share { String::new() } else { key.clone() };
                            send(s, json!({"op":"preview","share":!share,"run":key}));
                            cx.notify()
                        },
                    ));
                    let y = result.row(
                        cx,
                        "公开到竞速榜".into(),
                        if share {
                            let profile = &r["preview"]["profile"];
                            if profile.is_object() {
                                format!(
                                    "公开各协议的缓冲与并发参数。本轮：{} · 无线选项：{}",
                                    profile["transfer"][get(p, "protocol")],
                                    profile["radio"]
                                )
                            } else {
                                "正在检查本轮配置…".into()
                            }
                        } else {
                            "仅提交本次成绩与核验证据。".into()
                        },
                        140.,
                        false,
                    );
                    action(
                        &mut result,
                        cx,
                        8,
                        y,
                        if share {
                            "上传成绩和配置"
                        } else {
                            "一键上传成绩"
                        },
                        true,
                        json!({"op":"submit","run":run,"share":share}),
                    );
                }
                let y = result.row(
                    cx,
                    "分享卡片".into(),
                    "保存为 PNG，不会上传成绩。".into(),
                    140.,
                    false,
                );
                let key = run.clone();
                result.child(click(
                    button(386., y - 15., 134., 30., "保存图片", false),
                    91509,
                    cx,
                    move |_, w, cx| picker(Some(key.clone()), w, cx),
                ));
                let index = v["index"].as_u64().unwrap_or(0);
                let count = v["count"].as_u64().unwrap_or(0);
                let y = result.row(
                    cx,
                    format!("本机记录  {} / {count}", index + 1),
                    String::new(),
                    185.,
                    false,
                );
                if index > 0 {
                    result.child(click(
                        button(340., y - 15., 84., 30., "较新", false),
                        91510,
                        cx,
                        |s, _, _| send(s, json!({"op":"newer"})),
                    ));
                }
                if index + 1 < count {
                    result.child(click(
                        button(436., y - 15., 84., 30., "较早", false),
                        91511,
                        cx,
                        |s, _, _| send(s, json!({"op":"older"})),
                    ));
                }
                let y = result.row(cx, "返回竞速".into(), String::new(), 140., false);
                action(
                    &mut result,
                    cx,
                    12,
                    y,
                    if rec["published"] == true {
                        "完成"
                    } else {
                        "仅保存在本机"
                    },
                    false,
                    json!({"op":"local"}),
                );
            }
            root = result.place(root, &mut top);
        } else {
            let mut files = forms::Group::new().title("本轮设备".into());
            let card = get(&self.state.wifi, "card");
            files.row(
                cx,
                "本机网卡".into(),
                if card.is_empty() {
                    "等待网卡信息"
                } else {
                    card
                }
                .into(),
                0.,
                false,
            );
            let ready = f["path"].is_string();
            let y = files.row(
                cx,
                "竞速文件".into(),
                if ready {
                    format!("1 GB · {}", get(f, "path"))
                } else {
                    "1 GB · 单次计时，次数不限".into()
                },
                140.,
                false,
            );
            let idle = busy.is_empty() && r["dir"].is_null();
            if idle {
                action(
                    &mut files,
                    cx,
                    13,
                    y,
                    if ready {
                        "重新生成"
                    } else {
                        "生成竞速文件"
                    },
                    false,
                    json!({"op":"generate"}),
                );
            }
            let y = files.row(
                cx,
                "保存位置".into(),
                get(f, "folder").to_owned(),
                140.,
                false,
            );
            if idle {
                files.child(click(
                    button(386., y - 15., 134., 30., "选择位置", false),
                    91514,
                    cx,
                    |_, w, cx| picker(None, w, cx),
                ));
            }
            root = files.place(root, &mut top);
            let mut proto = forms::Group::new().title("竞速协议".into());
            let options = r["protocols"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            if options.is_empty() {
                proto.row(
                    cx,
                    "暂无可用协议".into(),
                    "请先在设置中启用需要的传输协议。".into(),
                    0.,
                    false,
                );
            }
            for (row, chunk) in options.chunks(3).enumerate() {
                let mut bar = div();
                for (i, option) in chunk.iter().enumerate() {
                    let selected = r["protocol"] == *option;
                    let id = option.as_str().unwrap_or("").to_owned();
                    let item = button(
                        32. + i as f32 * 166.,
                        3.,
                        156.,
                        32.,
                        protocol_name(&id).to_owned(),
                        selected,
                    );
                    bar = if idle {
                        bar.child(click(item, 91600 + row * 3 + i, cx, move |s, _, _| {
                            send(s, json!({"op":"protocol","protocol":id}))
                        }))
                    } else {
                        bar.child(item)
                    };
                }
                proto.append(40., bar);
            }
            root = proto.place(root, &mut top);
            if auth {
                let mut group = forms::Group::new().title("选择竞速方向".into());
                if r["dir"].is_number() {
                    let y = group.row(
                        cx,
                        "本轮进行中".into(),
                        "返回主页继续收发。".into(),
                        140.,
                        false,
                    );
                    action(
                        &mut group,
                        cx,
                        15,
                        y,
                        "取消本轮",
                        false,
                        json!({"op":"cancel"}),
                    );
                } else {
                    for (dir, title, hint) in [
                        (0, "发送", "自动回主页，点击附近设备发送竞速文件。"),
                        (
                            1,
                            "接收",
                            "先将样本传给对端，再选择接收，等待对端原样发回。",
                        ),
                    ] {
                        let y = group.row(cx, title.into(), hint.into(), 140., false);
                        if idle && ready && r["protocol"].is_string() {
                            action(
                                &mut group,
                                cx,
                                16 + dir,
                                y,
                                if dir == 0 { "去发送" } else { "去接收" },
                                true,
                                json!({"op":"arm","dir":dir}),
                            );
                        } else {
                            group.child(
                                button(
                                    386.,
                                    y - 15.,
                                    134.,
                                    30.,
                                    if dir == 0 { "去发送" } else { "去接收" },
                                    false,
                                )
                                .opacity(0.42),
                            );
                        }
                    }
                }
                root = group.place(root, &mut top);
            }
        }
        root.h(px(top + 4.))
    }
}
