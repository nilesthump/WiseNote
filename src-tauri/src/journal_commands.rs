use crate::journal::JournalStore;
use crate::models::{
    JournalDraft, JournalEdit, JournalEntry, JournalError, JournalKey, JournalPage, JournalQuery,
};
use std::{fs, path::PathBuf, sync::Mutex};
use tauri::State;

pub(crate) struct JournalDatabase {
    directory: PathBuf,
    store: Mutex<Option<JournalStore>>,
}

impl JournalDatabase {
    pub(crate) fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            store: Mutex::new(None),
        }
    }

    fn open(&self) -> Result<JournalStore, JournalError> {
        fs::create_dir_all(&self.directory).map_err(|cause| JournalError {
            source: "filesystem".into(),
            message: format!("创建日志数据目录失败：{cause}"),
        })?;
        JournalStore::open(&self.directory.join("wisenote.sqlite3"))
    }

    fn with_store<T>(
        &self,
        operation: impl FnOnce(&mut JournalStore) -> Result<T, JournalError>,
    ) -> Result<T, JournalError> {
        let mut guard = self.store.lock().expect("journal store lock poisoned");
        let store = match guard.as_mut() {
            Some(store) => store,
            None => guard.insert(self.open()?),
        };
        operation(store)
    }

    pub(crate) fn initialize(&self) -> Result<(), JournalError> {
        self.with_store(|_| Ok(()))
    }
}

#[tauri::command]
pub(crate) fn list_journal_entries(
    db: State<'_, JournalDatabase>,
    query: JournalQuery,
) -> Result<JournalPage, JournalError> {
    db.with_store(|store| store.list(query))
}

#[tauri::command]
pub(crate) fn get_journal_entry(
    db: State<'_, JournalDatabase>,
    key: JournalKey,
) -> Result<JournalEntry, JournalError> {
    db.with_store(|store| store.get(key))
}

#[tauri::command]
pub(crate) fn create_journal_entry(
    db: State<'_, JournalDatabase>,
    request: JournalDraft,
) -> Result<JournalEntry, JournalError> {
    db.with_store(|store| store.create(request))
}

#[tauri::command]
pub(crate) fn update_journal_entry(
    db: State<'_, JournalDatabase>,
    request: JournalEdit,
) -> Result<JournalEntry, JournalError> {
    db.with_store(|store| store.update(request))
}

#[tauri::command]
pub(crate) fn delete_journal_entry(
    db: State<'_, JournalDatabase>,
    key: JournalKey,
) -> Result<(), JournalError> {
    db.with_store(|store| store.delete(key))
}
