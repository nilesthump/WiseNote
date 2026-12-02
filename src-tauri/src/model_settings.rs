mod dpapi;
pub(crate) mod migration;

use crate::database::{Database, Store, error};
use crate::models::{ModelProfile, ModelProfileUpdate, NewModelProfile, StorageError};
use base64::prelude::*;
use rusqlite::{OptionalExtension, Row, params};
use tauri::State;

pub(crate) struct ModelConfig {
    pub(crate) base_url: String,
    pub(crate) model: String,
    pub(crate) api_key: String,
}

fn base_url(value: &str) -> Result<String, StorageError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(error("settings", "请先填写模型地址"));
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

fn encrypt_key(key: &str) -> Result<Option<String>, StorageError> {
    if key.is_empty() {
        return Ok(None);
    }
    if !key.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(error(
            "settings",
            "密钥不能包含空白、控制字符或非 ASCII 字符",
        ));
    }
    let cipher = dpapi::transform(key.as_bytes(), dpapi::Operation::Protect)?;
    Ok(Some(BASE64_STANDARD.encode(cipher)))
}

fn decrypt_key(blob: &str) -> Result<String, StorageError> {
    let invalid = || error("DPAPI", "无法读取已保存的密钥，请新增替代配置");
    let bytes = BASE64_STANDARD.decode(blob).map_err(|_| invalid())?;
    let plaintext = dpapi::transform(&bytes, dpapi::Operation::Unprotect).map_err(|_| invalid())?;
    String::from_utf8(plaintext).map_err(|_| invalid())
}

fn masked_prefix(key: &str) -> String {
    // Keep short keys fully hidden. For longer keys reveal at most seven characters.
    if key.chars().nth(14).is_none() {
        return "••••".into();
    }
    format!("{}...", key.chars().take(7).collect::<String>())
}

struct ProfileRow {
    id: i64,
    name: String,
    base_url: String,
    model: String,
    cipher: Option<String>,
    selected: bool,
}

impl ProfileRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            name: row.get(1)?,
            base_url: row.get(2)?,
            model: row.get(3)?,
            cipher: row.get(4)?,
            selected: row.get(5)?,
        })
    }

    fn summary(self) -> Result<ModelProfile, StorageError> {
        // A legacy profile could contain a key or model before an endpoint was entered.
        let prefix = if self.base_url.is_empty() {
            String::new()
        } else {
            base_url(&self.base_url)?
        };
        let key = self.cipher.as_deref().map(decrypt_key).transpose();
        let key_status = match &key {
            Ok(Some(_)) => "ready",
            Ok(None) => "missing",
            Err(_) => "unreadable",
        };
        let display_name = if self.name.is_empty() {
            match key {
                Ok(Some(key)) => masked_prefix(&key),
                Ok(None) if prefix.is_empty() => self.model.clone(),
                Ok(None) => prefix.clone(),
                Err(_) => "••••".into(),
            }
        } else {
            self.name.clone()
        };
        Ok(ModelProfile {
            id: self.id,
            name: self.name,
            display_name,
            base_url: prefix,
            model: self.model,
            key_status: key_status.into(),
            selected: self.selected,
        })
    }
}

fn require_profile(rows: usize) -> Result<(), StorageError> {
    if rows == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows.into());
    }
    Ok(())
}

impl Store {
    pub(crate) fn model_config(&self) -> Result<ModelConfig, StorageError> {
        let mut stmt = self
            .connection
            .prepare("SELECT base_url, model, api_key_dpapi FROM api_key WHERE selected = 1")?;
        let (url, model, cipher): (String, String, Option<String>) = stmt
            .query_row([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .optional()?
            .ok_or_else(|| error("settings", "请先选择或新增模型配置"))?;
        Ok(ModelConfig {
            base_url: base_url(&url)?,
            model,
            api_key: cipher
                .as_deref()
                .map(decrypt_key)
                .transpose()?
                .unwrap_or_default(),
        })
    }

    pub(crate) fn profiles(&self) -> Result<Vec<ModelProfile>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT id, name, base_url, model, api_key_dpapi, selected FROM api_key ORDER BY id",
        )?;
        stmt.query_map([], ProfileRow::read)?
            .map(|row| row?.summary())
            .collect()
    }

    fn create_profile(&self, profile: NewModelProfile) -> Result<(), StorageError> {
        let prefix = base_url(&profile.base_url)?;
        let cipher = encrypt_key(&profile.api_key)?;
        self.connection.execute(
            "INSERT INTO api_key(name, base_url, model, api_key_dpapi) VALUES (?1, ?2, ?3, ?4)",
            params![profile.name.trim(), prefix, profile.model.trim(), cipher],
        )?;
        Ok(())
    }

    fn update_profile(&self, profile: ModelProfileUpdate) -> Result<(), StorageError> {
        let prefix = base_url(&profile.base_url)?;
        require_profile(self.connection.execute(
            "UPDATE api_key SET name = ?1, base_url = ?2, model = ?3 WHERE id = ?4",
            params![
                profile.name.trim(),
                prefix,
                profile.model.trim(),
                profile.id
            ],
        )?)
    }

    fn select_profile(&mut self, id: i64) -> Result<(), StorageError> {
        let tx = self.connection.transaction()?;
        tx.execute("UPDATE api_key SET selected = 0 WHERE selected = 1", [])?;
        require_profile(tx.execute("UPDATE api_key SET selected = 1 WHERE id = ?1", [id])?)?;
        tx.commit()?;
        Ok(())
    }

    fn delete_profile(&self, id: i64) -> Result<(), StorageError> {
        require_profile(
            self.connection
                .execute("DELETE FROM api_key WHERE id = ?1", [id])?,
        )
    }
}

#[tauri::command]
pub(crate) fn list_model_profiles(
    db: State<'_, Database>,
) -> Result<Vec<ModelProfile>, StorageError> {
    db.with_store(|store| store.profiles())
}

#[tauri::command]
pub(crate) fn create_model_profile(
    db: State<'_, Database>,
    request: NewModelProfile,
) -> Result<(), StorageError> {
    db.with_store(|store| store.create_profile(request))
}

#[tauri::command]
pub(crate) fn update_model_profile(
    db: State<'_, Database>,
    request: ModelProfileUpdate,
) -> Result<(), StorageError> {
    db.with_store(|store| store.update_profile(request))
}

#[tauri::command]
pub(crate) fn select_model_profile(db: State<'_, Database>, id: i64) -> Result<(), StorageError> {
    db.with_store(|store| store.select_profile(id))
}

#[tauri::command]
pub(crate) fn delete_model_profile(db: State<'_, Database>, id: i64) -> Result<(), StorageError> {
    db.with_store(|store| store.delete_profile(id))
}

#[cfg(test)]
mod tests;
