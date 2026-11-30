use crate::database::Database;
use crate::models::{
    JournalDraft, JournalEdit, JournalEntry, JournalKey, JournalPage, JournalQuery, StorageError,
};
use tauri::State;

#[tauri::command]
pub(crate) fn list_journal_entries(
    db: State<'_, Database>,
    query: JournalQuery,
) -> Result<JournalPage, StorageError> {
    db.with_store(|store| store.list(query))
}

#[tauri::command]
pub(crate) fn get_journal_entry(
    db: State<'_, Database>,
    key: JournalKey,
) -> Result<JournalEntry, StorageError> {
    db.with_store(|store| store.get(key))
}

#[tauri::command]
pub(crate) fn create_journal_entry(
    db: State<'_, Database>,
    request: JournalDraft,
) -> Result<JournalEntry, StorageError> {
    db.with_store(|store| store.create(request))
}

#[tauri::command]
pub(crate) fn update_journal_entry(
    db: State<'_, Database>,
    request: JournalEdit,
) -> Result<JournalEntry, StorageError> {
    db.with_store(|store| store.update(request))
}

#[tauri::command]
pub(crate) fn delete_journal_entry(
    db: State<'_, Database>,
    key: JournalKey,
) -> Result<(), StorageError> {
    db.with_store(|store| store.delete(key))
}
