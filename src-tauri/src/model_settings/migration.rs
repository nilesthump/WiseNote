use super::base_url;
use crate::database::{Store, error};
use crate::models::StorageError;
use crate::preferences::SettingsFile;
use rusqlite::{Transaction, params};
use serde::Deserialize;

const LEGACY_FIELDS: [&str; 3] = ["base_url", "model", "api_key_dpapi"];

#[derive(Default, Deserialize)]
#[serde(default)]
pub(crate) struct LegacyModel {
    base_url: String,
    model: String,
    api_key_dpapi: Option<String>,
}

impl LegacyModel {
    pub(crate) fn read(doc: &toml::Table) -> Result<Option<Self>, StorageError> {
        let Some(section) = doc.get("llm") else {
            return Ok(None);
        };
        let invalid = || error("TOML", "模型设置格式无效");
        let table = section.as_table().ok_or_else(invalid)?;
        if !LEGACY_FIELDS.iter().any(|key| table.contains_key(*key)) {
            return Ok(None);
        }
        section.clone().try_into().map(Some).map_err(|_| invalid())
    }

    fn import_into(&self, tx: &Transaction<'_>) -> Result<(), StorageError> {
        let address = self.base_url.trim();
        let model = self.model.trim();
        if address.is_empty() && model.is_empty() && self.api_key_dpapi.is_none() {
            return Ok(());
        }
        // The old form saved each field independently. Preserve a partial draft so its
        // address can be completed without losing a previously saved credential.
        let prefix = if address.is_empty() {
            String::new()
        } else {
            base_url(address)?
        };
        tx.execute(
            "INSERT INTO api_key(base_url,model,api_key_dpapi,selected) VALUES (?1,?2,?3,1)",
            params![prefix, model, self.api_key_dpapi],
        )?;
        Ok(())
    }
}

impl Store {
    pub(crate) fn import_legacy_model(
        &mut self,
        legacy: Option<&LegacyModel>,
    ) -> Result<(), StorageError> {
        let tx = self.connection.transaction()?;
        let first = tx.execute(
            "INSERT INTO legacy_model_import(id) VALUES (1) ON CONFLICT DO NOTHING",
            [],
        )? != 0;
        if first && let Some(old) = legacy {
            old.import_into(&tx)?;
        }
        tx.commit()?;
        Ok(())
    }
}

impl SettingsFile {
    pub(crate) fn clear_legacy_model(&self) -> Result<(), StorageError> {
        self.update_document(|doc| {
            if let Some(section) = doc.get_mut("llm").and_then(toml::Value::as_table_mut) {
                for key in LEGACY_FIELDS {
                    section.remove(key);
                }
                if section.is_empty() {
                    doc.remove("llm");
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use std::{fs, path::Path};

    fn start(install: &Path, data: &Path) -> Result<(SettingsFile, Database), StorageError> {
        crate::startup::load(&install.join("wisenote.exe"), data.into(), "26.12.1")
    }

    #[test]
    fn startup_imports_passwordless_and_unreadable_rows_and_skips_empty_settings() {
        for (fields, expected_count, expected_failure) in [
            (
                "base_url = ' http://localhost:8080/chat/completions/ '",
                1,
                None,
            ),
            (
                "base_url = 'http://localhost:8080'\napi_key_dpapi = 'invalid!'",
                1,
                Some("DPAPI"),
            ),
            (
                "model = 'draft'\napi_key_dpapi = 'invalid!'",
                1,
                Some("settings"),
            ),
            ("base_url = ' '\nmodel = ''", 0, Some("settings")),
        ] {
            let install = tempfile::tempdir().unwrap();
            let data = tempfile::tempdir().unwrap();
            fs::write(
                install.path().join("settings.toml"),
                format!("[llm]\n{fields}\nextra = 3"),
            )
            .unwrap();
            let (file, db) = start(install.path(), data.path()).unwrap();
            assert_eq!(file.document().unwrap()["llm"].as_table().unwrap().len(), 1);
            assert_eq!(
                file.document().unwrap()["llm"]["extra"].as_integer(),
                Some(3)
            );
            db.with_store(|s| {
                assert_eq!(s.profiles()?.len(), expected_count);
                let config = s.model_config();
                if let Some(source) = expected_failure {
                    assert_eq!(config.err().unwrap().source, source);
                } else {
                    let config = config?;
                    assert_eq!(config.base_url, "http://localhost:8080");
                    assert!(config.api_key.is_empty());
                }
                Ok(())
            })
            .unwrap();
        }
    }

    #[test]
    fn restart_resumes_failed_toml_cleanup_without_reimporting_a_deleted_row() {
        let install = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let config = install.path().join("settings.toml");
        let mirror = install.path().join("settings.recovery.toml");
        let input = "[general]\nlanguage = 'fr'\ncountry = 'JP'\nzone = 'Asia/Tokyo'\n[[general.packs]]\nlocale = 'fr'\nname = 'Français'\n[general.packs.messages]\nlabel = 'valeur'\n[llm]\nbase_url = 'http://localhost:8080'\nmodel = ' first '";
        fs::write(&config, input).unwrap();
        fs::create_dir(&mirror).unwrap(); // Force the write after the SQLite commit to fail.
        let (_file, db) = start(install.path(), data.path()).unwrap();
        assert_eq!(db.with_store(|s| s.model_config()).unwrap().model, "first");
        drop(db);
        assert_eq!(fs::read_to_string(&config).unwrap(), input);
        fs::remove_dir(&mirror).unwrap();
        for _ in 0..2 {
            let (file, db) = start(install.path(), data.path()).unwrap();
            let doc = file.document().unwrap();
            assert!(!doc.contains_key("llm"));
            assert_eq!(
                doc["general"],
                input.parse::<toml::Table>().unwrap()["general"]
            );
            assert_eq!(fs::read(&mirror).unwrap(), fs::read(&config).unwrap());
            db.with_store(|s| {
                let rows = s.profiles()?;
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0].id, 1);
                assert!(rows[0].selected);
                assert_eq!(s.model_config()?.model, "first");
                Ok(())
            })
            .unwrap();
        }
        let (_file, db) = start(install.path(), data.path()).unwrap();
        db.with_store(|s| Ok(s.connection.execute("DELETE FROM api_key WHERE id=1", [])?))
            .unwrap();
        drop(db);
        fs::write(&config, input).unwrap();
        let (_file, db) = start(install.path(), data.path()).unwrap();
        assert!(db.with_store(|s| s.profiles()).unwrap().is_empty());
    }

    #[test]
    fn failed_profile_insert_keeps_both_the_legacy_toml_and_the_pending_import() {
        let install = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let config = install.path().join("settings.toml");
        let original = "[llm]\nbase_url = 'http://localhost:8080'";
        fs::write(&config, original).unwrap();
        let store = Store::open(&data.path().join("wisenote.sqlite3")).unwrap();
        store.connection.execute_batch(
            "CREATE TRIGGER interrupt_import BEFORE INSERT ON api_key BEGIN SELECT RAISE(ABORT, 'fixture'); END",
        ).unwrap();
        assert_eq!(
            start(install.path(), data.path()).err().unwrap().source,
            "SQLite"
        );
        assert_eq!(fs::read_to_string(&config).unwrap(), original);
        assert_eq!(
            store
                .connection
                .query_row("SELECT count(*) FROM legacy_model_import", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        store
            .connection
            .execute_batch("DROP TRIGGER interrupt_import")
            .unwrap();
        let (_file, db) = start(install.path(), data.path()).unwrap();
        assert_eq!(
            db.with_store(|s| s.model_config()).unwrap().base_url,
            "http://localhost:8080"
        );
    }

    #[cfg(windows)]
    #[test]
    fn legacy_dpapi_ciphertext_and_selection_survive_a_directory_switch_and_restart() {
        use super::super::dpapi::{Operation, transform};
        use base64::prelude::*;
        let install = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        let secret = "synthetic-migration-fixture";
        let blob =
            BASE64_STANDARD.encode(transform(secret.as_bytes(), Operation::Protect).unwrap());
        fs::write(
            install.path().join("settings.toml"),
            format!("[llm]\nbase_url = 'http://localhost:8080'\napi_key_dpapi = '{blob}'"),
        )
        .unwrap();
        let (file, db) = start(install.path(), data.path()).unwrap();
        db.switch_directory(target.path(), |path| file.set_directory(path))
            .unwrap();
        drop(db);
        let (_file, reopened) = start(install.path(), data.path()).unwrap();
        assert_eq!(
            reopened.directory(),
            dunce::canonicalize(target.path()).unwrap()
        );
        reopened
            .with_store(|s| {
                assert!(s.model_config()?.api_key == secret);
                Ok(())
            })
            .unwrap();
        for dir in [data.path(), target.path()] {
            let store = Store::open(&dir.join("wisenote.sqlite3")).unwrap();
            assert!(
                store
                    .connection
                    .query_row(
                        "SELECT api_key_dpapi FROM api_key WHERE id=1 AND selected=1",
                        [],
                        |r| r.get::<_, String>(0)
                    )
                    .unwrap()
                    == blob
            );
        }
    }
}
