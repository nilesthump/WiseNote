mod dpapi;

use crate::database::error;
use crate::models::{ModelSettingUpdate, ModelSettings, StorageError};
use crate::preferences::SettingsFile;
use base64::prelude::*;
use serde::Deserialize;
use tauri::State;

#[derive(Default, Deserialize)]
#[serde(default)]
struct StoredModel {
    base_url: String,
    model: String,
    api_key_dpapi: Option<String>,
}

impl StoredModel {
    fn read(doc: &toml::Table) -> Result<Self, StorageError> {
        doc.get("llm").map_or_else(
            || Ok(Self::default()),
            |value| {
                value
                    .clone()
                    .try_into()
                    .map_err(|_| error("TOML", "模型设置格式无效"))
            },
        )
    }

    fn read_with_prefix(doc: &toml::Table) -> Result<Self, StorageError> {
        let mut stored = Self::read(doc)?;
        stored.base_url = base_url(&stored.base_url)?;
        Ok(stored)
    }

    fn decrypted_key(&self) -> Result<Option<String>, StorageError> {
        let Some(blob) = &self.api_key_dpapi else {
            return Ok(None);
        };
        let invalid = || error("DPAPI", "无法读取已保存的密钥，请重新填写");
        let bytes = BASE64_STANDARD.decode(blob).map_err(|_| invalid())?;
        let plaintext = dpapi::transform(&bytes, dpapi::Operation::Unprotect)?;
        String::from_utf8(plaintext)
            .map(Some)
            .map_err(|_| invalid())
    }

    fn view(self) -> ModelSettings {
        let key_status = match self.decrypted_key() {
            Ok(None) => "missing",
            Ok(Some(_)) => "ready",
            Err(_) => "unreadable",
        };
        ModelSettings {
            base_url: self.base_url,
            model: self.model,
            key_status: key_status.into(),
        }
    }
}

pub(crate) fn validate_section(doc: &toml::Table) -> Result<(), StorageError> {
    StoredModel::read(doc).map(|_| ())
}

pub(crate) struct ModelConfig {
    pub(crate) base_url: String,
    pub(crate) model: String,
    pub(crate) api_key: String,
}

fn base_url(value: &str) -> Result<String, StorageError> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(String::new());
    }
    let invalid = || {
        error(
            "settings",
            "请输入 HTTP 或 HTTPS 地址，移除凭据、查询参数及片段",
        )
    };
    let url = tauri::Url::parse(value).map_err(|_| invalid())?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid());
    }
    let mut prefix = url.path().trim_end_matches('/');
    while let Some(parent) = prefix.strip_suffix("/chat/completions") {
        prefix = parent.trim_end_matches('/');
    }
    Ok(format!("{}{prefix}", url.origin().ascii_serialization()))
}

impl SettingsFile {
    pub(crate) fn model_config(&self) -> Result<ModelConfig, StorageError> {
        let stored = StoredModel::read_with_prefix(&self.document()?)?;
        if stored.base_url.is_empty() {
            return Err(error("settings", "请先填写模型地址"));
        }
        Ok(ModelConfig {
            api_key: stored.decrypted_key()?.unwrap_or_default(),
            base_url: stored.base_url,
            model: stored.model.trim().into(),
        })
    }

    fn write_model_field(&self, update: ModelSettingUpdate) -> Result<ModelSettings, StorageError> {
        self.update_document(|doc| {
            let settings = doc
                .entry("llm")
                .or_insert_with(|| toml::Table::new().into())
                .as_table_mut()
                .ok_or_else(|| error("TOML", "模型设置格式无效"))?;
            let value = update.value;
            match update.field.as_str() {
                "baseUrl" => {
                    settings.insert("base_url".into(), value.into());
                }
                "model" => {
                    settings.insert("model".into(), value.trim().into());
                }
                "apiKey" if value.is_empty() => {
                    settings.remove("api_key_dpapi");
                }
                "apiKey" => {
                    if !value.bytes().all(|byte| byte.is_ascii_graphic()) {
                        return Err(error(
                            "settings",
                            "密钥不能包含空白、控制字符或非 ASCII 字符",
                        ));
                    }
                    let blob = dpapi::transform(value.as_bytes(), dpapi::Operation::Protect)?;
                    settings.insert("api_key_dpapi".into(), BASE64_STANDARD.encode(blob).into());
                }
                _ => return Err(error("settings", "未知的模型设置字段")),
            }
            let model = StoredModel::read_with_prefix(doc)?;
            if update.field == "baseUrl" {
                doc["llm"]["base_url"] = model.base_url.clone().into();
            }
            Ok(model.view())
        })
    }
}

#[tauri::command]
pub(crate) fn get_model_settings(
    file: State<'_, SettingsFile>,
) -> Result<ModelSettings, StorageError> {
    Ok(StoredModel::read_with_prefix(&file.document()?)?.view())
}

#[tauri::command]
pub(crate) fn set_model_setting(
    file: State<'_, SettingsFile>,
    request: ModelSettingUpdate,
) -> Result<ModelSettings, StorageError> {
    file.write_model_field(request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn field(name: &str, value: &str) -> ModelSettingUpdate {
        ModelSettingUpdate {
            field: name.into(),
            value: value.into(),
        }
    }

    #[test]
    fn settings_preserve_existing_sections_and_reject_invalid_changes_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let file = SettingsFile(dir.path().into());
        let path = dir.path().join("settings.toml");
        fs::write(&path, "[general]\nlanguage = 'en'\n[llm]\nfuture = true\n").unwrap();
        let view = file
            .write_model_field(field("baseUrl", "  https://example.com/compat/v1/  "))
            .unwrap();
        assert_eq!(view.base_url, "https://example.com/compat/v1");
        assert_eq!(view.key_status, "missing");
        file.write_model_field(field("model", "  selected  "))
            .unwrap();
        let config = file.model_config().unwrap();
        assert_eq!(config.model, "selected");
        assert!(config.api_key.is_empty());
        let doc = file.document().unwrap();
        assert_eq!(doc["general"]["language"].as_str(), Some("en"));
        assert_eq!(doc["llm"]["future"].as_bool(), Some(true));
        let before = fs::read(&path).unwrap();
        for invalid in [
            "ftp://example.com/v1",
            "example.com/v1",
            "https://example.com/v1?key=sample",
            "https://user:password@example.com/v1",
            "https://example.com/v1#fragment",
        ] {
            assert!(file.write_model_field(field("baseUrl", invalid)).is_err());
        }
        assert!(file.write_model_field(field("apiKey", " ")).is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn endpoint_prefix_preserves_authority_and_matches_only_complete_path_segments() {
        for (input, expected) in [
            ("https://chat/completions/", "https://chat/completions"),
            ("http://[::1]:8080/", "http://[::1]:8080"),
            (
                "https://host/proxy%2Fv1/chat/completions/",
                "https://host/proxy%2Fv1",
            ),
            (
                "https://host/chat/completions-beta/",
                "https://host/chat/completions-beta",
            ),
            (
                "https://host/chat/completions/v1",
                "https://host/chat/completions/v1",
            ),
            (
                "https://host/chat/completions/chat/completions",
                "https://host",
            ),
        ] {
            assert_eq!(base_url(input).unwrap(), expected);
            assert_eq!(base_url(expected).unwrap(), expected);
        }
    }

    #[cfg(windows)]
    #[test]
    fn dpapi_key_round_trips_only_through_rust_and_recovers_after_corruption() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("settings.toml"), "").unwrap();
        let file = SettingsFile(dir.path().into());
        file.write_model_field(field("baseUrl", "http://localhost:8080/v1"))
            .unwrap();
        let dummy = "wisenote-test-only-secret";
        let saved = file.write_model_field(field("apiKey", dummy)).unwrap();
        assert_eq!(saved.key_status, "ready");
        let path = dir.path().join("settings.toml");
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains(dummy));
        let blob = file.document().unwrap()["llm"]["api_key_dpapi"]
            .as_str()
            .unwrap()
            .to_owned();
        file.write_model_field(field("model", "alpha")).unwrap();
        let reopened = SettingsFile(dir.path().into());
        assert_eq!(reopened.model_config().unwrap().api_key, dummy);
        assert_eq!(
            reopened.document().unwrap()["llm"]["api_key_dpapi"].as_str(),
            Some(blob.as_str())
        );
        for corrupt in ["not-base64!", "ZGFtYWdlZA=="] {
            fs::write(&path, text.replace(&blob, corrupt)).unwrap();
            let view = reopened
                .write_model_field(field("model", "new-model"))
                .unwrap();
            assert_eq!(view.key_status, "unreadable");
            assert_eq!(view.model, "new-model");
            assert_eq!(reopened.model_config().err().unwrap().source, "DPAPI");
            let restored = reopened
                .write_model_field(field("apiKey", "replacement-key"))
                .unwrap();
            assert_eq!(restored.key_status, "ready");
            assert_eq!(reopened.model_config().unwrap().api_key, "replacement-key");
        }
        let cleared = reopened.write_model_field(field("apiKey", "")).unwrap();
        assert_eq!(cleared.key_status, "missing");
        assert!(!fs::read_to_string(path).unwrap().contains("api_key_dpapi"));
    }
}
