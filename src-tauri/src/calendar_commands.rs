use crate::database::Database;
use crate::models::{CalendarDay, CalendarOverride, CalendarQuery, StorageError};
use tauri::State;

#[tauri::command]
pub(crate) fn get_calendar_days(
    db: State<'_, Database>,
    query: CalendarQuery,
) -> Result<Vec<CalendarDay>, StorageError> {
    db.with_store(|store| store.get_calendar_days(query))
}

#[tauri::command]
pub(crate) fn set_calendar_override(
    db: State<'_, Database>,
    request: CalendarOverride,
) -> Result<CalendarDay, StorageError> {
    db.with_store(|store| store.set_calendar_override(request))
}
