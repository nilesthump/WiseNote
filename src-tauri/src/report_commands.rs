use crate::database::{Database, error};
use crate::llm::LlmTransport;
use crate::llm_commands::check_period;
use crate::models::{ReportKey, ReportSnapshot, ReportStatus, StorageError};
use crate::preferences::{SettingsFile, get_preferences};
use crate::report_jobs::{Jobs, Period};
use chrono::NaiveDate;
use std::time::SystemTime;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

pub(crate) type ReportJobs = Jobs<i64>;

impl ReportKey {
    fn period(&self) -> Period {
        (self.kind.clone(), self.period_start.clone())
    }
}

async fn make_report<R: Runtime>(
    app: AppHandle<R>,
    key: ReportKey,
    start: NaiveDate,
) -> Result<i64, StorageError> {
    let file = app.state::<SettingsFile>();
    let prefs = get_preferences(file)?;
    let db = app.state::<Database>();
    let (mut materials, config) = db.with_store(|store| {
        let materials = store.report_materials(&key, start, &prefs, SystemTime::now())?;
        Ok((materials, store.model_config()?))
    })?;
    let html = app
        .state::<LlmTransport>()
        .completion(
            key.period(),
            config,
            prefs.language,
            std::mem::take(&mut materials.material),
        )
        .await?;
    db.with_store(|store| store.save_report(&key, &materials, &html))
}

#[tauri::command]
pub(crate) async fn generate_report<R: Runtime>(
    app: AppHandle<R>,
    jobs: State<'_, ReportJobs>,
    key: ReportKey,
) -> Result<i64, StorageError> {
    let start = check_period(&key.kind, &key.period_start)?;
    let work = make_report(app.clone(), key.clone(), start);
    jobs.run(key.period(), work, move || {
        // Reading the state again on mount covers a window missing this notification.
        let _ = app.emit("report-state", &key);
    })
    .await
}

#[tauri::command]
pub(crate) fn get_report_status(
    db: State<Database>,
    jobs: State<ReportJobs>,
    key: ReportKey,
) -> Result<ReportStatus, StorageError> {
    check_period(&key.kind, &key.period_start)?;
    let running = jobs.running(&key.period());
    let revision = db
        .with_store(|store| store.report_revision(&key))?
        .unwrap_or(0);
    Ok(ReportStatus { running, revision })
}

#[tauri::command]
pub(crate) fn get_report(
    db: State<Database>,
    key: ReportKey,
) -> Result<ReportSnapshot, StorageError> {
    check_period(&key.kind, &key.period_start)?;
    db.with_store(|store| store.read_report(&key))?
        .ok_or_else(|| error("报告", "该周期尚无已生成的报告"))
}
