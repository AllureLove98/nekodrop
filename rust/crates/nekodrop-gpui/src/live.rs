// SPDX-License-Identifier: GPL-2.0-only
//! The engine owns a Tokio runtime. Only immutable snapshots cross into GPUI.
use nekodrop_core::{history::TransferRecord, l10n::L, runtime::CoreRuntime};
use nekodrop_win_shell::clipboard;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::mpsc;
#[rustfmt::skip]
#[allow(dead_code)]
#[path="../../nekodrop-desktop/src/desktop/transfers.rs"]
mod transfers;
use nekodrop_core::updater;
use nekodrop_win_platform::uac;
use std::path::Path;
include!("../../nekodrop-desktop/src/desktop/launch_update.rs");
type Reply = Result<Value, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
struct Desktop {
    core: CoreRuntime,
    staged: Mutex<Vec<String>>,
}

#[derive(Clone, Default)]
pub struct Snapshot {
    pub version: u64,
    pub devices: Vec<Value>,
    pub history: Arc<Vec<TransferRecord>>,
    pub folder: String,
    pub protocols: Vec<String>,
    pub online: bool,
    pub error: String,
    pub files: Vec<String>,
    pub name: String,
    pub options: Vec<bool>,
    pub sort: bool,
    pub wifi: Value,
    pub update_status: String,
    pub update_tag: Option<String>,
    pub saved: u64,
}
pub enum Action {
    Transfer(&'static str, Value),
    Stage(Vec<String>),
    Clear,
    Delete(Option<String>),
    Settings(Value),
    Service(Value),
    Update(Option<String>),
    Dismiss,
    Look(bool, bool),
    Stop,
}
#[derive(Clone)]
pub struct Live {
    tx: mpsc::UnboundedSender<Action>,
    data: Arc<Mutex<Snapshot>>,
}
impl Live {
    pub fn send(&self, a: Action) {
        let _ = self.tx.send(a);
    }
    pub fn changed(&self, version: u64) -> Option<Snapshot> {
        let s = self.data.lock().ok()?;
        (s.version != version).then(|| s.clone())
    }
    pub fn start() -> (Self, std::thread::JoinHandle<()>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let data = Arc::new(Mutex::new(Snapshot::default()));
        let out = data.clone();
        let handle = std::thread::spawn(move || {
            let result = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .map_err(err)
                .and_then(|rt| {
                    rt.block_on(async {
                        let core = CoreRuntime::open_desktop(true).map_err(err)?;
                        let events = core.subscribe();
                        run(core, rx, &out, events).await
                    })
                });
            if let Err(e) = result {
                let mut s = out.lock().unwrap();
                s.error = e;
                s.version += 1
            }
        });
        (Self { tx, data }, handle)
    }
}
async fn run(
    core: CoreRuntime,
    mut rx: mpsc::UnboundedReceiver<Action>,
    out: &Mutex<Snapshot>,
    mut events: tokio::sync::broadcast::Receiver<Value>,
) -> Result<(), String> {
    let d = Desktop {
        core,
        staged: Mutex::default(),
    };

    let mut tr = transfers::Transfers::default();
    let mut settings = d.core.settings().map_err(err)?;
    L::use_lang(&settings.language);
    tr.reconcile(&d.core, &settings);
    tr.look(&d.core, true);
    let mut radio = crate::radio::Radio::new(d.core.service_link().is_some());
    radio.configure(&d.core, &settings, true);
    if let Some(link) = d.core.service_link() {
        link.set_panel_visible(true).await;
        link.request_status().await;
        link.wake().await;
    }
    let mut s = Snapshot::default();
    let mut tick = tokio::time::interval(Duration::from_millis(40));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let (mut dirty, mut history, mut counter) = (true, true, 0u64);
    let (results, mut updates) = mpsc::unbounded_channel::<(String, Option<updater::Release>)>();
    let mut pending: Option<updater::Release> = None;
    let mut updating = false;
    let mut timer = tokio::time::interval_at(
        tokio::time::Instant::now() + Duration::from_secs(60),
        Duration::from_secs(6 * 3600),
    );
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    enum Input {
        Updated(String, Option<updater::Release>),
        Command(Option<Action>),
        Frame(Result<Value, tokio::sync::broadcast::error::RecvError>),
        Tick,
        Radio(crate::radio::Signal),
    }
    loop {
        let input = tokio::select! {
                 cmd=rx.recv()=>Input::Command(cmd),
                 Some((msg,r))=updates.recv()=>Input::Updated(msg,r),
                 _=timer.tick()=>{if !settings.check_updates||updating||pending.is_some(){continue} Input::Command(Some(Action::Update(None)))},
                 ev=events.recv()=>Input::Frame(ev),
                 _=tick.tick()=>Input::Tick,
        Some(sig)=radio.events.recv()=>Input::Radio(sig),
               };
        match input {
            Input::Updated(msg, r) => {
                updating = false;
                s.update_status = msg;
                s.update_tag = r.as_ref().map(|r| r.tag.clone());
                pending = r;
                dirty = true;
            }
            Input::Radio(sig) => radio.handle(sig, &d.core, tr.is_looking()).await,
            Input::Command(cmd) => {
                let Some(cmd) = cmd else { break };
                dirty = true;
                s.error.clear();
                match cmd {
                    Action::Stop => break,
                    Action::Update(tag) => {
                        if updating {
                            continue;
                        }
                        let tx = results.clone();
                        if let Some(tag) = tag {
                            let Some(r) = pending.take().filter(|r| {
                                r.tag == tag && (!r.preview || settings.preview_updates)
                            }) else {
                                s.update_tag = None;
                                s.update_status = "更新通道已变更，请重新检查".into();
                                continue;
                            };
                            s.update_status = "正在下载并校验安装包…".into();
                            let folder = d.core.paths().settings.with_file_name("updates");
                            let source = settings.update_source.clone();
                            let delete = settings.delete_installer_after_install;
                            let show = settings.update_launch == "window";
                            tokio::spawn(async move {
                                let result = async {
                                    let path = updater::download_verified_installer(
                                        &r, &source, &folder, None,
                                    )
                                    .await?;
                                    if !updater::verify_file_sha256(&path, &r.sha256)
                                        .map_err(err)?
                                    {
                                        return Err("安装包校验失败".to_string());
                                    }
                                    launch_update(&path, delete, show)
                                }
                                .await;
                                let _ = tx.send(match result {
                                    Ok(()) => ("安装程序已启动".into(), None),
                                    Err(e) => (format!("更新失败：{e}"), Some(r)),
                                });
                            });
                        } else {
                            s.update_status = "正在检查更新…".into();
                            let preview = settings.preview_updates;
                            tokio::spawn(async move {
                                let result = updater::check_updates(
                                    preview,
                                    &updater::default_update_cache_path(),
                                )
                                .await;
                                let response = match (result.status, result.release) {
                                    (updater::CheckStatus::Available, Some(r)) => {
                                        (format!("发现新版本 {}", r.tag), Some(r))
                                    }
                                    (updater::CheckStatus::UpToDate, _) => {
                                        ("已是最新版本".into(), None)
                                    }
                                    (updater::CheckStatus::RateLimited, _) => {
                                        ("请求频繁，请稍后重试".into(), None)
                                    }
                                    _ => ("检查更新失败，请稍后重试".into(), None),
                                };
                                let _ = tx.send(response);
                            });
                        }
                        updating = true;
                        s.update_tag = None;
                    }
                    Action::Delete(key) => {
                        let mut rows = d.core.history();
                        if let Some(id) = key {
                            rows.retain(|r| r.id != id)
                        } else {
                            rows.clear()
                        }
                        if let Err(e) = d.core.save_history(&rows) {
                            s.error = e.to_string()
                        }
                        history = true;
                    }
                    Action::Look(on, visible) => {
                        tr.look(&d.core, on);
                        radio.look(on);
                        if let Some(link) = d.core.service_link() {
                            link.set_panel_visible(visible).await;
                            if visible {
                                link.wake().await;
                            }
                        }
                    }
                    Action::Dismiss => {}
                    Action::Transfer(name, args) => match tr.command(&d, name, &args) {
                        Ok(_) => {
                            if name == "send_to_devices" && args["files"].is_null() {
                                d.staged.lock().unwrap().clear()
                            }
                        }
                        Err(e) => s.error = e,
                    },
                    Action::Stage(files) => {
                        if files.is_empty() {
                            s.error = "剪贴板中没有可发送的内容".into()
                        } else {
                            let mut staged = d.staged.lock().unwrap();
                            for path in files {
                                if !staged.contains(&path) {
                                    staged.push(path)
                                }
                            }
                        }
                    }
                    Action::Clear => d.staged.lock().unwrap().clear(),
                    Action::Service(v) => {
                        if !d
                            .core
                            .service_link()
                            .is_some_and(|l| l.is_connected() && l.try_send_command(v))
                        {
                            s.error = "服务未连接".into()
                        }
                    }
                    Action::Settings(patch) => match d.core.update_settings(&patch) {
                        Ok(()) => s.saved += 1,
                        Err(e) => s.error = e.to_string(),
                    },
                }
            }
            Input::Frame(ev) => match ev {
                Ok(v) => match v["event"].as_str().unwrap_or("") {
                    "protocol.started" if v["protocol"] == "quickshare" => radio.proxy(&d.core),
                    "protocol.event" => {
                        if v["protocol"] == "quickshare" && v["data"]["event"] == "bt_ready" {
                            radio.ready(&settings, &v["data"])
                        }
                        if let Err(e) = tr.event(&d.core, &v) {
                            s.error = e
                        }
                        let data = &v["data"];
                        history |= matches!(data["event"].as_str(), Some("stored" | "lost"))
                            || data["event"] == "send"
                                && !matches!(
                                    data["state"].as_str(),
                                    Some("sending" | "asking" | "progress" | "finishing")
                                );
                        dirty = true;
                    }
                    "settings.changed" | "plugins.changed" => {
                        settings = d.core.settings().map_err(err)?;
                        tr.reconcile(&d.core, &settings);
                        radio.configure(&d.core, &settings, tr.is_looking());
                        dirty = true
                    }
                    "protocol.failed" => {
                        s.error = format!(
                            "{}: {}",
                            v["protocol"].as_str().unwrap_or(""),
                            v["data"]["reason"].as_str().unwrap_or("启动失败")
                        );
                        dirty = true
                    }
                    "service.changed" => {
                        s.wifi = d
                            .core
                            .service_link()
                            .and_then(|link| link.last_state())
                            .unwrap_or_default();
                        dirty = true
                    }
                    "service.wifi-connect" => {
                        if v["data"]["ok"] == false {
                            s.error = v["data"]["error"].as_str().unwrap_or("连接失败").into();
                            dirty = true
                        }
                    }
                    _ => {}
                },
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                Err(_) => {
                    s.error = "传输事件队列已满，请检查传输历史".into();
                    history = true;
                    dirty = true
                }
            },
            Input::Tick => {
                counter += 1;
                if counter % 25 == 1 {
                    dirty |= tr.sweep();
                    let status = d.core.status();
                    let protocols =
                        serde_json::from_value::<Vec<String>>(status["protocols"].clone())
                            .unwrap_or_default();
                    dirty |= s.protocols != protocols;
                    s.protocols = protocols;
                    s.online = !s.protocols.is_empty();
                    if counter % 250 == 1 && tr.is_looking() {
                        if let Some(link) = d.core.service_link() {
                            link.touch().await;
                        }
                    }
                }
                if history {
                    s.history = Arc::new(d.core.history());
                    history = false;
                    dirty = true
                }
                if dirty {
                    s.devices = tr.devices(&settings);
                    s.files = d.staged.lock().unwrap().clone();
                    s.folder = settings
                        .effective_save_folder()
                        .to_string_lossy()
                        .into_owned();
                    s.sort = settings.sort_received_files;
                    s.name = settings.device_name.clone();
                    s.options = vec![
                        settings.discoverable,
                        settings.local_send_on,
                        settings.quick_share_on,
                        settings.huawei_share_on,
                        settings.xiaomi_share_on,
                        settings.mta_on,
                        settings.show_transfer_speed,
                        settings.check_updates,
                        settings.preview_updates,
                        settings.delete_installer_after_install,
                        settings.apple_id_on,
                        settings.preserve_timestamps,
                        settings.auto_copy_received_text,
                    ];
                    s.version += 1;
                    *out.lock().unwrap() = s.clone();
                    dirty = false
                }
            }
        }
    }
    drop(radio);
    tr.look(&d.core, false);
    if let Some(link) = d.core.service_link() {
        link.set_panel_visible(false).await;
        link.client_quit(Duration::from_millis(750)).await;
    }
    d.core.shutdown().await;
    Ok(())
}

#[cfg(test)]
#[test]
fn loopback() {
    use nekodrop_core::{
        persistence::AppPaths,
        protocols::{ProtocolSpec, Readiness, ShareProtocol},
        settings::Settings,
    };
    use nekodrop_localsend::{Config, Engine, tls::Identity};
    use std::fs;
    // Exercise the real TLS engines on ephemeral loopback sockets with no LAN advertisement.
    struct Adapter(Arc<Engine>);
    impl ShareProtocol for Adapter {
        fn apply(&self, _: &Settings) {}
        fn look(&self, _: bool) {}
        fn cancel(&self, id: &str) {
            self.0.cancel(id)
        }
        fn answer(&self, id: &str, accept: bool) {
            self.0.answer(id, accept)
        }
        fn send_files(&self, id: &str, peer: &str, files: &[String]) {
            self.0.send_files(id, peer, files);
        }
        fn submit(&self, v: &Value) -> Result<(), String> {
            let id = v["id"].as_str().unwrap_or_default();
            match v["do"].as_str().unwrap_or_default() {
                "look" => {}
                "answer" => self.answer(id, v["accept"] == true),
                "send" => self.send_files(
                    id,
                    v["peer"].as_str().unwrap(),
                    &serde_json::from_value::<Vec<String>>(v["files"].clone()).unwrap(),
                ),
                _ => return Err(format!("unexpected {v}")),
            }
            Ok(())
        }
    }
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().to_owned();
    let folder = root.join("inbox");
    fs::create_dir(&folder).unwrap();
    let data = root.join("profile");
    fs::create_dir(&data).unwrap();
    let identity = Identity::load(None).unwrap();
    let fingerprint = identity.fingerprint.clone();
    let (tx, rx) = mpsc::unbounded_channel();
    let out = Arc::new(Mutex::new(Snapshot::default()));
    let observer = out.clone();
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(3)
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async move {
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = socket.local_addr().unwrap().port();
        let (engine, mut wire) =
            Engine::new(Config::new("GPUI".into(), folder.clone()), identity, port);
        tokio::spawn(engine.clone().serve(socket));
        let (forward, events) = tokio::sync::broadcast::channel(1000);
        tokio::spawn(async move {
            while let Some(data) = wire.recv().await {
                let _ = forward
                    .send(json!({"event":"protocol.event","protocol":"localsend","data":data}));
            }
        });
        let spec = ProtocolSpec {
            name: "localsend".into(),
            enabled: Box::new(|s| s.local_send_on),
            owns_peer: Box::new(|p| p.starts_with("ls:")),
            owns_request: Box::new(|p| p.starts_with("lsr:")),
            detect: Box::new(Readiness::yes),
            create: Box::new(move || Arc::new(Adapter(engine.clone()))),
            sends_urls: true,
            untrusted_names: true,
            resident: false,
        };
        let core = CoreRuntime::new(AppPaths::new(&data, &root), vec![spec]);
        core.update_settings(&json!({"Discoverable":false,"LocalSendOn":true,"SaveFolder":folder}))
            .unwrap();
        let actor = tokio::spawn(async move { run(core, rx, &out, events).await });
        let result = tokio::time::timeout(Duration::from_secs(20), async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let mut cfg = Config::new("GPUI QA".into(), root.join("return"));
            cfg.take_all = true;
            let (peer, _events) = Engine::new(
                cfg,
                Identity::load(None).unwrap(),
                listener.local_addr().unwrap().port(),
            );
            let server = tokio::spawn(peer.clone().serve(listener));
            peer.remember(
                &json!({"alias":"GPUI","protocol":"https","port":port,"fingerprint":fingerprint}),
                "127.0.0.1".parse().unwrap(),
            )
            .unwrap();
            let wait = || tokio::time::sleep(Duration::from_millis(60));
            while !observer.lock().unwrap().online {
                wait().await
            }
            wait().await;
            let bytes = (0..131073).map(|i| (i % 251) as u8).collect::<Vec<_>>();
            let path = root.join("payload.bin");
            fs::write(&path, &bytes).unwrap();
            let first = peer.send_files(
                "qa-in",
                &fingerprint,
                &[path.to_string_lossy().into_owned()],
            );
            let req = loop {
                let v = observer
                    .lock()
                    .unwrap()
                    .devices
                    .iter()
                    .find_map(|v| v["ask"]["id"].as_str().map(str::to_owned));
                if let Some(id) = v {
                    break id;
                }
                wait().await
            };
            tx.send(Action::Transfer(
                "answer_request",
                json!({"requestId":req,"accept":true}),
            ))
            .unwrap();
            first.await.unwrap();
            while !observer
                .lock()
                .unwrap()
                .history
                .iter()
                .any(|r| r.is_received() && !r.failed())
            {
                wait().await
            }
            assert_eq!(fs::read(folder.join("payload.bin")).unwrap(), bytes);
            println!("GPUI actor: receive + explicit accept + history + 131073 bytes verified");
            let id = observer
                .lock()
                .unwrap()
                .devices
                .iter()
                .find(|v| v["name"] == "GPUI QA" && v["forAsk"] == false)
                .unwrap()["id"]
                .clone();
            tx.send(Action::Stage(vec![path.to_string_lossy().into_owned()]))
                .unwrap();
            tx.send(Action::Transfer(
                "send_to_devices",
                json!({"deviceIds":[id]}),
            ))
            .unwrap();
            while !observer
                .lock()
                .unwrap()
                .history
                .iter()
                .any(|r| r.is_sent() && !r.failed())
            {
                wait().await
            }
            assert_eq!(fs::read(root.join("return/payload.bin")).unwrap(), bytes);
            println!("GPUI actor: stage + send + history + 131073 bytes verified");
            server.abort()
        })
        .await;
        tx.send(Action::Stop).unwrap();
        actor.await.unwrap().unwrap();
        let s = observer.lock().unwrap();
        assert!(
            result.is_ok(),
            "timeout: {:?} {:?} {} {:?}",
            s.protocols,
            s.devices,
            s.error,
            s.history
        );
    })
}
