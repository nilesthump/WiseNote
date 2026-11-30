use crate::database::error;
use crate::models::{LanguagePack, Preferences, StorageError};
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use tauri::State;

impl Default for Preferences {
    fn default() -> Self {
        Self {
            country: "CN".into(),
            zone: "Asia/Shanghai".into(),
            language: "zh-CN".into(),
            packs: vec![],
        }
    }
}

pub(crate) struct SettingsFile(pub(crate) PathBuf);

impl SettingsFile {
    pub(crate) fn document(&self) -> Result<toml::Table, StorageError> {
        match fs::read_to_string(self.0.join("settings.toml")) {
            Ok(text) => text.parse().map_err(|_| error("TOML", "设置文件格式无效")),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(toml::Table::new()),
            Err(e) => Err(error("filesystem", e.to_string())),
        }
    }

    fn general(doc: &toml::Table) -> Result<Preferences, StorageError> {
        doc.get("general").map_or_else(
            || Ok(Preferences::default()),
            |v| {
                v.clone()
                    .try_into()
                    .map_err(|_| error("TOML", "常规设置格式无效"))
            },
        )
    }

    fn update(
        &self,
        change: impl FnOnce(&mut Preferences) -> Result<(), StorageError>,
    ) -> Result<Preferences, StorageError> {
        self.update_document(|doc| {
            let mut prefs = Self::general(doc)?;
            change(&mut prefs)?;
            doc.insert(
                "general".into(),
                toml::Value::try_from(&prefs).map_err(|e| error("TOML", e.to_string()))?,
            );
            Ok(prefs)
        })
    }

    pub(crate) fn update_document<T>(
        &self,
        change: impl FnOnce(&mut toml::Table) -> Result<T, StorageError>,
    ) -> Result<T, StorageError> {
        let io = |e: std::io::Error| error("filesystem", e.to_string());
        fs::create_dir_all(&self.0).map_err(io)?;
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.0.join("settings.lock"))
            .map_err(io)?;
        lock.lock().map_err(io)?;
        let mut doc = self.document()?;
        let result = change(&mut doc)?;
        let content = toml::to_string(&doc).map_err(|e| error("TOML", e.to_string()))?;
        let mut tmp = tempfile::NamedTempFile::new_in(&self.0).map_err(io)?;
        tmp.write_all(content.as_bytes()).map_err(io)?;
        tmp.as_file().sync_all().map_err(io)?;
        tmp.persist(self.0.join("settings.toml"))
            .map_err(|e| io(e.error))?;
        Ok(result)
    }
}

fn country_for_zone(zone: &str) -> Result<&'static str, StorageError> {
    match zone {
        "Asia/Shanghai" => Ok("CN"),
        "Asia/Tokyo" => Ok("JP"),
        "America/New_York"
        | "America/Chicago"
        | "America/Denver"
        | "America/Phoenix"
        | "America/Los_Angeles"
        | "America/Anchorage"
        | "Pacific/Honolulu" => Ok("US"),
        _ => Err(error("settings", "不支持该工作地区")),
    }
}

fn has_language(prefs: &Preferences, locale: &str) -> bool {
    matches!(locale, "zh-CN" | "en") || prefs.packs.iter().any(|p| p.locale == locale)
}

fn install(prefs: &mut Preferences, pack: LanguagePack) -> Result<(), StorageError> {
    if pack.locale.parse::<icu_locale_core::Locale>().is_err()
        || pack.name.trim().is_empty()
        || pack.messages.is_empty()
        || pack
            .messages
            .iter()
            .any(|(k, v)| k.trim().is_empty() || v.trim().is_empty())
    {
        return Err(error("language pack", "语言包需要语言标识、名称和非空译文"));
    }
    if ["zh-CN", "en"]
        .iter()
        .any(|code| pack.locale.eq_ignore_ascii_case(code))
    {
        return Err(error("language pack", "内置语言不能被覆盖"));
    }
    if let Some(current) = prefs
        .packs
        .iter_mut()
        .find(|p| p.locale.eq_ignore_ascii_case(&pack.locale))
    {
        if prefs.language == current.locale {
            prefs.language.clone_from(&pack.locale);
        }
        *current = pack;
    } else {
        prefs.packs.push(pack);
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn get_preferences(file: State<SettingsFile>) -> Result<Preferences, StorageError> {
    let prefs = SettingsFile::general(&file.document()?)?;
    if country_for_zone(&prefs.zone)? != prefs.country || !has_language(&prefs, &prefs.language) {
        return Err(error("TOML", "常规设置格式无效"));
    }
    Ok(prefs)
}

#[tauri::command]
pub(crate) fn set_region(
    file: State<SettingsFile>,
    zone: String,
) -> Result<Preferences, StorageError> {
    file.update(|prefs| {
        prefs.country = country_for_zone(&zone)?.into();
        prefs.zone = zone;
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn set_language(
    file: State<SettingsFile>,
    locale: String,
) -> Result<Preferences, StorageError> {
    file.update(|prefs| {
        if !has_language(prefs, &locale) {
            return Err(error("settings", "找不到该语言包"));
        }
        prefs.language = locale;
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn import_language_pack(
    file: State<SettingsFile>,
    pack: LanguagePack,
) -> Result<Preferences, StorageError> {
    file.update(|prefs| install(prefs, pack))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn pack(locale: &str) -> LanguagePack {
        LanguagePack {
            locale: locale.into(),
            name: "Français".into(),
            messages: HashMap::from([("设置".into(), "Paramètres".into())]),
        }
    }

    #[test]
    fn imported_packs_round_trip_and_failed_import_keeps_existing_settings() {
        let dir = tempfile::tempdir().unwrap();
        let file = SettingsFile(dir.path().into());
        let path = dir.path().join("settings.toml");
        fs::write(&path, "[other]\nvalue = 1\n").unwrap();
        file.update(|p| install(p, pack("fr"))).unwrap();
        file.update(|p| {
            p.language = "fr".into();
            Ok(())
        })
        .unwrap();
        let saved = fs::read(&path).unwrap();
        for invalid in ["en", "ZH-cn", "../fr", "en-u"] {
            assert!(file.update(|p| install(p, pack(invalid))).is_err());
            assert_eq!(fs::read(&path).unwrap(), saved);
        }
        let doc = SettingsFile(dir.path().into()).document().unwrap();
        assert_eq!(doc["other"]["value"].as_integer(), Some(1));
        let prefs = SettingsFile::general(&doc).unwrap();
        assert_eq!(prefs.language, "fr");
        assert_eq!(prefs.packs[0].messages["设置"], "Paramètres");
    }

    #[test]
    fn unreadable_config_is_preserved() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        fs::write(&path, "[").unwrap();
        assert!(SettingsFile(dir.path().into()).update(|_| Ok(())).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "[");
    }
}
