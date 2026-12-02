use crate::database::error;
use crate::models::{LanguagePack, Preferences, StorageError};
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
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
    fn path(&self) -> PathBuf {
        self.0.join("settings.toml")
    }

    fn stage(&self, bytes: &[u8]) -> std::io::Result<tempfile::NamedTempFile> {
        let mut tmp = tempfile::NamedTempFile::new_in(&self.0)?;
        tmp.write_all(bytes)?;
        tmp.as_file().sync_all()?;
        Ok(tmp)
    }

    pub(crate) fn reconcile_recovery_copy(&self) -> std::io::Result<()> {
        let active = fs::read(self.path())?;
        let mirror = self.0.join("settings.recovery.toml");
        if fs::read(&mirror).is_ok_and(|copy| copy == active) {
            return Ok(());
        }
        self.stage(&active)?.persist(mirror)?;
        Ok(())
    }

    pub(crate) fn read_if_present(&self) -> Result<Option<toml::Table>, StorageError> {
        let path = self.path();
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(error("filesystem", format!("{}：{e}", path.display()))),
        };
        text.parse().map(Some).map_err(|e: toml::de::Error| {
            let line = e
                .span()
                .map(|span| {
                    text.as_bytes()[..span.start.min(text.len())]
                        .iter()
                        .filter(|&&b| b == b'\n')
                        .count()
                        + 1
                })
                .unwrap_or(1);
            error(
                "TOML",
                format!("{} 第 {line} 行：{}", path.display(), e.message()),
            )
        })
    }

    pub(crate) fn document(&self) -> Result<toml::Table, StorageError> {
        self.read_if_present()?.ok_or_else(|| {
            error(
                "filesystem",
                format!("配置文件缺失：{}", self.path().display()),
            )
        })
    }

    fn general(doc: &toml::Table) -> Result<Preferences, StorageError> {
        let prefs = doc.get("general").map_or_else(
            || Ok(Preferences::default()),
            |v| {
                v.clone()
                    .try_into()
                    .map_err(|_| error("TOML", "常规设置格式无效"))
            },
        )?;
        if country_for_zone(&prefs.zone)? != prefs.country || !has_language(&prefs, &prefs.language)
        {
            return Err(error("TOML", "常规设置格式无效"));
        }
        Ok(prefs)
    }

    pub(crate) fn configured_directory(doc: &toml::Table) -> Result<Option<PathBuf>, StorageError> {
        Self::general(doc)?;
        crate::model_settings::validate_section(doc)?;
        doc.get("data_directory")
            .map(|value| {
                value
                    .as_str()
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
                    .ok_or_else(|| error("TOML", "data_directory 必须为绝对目录路径"))
            })
            .transpose()
    }

    pub(crate) fn set_directory(&self, path: &Path) -> Result<(), StorageError> {
        self.update_document(|doc| {
            let path = path
                .to_str()
                .ok_or_else(|| error("filesystem", "无法将数据目录保存为 UTF-8 路径"))?;
            doc.insert("data_directory".into(), path.into());
            Ok(())
        })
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
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.0.join("settings.lock"))
            .map_err(io)?;
        lock.lock().map_err(io)?;
        let original = self.document()?;
        let mut doc = original.clone();
        let result = change(&mut doc)?;
        let content = toml::to_string(&doc).map_err(|e| error("TOML", e.to_string()))?;
        // Prepare both replacements and the rollback copy before publishing either.
        let previous = toml::to_string(&original).map_err(|e| error("TOML", e.to_string()))?;
        let rollback = self.stage(previous.as_bytes()).map_err(io)?;
        let active = self.stage(content.as_bytes()).map_err(io)?;
        let mirror = self.0.join("settings.recovery.toml");
        self.stage(content.as_bytes())
            .map_err(io)?
            .persist(&mirror)
            .map_err(|e| io(e.error))?;
        if let Err(e) = active.persist(self.path()) {
            rollback.persist(&mirror).map_err(|restore| {
                error(
                    "filesystem",
                    format!(
                        "保存配置失败：{}；恢复配置副本失败：{}",
                        e.error, restore.error
                    ),
                )
            })?;
            return Err(io(e.error));
        }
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
    SettingsFile::general(&file.document()?)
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
