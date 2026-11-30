use crate::database::Database;
use crate::models::{
    ScheduleCancellation, ScheduleDraft, ScheduleEdit, ScheduleEntry, SchedulePage, ScheduleQuery,
    ScheduleRange, StorageError,
};
use tauri::State;

#[tauri::command]
pub(crate) fn create_schedule(
    db: State<'_, Database>,
    request: ScheduleDraft,
) -> Result<ScheduleEntry, StorageError> {
    db.with_store(|store| store.create_schedule(request))
}

#[tauri::command]
pub(crate) fn update_schedule(
    db: State<'_, Database>,
    request: ScheduleEdit,
) -> Result<ScheduleEntry, StorageError> {
    db.with_store(|store| store.update_schedule(request))
}

#[tauri::command]
pub(crate) fn set_schedule_cancelled(
    db: State<'_, Database>,
    request: ScheduleCancellation,
) -> Result<ScheduleEntry, StorageError> {
    db.with_store(|store| store.set_schedule_cancelled(request))
}

#[tauri::command]
pub(crate) fn get_schedule(
    db: State<'_, Database>,
    id: i64,
) -> Result<ScheduleEntry, StorageError> {
    db.with_store(|store| store.get_schedule(id))
}

#[tauri::command]
pub(crate) fn list_schedules(
    db: State<'_, Database>,
    query: ScheduleQuery,
) -> Result<SchedulePage, StorageError> {
    db.with_store(|store| store.list_schedules(query))
}

#[tauri::command]
pub(crate) fn calendar_schedules(
    db: State<'_, Database>,
    range: ScheduleRange,
) -> Result<Vec<ScheduleEntry>, StorageError> {
    db.with_store(|store| store.calendar_schedules(range))
}
