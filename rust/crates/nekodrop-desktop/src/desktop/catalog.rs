use super::*;
use nekodrop_contracts::plugin_manifest::{permissions, PluginManifest};
use nekodrop_core::{
    modules::ModuleSettingsStore,
    plugin_host::PluginHost,
    plugin_installer::PluginInstaller,
    store::{StoreCatalog, StoreEntry, ThemeEntry},
    updater,
};
use nekodrop_win_platform::{dpapi_cipher, uac};
use std::{collections::BTreeMap, path::Path};

#[derive(Default)]
pub(super) struct Catalog {
    packages: Vec<StoreEntry>,
    pub themes: Vec<ThemeEntry>,
    pub(super) release: Option<updater::Release>,
}
fn localized(map: &BTreeMap<String, String>) -> String {
    PluginManifest::pick_text(map, L::code())
        .unwrap_or_default()
        .to_owned()
}
fn manifest(m: &PluginManifest) -> Value {
    json!({"id":m.id,"name":localized(&m.name),"description":localized(&m.description),
        "version":m.version,"author":m.publisher,"runtime":m.entry_type,"homepage":m.homepage,"permissions":m.permissions})
}
fn denied(id: &str) -> Vec<String> {
    let store = ModuleSettingsStore::new(ModuleSettingsStore::default_folder());
    store
        .load(id, dpapi_cipher().as_ref())
        .get("$denied")
        .map(|v| {
            v.split(',')
                .map(str::trim)
                .filter(|p| permissions::OPTIONAL.contains(p))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}
fn elevated(args: Vec<String>) -> Result<String, String> {
    let (success, detail) =
        uac::run_plugin_op_elevated(&std::env::current_exe().map_err(err)?, &args)?;
    if !success {
        return Err(detail.unwrap_or_else(|| "cancelled".into()));
    }
    Ok(detail.unwrap_or_else(|| L::t("store.installed")))
}
pub(super) fn cli(args: &[String]) -> Result<i32, String> {
    let exe = std::env::current_exe().map_err(err)?;
    let root = exe.parent().ok_or("missing installation path")?;
    let (code, msg) = PluginInstaller::run_op(
        args,
        &root.join("plugins"),
        root,
        nekodrop_win_platform::plugin_platform_hooks().as_ref(),
    );
    println!("{msg}");
    Ok(code)
}
fn find_package(d: &Desktop, v: &Value) -> Result<StoreEntry, String> {
    d.catalog
        .lock()
        .unwrap()
        .packages
        .iter()
        .find(|p| {
            v["id"] == p.manifest.id
                && v["version"] == p.manifest.version
                && v["sha256"] == p.sha256
                && v["source"] == p.source
        })
        .cloned()
        .ok_or_else(|| "catalog entry changed; refresh the store".into())
}
async fn package_args(entry: &StoreEntry, folder: &Path) -> Result<Vec<String>, String> {
    if !ModuleSettingsStore::is_valid_id(&entry.manifest.id)
        || !entry
            .manifest
            .version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".+-_".contains(c))
    {
        return Err("invalid package name".into());
    }
    let file = StoreCatalog::download_entry(entry, folder, None)
        .await
        .ok_or("package download or verification failed")?;
    let m = PluginInstaller::read_manifest(&file)?;
    if m.id != entry.manifest.id
        || m.version != entry.manifest.version
        || m.permissions != entry.manifest.permissions
    {
        return Err("manifest mismatch".into());
    }
    Ok(vec![
        file.to_string_lossy().into_owned(),
        entry.sha256.clone(),
        entry.source.clone(),
        if entry.reviewed {
            "reviewed"
        } else {
            "unreviewed"
        }
        .into(),
    ])
}
/// Start the verified installer just like the WPF updater. The installer
/// closes the desktop, so a separate unelevated helper waits for success.
fn launch_update(path: &Path, delete_after: bool, show: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    if delete_after {
        let helper = path.with_file_name(format!("nekodrop-cleanup-{}.ps1", uuid::Uuid::new_v4()));
        let start = || -> std::io::Result<()> {
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&helper)?;
            file.write_all(updater::CLEANUP_SCRIPT_PS1.as_bytes())?;
            drop(file);
            let system = std::env::var_os("SystemRoot")
                .ok_or_else(|| std::io::Error::other("no Windows directory"))?;
            let powershell =
                Path::new(&system).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
            std::process::Command::new(powershell)
                .args(updater::build_cleanup_powershell_args(&helper, path, show))
                .creation_flags(0x08000000)
                .spawn()?;
            Ok(())
        };
        if start().is_ok() {
            return Ok(());
        }
        let _ = std::fs::remove_file(helper);
    }
    let mut args = vec!["/SILENT".to_owned(), "/NORESTART".to_owned()];
    if show {
        args.push("/SHOWAPP".to_owned());
    }
    uac::run_elevated(path, &args, false, false).map_err(err)?;
    Ok(())
}
impl Desktop {
    pub(super) fn installed(&self) -> Result<Vec<Value>, String> {
        let host = PluginHost::load(&self.core.paths().plugins);
        let settings = self.core.settings().map_err(err)?;
        let mut list = Vec::new();
        for p in host.engines {
            let m = &p.manifest;
            let mut item = manifest(m);
            let denied = denied(&m.id);
            item["enabled"] = json!(!settings.plugins_off.contains(&m.id));
            item["grantedPermissions"] = json!(m
                .permissions
                .iter()
                .filter(|v| !denied.contains(v))
                .collect::<Vec<_>>());
            item["settings"]=json!(m.settings.iter().map(|s|json!({
                "key":s.key,"label":localized(&s.label),"description":localized(&s.hint),"type":s.kind,
                "default":s.default.as_ref().map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())),
                "choices":s.options.iter().map(|opt|json!({"value":opt.value,"label":localized(&opt.label)})).collect::<Vec<_>>()
            })).collect::<Vec<_>>());
            list.push(item);
        }
        for (name, error) in host.broken {
            list.push(json!({"id":name,"name":name,"error":error,"enabled":false,"description":"","runtime":"",
                "version":"","author":"","permissions":[],"grantedPermissions":[],"settings":[]}));
        }
        Ok(list)
    }
    pub(super) async fn catalog_action(&self, app: &AppHandle, cmd: &str, a: &Value) -> Reply {
        match cmd {
            "set_plugin_permission" => {
                let id = a["id"].as_str().ok_or("plugin required")?;
                let perm = a["perm"].as_str().ok_or("permission required")?;
                let allowed = a["allowed"].as_bool().ok_or("permission value required")?;
                let host = PluginHost::load(&self.core.paths().plugins);
                if !permissions::OPTIONAL.contains(&perm)
                    || !host
                        .engines
                        .iter()
                        .any(|p| p.manifest.id == id && p.manifest.has_permission(perm))
                {
                    return Err("permission not declared".into());
                }
                let mut list = denied(id);
                list.retain(|v| v != perm);
                if !allowed {
                    list.push(perm.to_owned());
                }
                ModuleSettingsStore::new(ModuleSettingsStore::default_folder())
                    .save(
                        id,
                        "$denied",
                        &list.join(","),
                        false,
                        dpapi_cipher().as_ref(),
                    )
                    .map_err(err)?;
                self.core.reload_plugins();
                Ok(Value::Null)
            }
            "fetch_store_catalog" => {
                let sources: Vec<String> =
                    serde_json::from_value(a["sources"].clone()).map_err(err)?;
                let (entries, themes, errors) = StoreCatalog::load(&sources).await;
                let installed = self.core.plugins(None);
                let plugins = entries
                    .iter()
                    .map(|e| {
                        let mut item = manifest(&e.manifest);
                        item["url"] = json!(e.download);
                        item["size"] = json!(e.size);
                        item["source"] = json!(e.source);
                        item["sha256"] = json!(e.sha256);
                        item["installedVersion"] = installed["plugins"]
                            .as_array()
                            .and_then(|v| v.iter().find(|m| m["id"] == e.manifest.id))
                            .map(|v| v["version"].clone())
                            .unwrap_or_default();
                        item
                    })
                    .collect::<Vec<_>>();
                let local = self.themes();
                let theme_list=themes.iter().map(|e|json!({"id":e.id,"name":e.name,"description":"","author":e.author,"version":e.version,
                    "url":e.download,"source":e.source,"sha256":e.sha256,"size":e.size,"previewUrl":e.preview,
                    "installed":local.iter().any(|t|t["id"]==e.id)})).collect::<Vec<_>>();
                let mut cache = self.catalog.lock().unwrap();
                cache.packages = entries;
                cache.themes = themes;
                let errors = errors
                    .into_iter()
                    .enumerate()
                    .map(|(i, msg)| (i.to_string(), msg))
                    .collect::<BTreeMap<_, _>>();
                Ok(json!({"plugins":plugins,"themes":theme_list,"errors":errors}))
            }
            "install_store_plugin"
            | "update_all_plugins"
            | "remove_plugin"
            | "install_plugin_file"
            | "set_builtin_modules" => {
                let tmp = tempfile::tempdir().map_err(err)?;
                let args = match cmd {
                    "install_store_plugin" => {
                        let entry = find_package(self, &a["entry"])?;
                        let mut args = vec!["install".into()];
                        args.extend(package_args(&entry, tmp.path()).await?);
                        args
                    }
                    "update_all_plugins" => {
                        let mut args = vec!["update".into()];
                        for v in a["entries"].as_array().ok_or("entries required")? {
                            let entry = find_package(self, v)?;
                            args.extend(package_args(&entry, tmp.path()).await?);
                        }
                        args
                    }
                    "install_plugin_file" => {
                        let path = Path::new(a["path"].as_str().ok_or("package required")?);
                        let sha = PluginInstaller::file_sha256(path).map_err(err)?;
                        let m = PluginInstaller::read_manifest(path)?;
                        let prompt = format!(
                            "{}\n{}\n{}",
                            L::f("store.installAsk", &[&localized(&m.name)]),
                            L::t("store.unverified"),
                            m.permissions.join(", ")
                        );
                        let answer = rfd::AsyncMessageDialog::new()
                            .set_title("NekoDrop")
                            .set_description(prompt)
                            .set_buttons(rfd::MessageButtons::OkCancel)
                            .show()
                            .await;
                        if answer != rfd::MessageDialogResult::Ok {
                            return Ok(json!(""));
                        }
                        vec!["install".into(), path.to_string_lossy().into_owned(), sha]
                    }
                    "set_builtin_modules" => {
                        let modules: Vec<String> =
                            serde_json::from_value(a["modules"].clone()).map_err(err)?;
                        vec!["modules".into(), modules.join(",")]
                    }
                    _ => vec![
                        "remove".into(),
                        a["id"].as_str().ok_or("plugin required")?.to_owned(),
                    ],
                };
                let message = tauri::async_runtime::spawn_blocking(move || elevated(args))
                    .await
                    .map_err(err)??;
                self.core.reload_plugins();
                self.publish(app)?;
                Ok(json!(message))
            }
            "check_for_updates" => {
                let settings = self.core.settings().map_err(err)?;
                let result = updater::check_updates(
                    settings.preview_updates,
                    &updater::default_update_cache_path(),
                )
                .await;
                let release = result.release.filter(|r| {
                    a["manual"] == true || r.version.to_string() != settings.skip_version
                });
                let dto=release.as_ref().map(|r|json!({"version":r.version.to_string(),"tag":r.tag,"preview":r.preview,
                    "url":r.page,"installerUrl":r.url,"sha256":r.sha256,"notes":"","size":0,"publishedAt":""}));
                if matches!(
                    result.status,
                    updater::CheckStatus::Available | updater::CheckStatus::UpToDate
                ) {
                    let previous = std::mem::replace(
                        &mut self.catalog.lock().unwrap().release,
                        release.clone(),
                    );
                    if let Some(found) = release.filter(|r| {
                        a["manual"] != true
                            && previous.as_ref().map(|p| p.version) != Some(r.version)
                    }) {
                        use nekodrop_win_shell::{contract::ToastPayload, toast::show_toast};
                        let _ = show_toast(&ToastPayload::Update {
                            version: found.version.to_string(),
                            preview: found.preview,
                            title_text: L::f("update.title", &[&found.version]),
                            body_text: L::t(if found.preview {
                                "update.bodyPreview"
                            } else {
                                "update.body"
                            }),
                            now_label: L::t("update.now"),
                            later_label: L::t("update.later"),
                        });
                    }
                    self.publish(app)?;
                }
                Ok(
                    json!({"available":dto.is_some(),"release":dto,"current":app.package_info().version.to_string(),"error":result.detail}),
                )
            }
            "download_and_install_update" => {
                let release = self
                    .catalog
                    .lock()
                    .unwrap()
                    .release
                    .clone()
                    .filter(|r| a["release"]["sha256"] == r.sha256 && a["release"]["tag"] == r.tag)
                    .ok_or("check for updates before installing")?;
                let settings = self.core.settings().map_err(err)?;
                let folder = self.core.paths().settings.with_file_name("updates");
                let path = updater::download_verified_installer(
                    &release,
                    &settings.update_source,
                    &folder,
                    None,
                )
                .await?;
                if !updater::verify_file_sha256(&path, &release.sha256).map_err(err)? {
                    return Err("installer verification failed".into());
                }
                launch_update(
                    &path,
                    settings.delete_installer_after_install,
                    settings.update_launch == "window",
                )?;
                Ok(Value::Null)
            }
            _ => Err("unknown store command".into()),
        }
    }
}
