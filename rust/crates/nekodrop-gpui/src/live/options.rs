// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use nekodrop_contracts::plugin_manifest::PluginSetting;
use nekodrop_core::{modules::ModuleSettingsStore, plugin_host::PluginHost};

impl Desktop {
    fn option_store(&self) -> ModuleSettingsStore {
        ModuleSettingsStore::new(self.core.paths().settings.with_file_name("module-settings"))
    }
    // Values are returned only to the local settings editor, never published to
    // tray snapshots, the online catalogue or other plugins.
    pub(super) fn installed_with_options(&self) -> Result<Vec<Value>, String> {
        let mut list = self.installed()?;
        let host = PluginHost::load(&self.core.paths().plugins);
        let store = self.option_store();
        let cipher = nekodrop_win_platform::dpapi_cipher();
        for plugin in &mut list {
            let Some(m) = host
                .engines
                .iter()
                .map(|p| &p.manifest)
                .find(|m| plugin["id"] == m.id)
            else {
                continue;
            };
            if m.settings.is_empty() {
                continue;
            }
            let stored = store.load(&m.id, cipher.as_ref());
            let values = nekodrop_win_platform::hooks::plugin_config_values(m, &stored);
            if let Some(rows) = plugin["settings"].as_array_mut() {
                for row in rows {
                    let Some(setting) = m.settings.iter().find(|s| s.key == row["key"]) else {
                        continue;
                    };
                    row["value"] = json!(PluginSetting::display_value(&values[&setting.key]));
                    row["maxLength"] = json!(setting.max_length);
                    row["min"] = json!(setting.min);
                    row["max"] = json!(setting.max);
                }
            }
        }
        Ok(list)
    }

    pub(super) fn save_option(&self, a: &Value) -> Reply {
        let host = PluginHost::load(&self.core.paths().plugins);
        let p = host
            .engines
            .iter()
            .find(|p| a["id"] == p.manifest.id)
            .ok_or("插件已卸载")?;
        let m = &p.manifest;
        let field = m
            .settings
            .iter()
            .find(|s| a["key"] == s.key && !s.key.starts_with('$'))
            .ok_or("插件设置不存在")?;
        let raw = a["value"].as_str().ok_or("缺少设置值")?;
        let value = field.parse_stored(raw).ok_or("值不符合插件设置要求")?;
        let normalized = PluginSetting::display_value(&value);
        let store = self.option_store();
        let cipher = nekodrop_win_platform::dpapi_cipher();
        let stored = store.load(&m.id, cipher.as_ref());
        if stored.get(&field.key) == Some(&normalized) {
            return Ok(Value::Null);
        }
        // Secrecy is declared by the installed manifest, not by the caller.
        store
            .save(
                &m.id,
                &field.key,
                &normalized,
                field.kind == "secret",
                cipher.as_ref(),
            )
            .map_err(err)?;
        let protocol = p.protocol_name();
        if self.core.status()["protocols"]
            .as_array()
            .is_some_and(|v| v.iter().any(|n| n == &protocol))
        {
            let args = json!({"protocol":protocol});
            self.core.protocol("protocol.stop", &args)?;
            self.core.protocol("protocol.start", &args)?;
        }
        Ok(Value::Null)
    }
}
