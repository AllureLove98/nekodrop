// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use live::{Action, Snapshot};
use nekodrop_core::{l10n::L, settings::Settings};
use nekodrop_win_shell::{
    contract::{ShellEvent as E, ShellLocalizedStrings, ShellPeerCard, ShellUiSnapshot},
    host::NativeHost,
};
use serde_json::json;
use std::{sync::mpsc, time::Duration};

// GPUI on Windows posts WM_QUIT when its last HWND disappears.
struct Anchor;
impl Render for Anchor {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
/// Staged paths the drag-float window must flag as unsupported: links stay valid,
/// everything else must be an existing regular file (WPF `IsInvalidPath` / `SendRules.Check`).
pub(super) fn invalid_staged(files: &[String]) -> Vec<String> {
    files
        .iter()
        .filter(|p| {
            if nekodrop_core::transfers::is_sendable_url(p) {
                return false;
            }
            let path = std::path::Path::new(p.as_str());
            path.is_dir() || !path.is_file()
        })
        .cloned()
        .collect()
}
pub(super) fn snapshot(s: &Settings, state: &Snapshot) -> ShellUiSnapshot {
    let mut devices = Vec::new();
    let mut tray_only = Vec::new();
    for p in &state.devices {
        let ask = &p["ask"];
        let get = |k: &str| p[k].as_str().unwrap_or_default().to_owned();
        let card = ShellPeerCard {
            id: get("id"),
            name: get("name"),
            model: get("model"),
            protocol: get("protocol"),
            protocol_label: get("protocolLabel"),
            status: get("status"),
            state: get("state"),
            is_default: p["isDefault"] == true,
            busy: p["busy"] == true,
            progress: p["progress"].as_f64().unwrap_or_default(),
            can_cancel: p["canCancel"] == true,
            confirm_cancel: p["confirmCancel"] == true,
            for_ask: p["forAsk"] == true,
            receive_waiting: ask.is_object() && ask["receiving"] != true,
            receive_receiving: ask["receiving"] == true,
            receive_progress: ask["progress"].as_f64().unwrap_or_default().clamp(0., 1.),
            receive_progress_known: ask["receiveProgressKnown"] == true,
        };
        if card.for_ask || p["stale"] == true {
            if card.receive_waiting || card.receive_receiving || card.is_busy() {
                tray_only.push(card)
            }
        } else {
            devices.push(card)
        }
    }
    ShellUiSnapshot {
        theme:skin::native(state),
        default_targets:nekodrop_core::default_target::DefaultDevices::load(&s.default_devices)
            .into_iter().map(|d|nekodrop_win_shell::contract::ShellDefaultTarget{
                name:d.name,protocol:d.protocol,key:d.key
            }).collect(),
        strings: ShellLocalizedStrings::from_core_l10n(),
        air_state: state.wifi["radio"]
            .as_str()
            .unwrap_or("service_stopped")
            .into(),
        plugin_tray_menus: state.tray_groups.clone(),
        tray_icon_mode: s.tray_icon.clone(),
        allow_discoverable: s.discoverable,
        mode: state.wifi["mode"].as_str().unwrap_or("off").into(),
        auto_accept_mode: s.auto_accept_mode.clone(),
        finder_look: s.finder_look,
        drag_float_enabled: s.drag_float_window,
        drag_float_pinned: s.drag_float_pinned,
        drag_float_anchor: s.drag_float_anchor,
        drag_float_dock: s.drag_float_dock.clone(),
        drag_float_x: s.drag_float_x,
        drag_float_y: s.drag_float_y,
        staged: state.files.clone(),
        invalid_staged: invalid_staged(&state.files),
        devices,
        tray_only,
        ..Default::default()
    }
}
pub fn start(
    base: &Ui,
    cx: &mut App,
    tx: mpsc::Sender<E>,
    rx: mpsc::Receiver<E>,
) -> Result<(), String> {
    let Some(l) = base.live.clone() else {
        return Ok(());
    };
    let path = AppPaths::discover().map_err(|e| e.to_string())?.settings;
    let repo = SettingsRepository(path);
    let settings = repo.load().map_err(|e| e.to_string())?;
    L::use_lang(&settings.language);
    use nekodrop_win_shell::shell_reg;
    shell_reg::set_identity();
    if std::env::current_exe().is_ok_and(|exe| {
        exe.with_file_name("nekodrop-engine.exe").is_file()
            || exe.with_file_name("nekodrop-service-rs.exe").is_file()
    }) {
        shell_reg::register_shell(settings.start_with_windows, L::code(), &L::t("verb"));
        shell_reg::register_identity();
    }
    let host = NativeHost::start_with_menu(
        settings.clone(),
        snapshot(&settings, &base.state),
        move |e| {
            let _ = tx.send(e);
        },
        true,
    )?;
    let bounds = Bounds::centered(None, size(px(4.), px(4.)), cx);
    if let Err(e) = cx.open_window(
        WindowOptions {
            show: false,
            focus: false,
            kind: WindowKind::PopUp,
            titlebar: None,
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_, cx| cx.new(|_| Anchor),
    ) {
        host.stop();
        return Err(e.to_string());
    }
    let ui = base.clone();
    cx.spawn(async move |cx| drive(cx, ui, l, settings, repo, host, rx).await)
        .detach();
    Ok(())
}
async fn drive(
    cx: &mut AsyncApp,
    mut ui: Ui,
    l: live::Live,
    mut settings: Settings,
    repo: SettingsRepository,
    host: NativeHost,
    rx: mpsc::Receiver<E>,
) {
    let mut visible = true;
    let mut looking = false;
    let mut prompt=None;
    let mut last_request = String::new();
    let mut main_was_open = false;
    let mut main_closed = None;
    loop {
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
        let mut open = None;
        let mut tab = None;
        let mut toggle = false;
        let mut finder_sync = false;
        if let Some(state) = l.changed(ui.state.version) {
            if state.saved != ui.state.saved {
                if let Ok(s) = repo.load() {
                    let language_changed = settings.language != s.language;
                    if language_changed {
                        L::use_lang(&s.language);
                    }
                    if settings.start_with_windows != s.start_with_windows || language_changed {
                        if let Ok(exe)=std::env::current_exe(){
                            if exe.with_file_name("nekodrop-engine.exe").is_file() ||
                               exe.with_file_name("nekodrop-service-rs.exe").is_file(){
                                if language_changed {
                                    nekodrop_win_shell::shell_reg::register_shell(s.start_with_windows, L::code(), &L::t("verb"));
                                } else {
                                    nekodrop_win_shell::shell_reg::register_startup(&exe.to_string_lossy(),s.start_with_windows);
                                }
                            }
                        }
                    }
                    if settings.finder_look != s.finder_look {
                        finder_sync = true;
                    }
                    settings = s
                }
            }
            let pending = state
                .devices
                .iter()
                .find_map(|v| {
                    if v["ask"]["receiving"] == true {
                        None
                    } else {
                        v["ask"]["id"].as_str().map(|id| (id.to_owned(), v))
                    }
                });
            let pending_id = pending
                .as_ref()
                .map(|(id, _)| id.clone())
                .unwrap_or_default();
            if !pending_id.is_empty() && pending_id != last_request {
                // App.Events.cs:299: an untrusted offer raises a Windows toast with
                // accept/decline/always actions; it only opens the main window when
                // no transfer window is on screen (that is the toast's default action).
                if let Some((_, v)) = pending {
                    let ask = &v["ask"];
                    let sender = ask["sender"].as_str().unwrap_or_default();
                    let what = ask["what"].as_str().unwrap_or_default();
                    let protocol = v["protocol"].as_str().unwrap_or_default();
                    if !visible {
                        use nekodrop_win_shell::contract::ToastPayload;
                        let title = if protocol == "airdrop" {
                            L::f("ask.title", &[&sender])
                        } else {
                            L::f("ask.via", &[&sender, &protocol])
                        };
                        let _ = nekodrop_win_shell::toast::show_toast(&ToastPayload::Ask {
                            id: pending_id.clone(),
                            sender: sender.to_owned(),
                            what: what.to_owned(),
                            protocol: protocol.to_owned(),
                            hero_image_path: None,
                            allow_always: protocol == "airdrop",
                            title_text: title,
                            accept_label: L::t("accept"),
                            always_accept_label: L::t("accept.always"),
                            decline_label: L::t("decline"),
                        });
                        // Only remember offers we actually toasted: if a window was
                        // showing the request when it arrived, closing that window
                        // must still be able to raise the toast for an unanswered offer.
                        last_request = pending_id.clone();
                    }
                }
            }
            if pending_id.is_empty() {
                last_request.clear();
            }
            host.update(settings.clone(), snapshot(&settings, &state));
            if skin::changed(&ui.state, &state) && skin::activate(&state) {
                let _ = cx.update(|cx| cx.refresh_windows());
            }
            let _=cx.update(|cx|plugin_views::sync_prompt(&mut prompt,state.plugin_dialog.as_ref(),&l,cx));
            ui.apply(state);
        }
        while let Ok(e) = rx.try_recv() {
            match e{
 E::TrayQuit=>{host.stop();let _=cx.update(|cx|cx.quit());return}
 E::TrayLeftClick=>toggle=true,
 E::TrayOpenMain=>open=Some(Main),
 E::TrayOpenWifi=>open=Some(Wifi),E::TrayOpenSettings(target)=>{open=Some(Page::Settings);tab=Some(match target.as_str(){"network"=>1,"appleid"=>2,"share"|"mta"=>3,"plugins"=>4,"store"=>5,"advanced"|"hardware"=>6,"about"|"updates"=>7,_=>0})},
 E::TrayPluginAction{plugin_id,action_id}=>l.send(Action::PluginAction(json!({"source":"tray","pluginId":plugin_id,"actionId":action_id}))),
 E::TrayRunReport=>l.send(Action::Report),
 E::TrayToggleDiscoverable(on)=>l.send(Action::Settings(json!({"Discoverable":on}))),
 E::TrayToggleAutoAccept=>{
 let enable=settings.auto_accept_mode=="off";
 if !enable||rfd::MessageDialog::new().set_title("NekoDrop").set_description("允许自动接收所有人发送的文件？").set_buttons(rfd::MessageButtons::YesNo).show()==rfd::MessageDialogResult::Yes{
 l.send(Action::Settings(json!({"AutoAcceptMode":if enable{"everyone"}else{"off"},"Ask":!enable})))}
 }
 E::TraySelectMode(mode)=>l.send(Action::Service(json!({"do":"mode","mode":mode}))),
 E::DragFloatLookingChanged(on)=>{looking=on;l.send(Action::Look(visible||looking,visible))}
 E::DragFloatClear=>l.send(Action::Clear),
 E::DragFloatRemoveStaged(path)=>l.send(Action::Unstage(path)),
 E::DragFloatStripInvalid=>{
 for path in invalid_staged(&ui.state.files){l.send(Action::Unstage(path))}
 }
 E::DragFloatPinChanged(on)=>l.send(Action::Settings(json!({"DragFloatPinned":on}))),
 // RegisterHotKey failed because another process owns the combo; surface it
 // the way the WPF settings page does instead of silently keeping the old key.
 E::HotkeyRejected(combo)=>{
 let _=nekodrop_win_shell::toast::show_toast(&nekodrop_win_shell::contract::ToastPayload::Copied{title:"NekoDrop".to_owned(),body:L::f("set.hotkeyTaken",&[&combo])});
 }
 E::DragFloatPlacementChanged{dock,anchor,x,y}=>l.send(Action::Settings(json!({"DragFloatDock":dock,"DragFloatAnchor":anchor,"DragFloatX":x,"DragFloatY":y}))),
 E::DragFloatCancelDevice(id)=>l.send(Action::Transfer("arm_or_cancel_transfer",json!({"deviceId":id}))),
 E::DragFloatSend{items,target_ids}=>{
 if target_ids.is_empty() {
     // Dropping on the desktop panel stages files in place. Only the
     // explicit open action (no paths and no targets) opens a send window.
     if items.is_empty() { open=Some(Send) } else { ui.stage_files(items) }
 }
 else{l.send(Action::Transfer("send_to_devices",json!({"deviceIds":target_ids,"files":if items.is_empty(){serde_json::Value::Null}else{json!(items)}})))}
 }
 E::DragFloatAddFiles=>ui.pick(None),
 E::HotkeyTriggered{selected_files}=>{
 if selected_files.is_empty(){open=Some(Main)}else{
    l.send(Action::Explorer(selected_files.iter().map(|p|p.to_string_lossy().into_owned()).collect(),true));
    open=Some(Send)
 }
 }
 E::SecondInstanceArgs(args)=>{
 // Toast buttons relaunch us with a nekodrop: URI (toast.rs:91-93); answer it here
 // so accept/decline/always work without opening the main window first.
 let mut handled=false;
 if let Some(uri)=args.iter().find(|a|a.starts_with("nekodrop:")).cloned(){
   let rest=uri.strip_prefix("nekodrop:").unwrap_or_default();
   let (path,query)=rest.split_once('?').unwrap_or((rest,""));
   let mut id=String::new();
   let mut accept=false;
   let mut always=false;
   for kv in query.split('&').filter(|s|!s.is_empty()){
     let (k,v)=kv.split_once('=').unwrap_or((kv,""));
     match k{
       "id"=>id=percent_decode(v),
       "accept"=>accept=v=="1",
       "always"=>always=v=="1",
       _=>{}
     }
   }
   match path{
     "answer" if !id.is_empty()=>{
       l.send(Action::Transfer("answer_request",json!({"requestId":id,"accept":accept,"alwaysAccept":always})));
       handled=true;
     }
     "update"=>{open=Some(Settings);tab=Some(7);handled=true;}
     "open"=>{open=Some(Main);handled=true;}
     _=>{}
   }
 }
 if !handled{
 let (send,files)=send_args(&args);
 if files.is_empty(){open=Some(if send{Send}else{Main})}else{l.send(Action::Explorer(files,send));open=Some(Send)}
 }
 }
 // The WebView drag callbacks are only emitted by the Tauri drop hook, and the
 // native host never deactivates the app; accept them so the match stays exhaustive.
 E::WebViewDropQuery{..}|E::WebViewDragLeft{..}|E::WebViewDropped{..}|E::AppDeactivated{..}=>{}
 }
        }
        if cx
            .update(|cx| {
                let main = cx
                    .windows()
                    .iter()
                    .filter_map(|h| h.downcast::<Ui>())
                    .find(|h| h.read(cx).is_ok_and(|s| s.page == Main));
                if main_was_open && main.is_none() {
                    main_closed = Some(Instant::now());
                }
                main_was_open = main.is_some();
                if toggle && open.is_none() && settings.finder_look {
                    if crate::finder::is_open(cx) {
                        crate::finder::close(cx);
                    } else {
                        crate::finder::open(&ui, cx);
                    }
                } else if toggle && open.is_none() {
                    if let Some(h) = main {
                        let _ = h.update(cx, |s, w, cx| {
                            if s.panel.shown.elapsed() > Duration::from_millis(600) {
                                s.close_panel(w, cx);
                            } else if s.panel.closing.is_none() {
                                w.activate_window();
                            }
                        });
                    } else if main_closed
                        .is_none_or(|at| at.elapsed() >= Duration::from_millis(400))
                    {
                        open = Some(Main);
                    }
                }
                if finder_sync {
                    if settings.finder_look {
                        if let Some(h) = cx
                            .windows()
                            .iter()
                            .filter_map(|h| h.downcast::<Ui>())
                            .find(|h| h.read(cx).is_ok_and(|u| u.page == Main))
                        {
                            let _ = h.update(cx, |_, w, _| w.remove_window());
                        }
                        crate::finder::open(&ui, cx);
                    } else {
                        crate::finder::close(cx);
                    }
                }
                if let Some(page) = open {
                    if settings.finder_look && matches!(page, Main | Send) {
                        crate::finder::open(&ui, cx);
                    } else {
                        main_was_open |= page == Main;
                        ui.open_tab(page, tab.filter(|_| page == Page::Settings), cx);
                    }
                    cx.activate(true)
                }
                let now = cx
                    .windows()
                    .iter()
                    .filter_map(|h| h.downcast::<Ui>())
                    .any(|h| h.read(cx).is_ok_and(|u| matches!(u.page, Main | Send)));
                if now != visible {
                    visible = now;
                    l.send(Action::Look(visible || looking, visible))
                }
            })
            .is_err()
        {
            host.stop();
            break;
        }
    }
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex_digit(b[i + 1]), hex_digit(b[i + 2])) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
fn hex_digit(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod transfer_tests {
    use super::{Settings, Snapshot, json, snapshot};
    use nekodrop_win_shell::tray::{TrayReceiveState::*, tray_receive_status};
    #[test]
    fn transfer_state_priority_and_cleanup() {
        let mut s = Snapshot {
            wifi: json!({"radio":"ready"}),
            ..Default::default()
        };
        let check = |state: &Snapshot| {
            let v = snapshot(&Settings::default(), state);
            let (kind, text) = tray_receive_status(&v);
            println!("tray: {kind:?} {text}, targets={}", v.devices.len());
            (kind, text, v.devices.len())
        };
        assert_eq!(check(&s).0, Idle);
        s.devices.push(
            json!({"id":"tx","busy":true,"state":"sending","status":"发送中 19%","progress":0.19}),
        );
        assert_eq!(check(&s), (Sending, "发送中 19%".into(), 1));
        s.devices
            .push(json!({"id":"ask","forAsk":true,"ask":{"id":"r1","receiving":false}}));
        let waiting = check(&s);
        assert_eq!((waiting.0, waiting.2), (Waiting, 1));
        s.devices[1]["ask"]["receiving"] = json!(true);
        let unknown = check(&s);
        assert_eq!(unknown.0, Receiving);
        assert!(!unknown.1.contains('%'));
        s.devices[1]["ask"]["receiveProgressKnown"] = json!(true);
        s.devices[1]["ask"]["progress"] = json!(0.42);
        assert!(check(&s).1.contains("42%"));
        s.devices
            .push(json!({"id":"rx2","stale":true,"ask":{"id":"r2","receiving":true}}));
        assert_eq!(check(&s), unknown);
        s.devices.truncate(1);
        assert_eq!(check(&s).0, Sending);
        s.devices[0] = json!({"id":"tx","state":"cancelled","busy":false});
        assert_eq!(check(&s).0, Idle);
    }
}

#[cfg(test)]
mod toast_uri_tests {
    use super::percent_decode;
    #[test]
    fn decodes_toast_answer_ids() {
        assert_eq!(percent_decode("3f1a%2Db"), "3f1a-b");
        assert_eq!(percent_decode("plain"), "plain");
        assert_eq!(percent_decode("%zz%2"), "%zz%2");
    }
}
