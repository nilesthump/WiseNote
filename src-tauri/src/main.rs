#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod calendar;
mod calendar_commands;
mod database;
mod folder_picker;
mod journal;
mod journal_commands;
mod llm;
mod llm_commands;
mod model_settings;
mod models;
mod preferences;
mod report_commands;
#[cfg(test)]
mod report_ipc_tests;
mod report_jobs;
mod report_materials;
mod report_store;
mod schedule;
mod schedule_commands;
mod startup;
#[cfg(test)]
mod test_endpoint;

use database::Database;
use models::AppInfo;
use tauri::Manager;

#[tauri::command]
fn get_data_directory(db: tauri::State<Database>) -> models::DataDirectory {
    models::DataDirectory {
        path: db.directory().display().to_string(),
    }
}

#[tauri::command]
async fn set_data_directory<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    path: String,
) -> Result<models::DataDirectory, models::StorageError> {
    tauri::async_runtime::spawn_blocking(move || {
        let db = app.state::<Database>();
        let file = app.state::<preferences::SettingsFile>();
        let directory =
            db.switch_directory(std::path::Path::new(&path), |dir| file.set_directory(dir))?;
        Ok(models::DataDirectory {
            path: directory.display().to_string(),
        })
    })
    .await
    .map_err(|e| database::error("filesystem", e.to_string()))?
}

#[tauri::command]
fn get_app_info<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> AppInfo {
    let package = app.package_info();
    AppInfo {
        name: package.name.clone(),
        version: package.version.to_string(),
    }
}

fn commands<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        get_app_info,
        get_data_directory,
        set_data_directory,
        folder_picker::pick_data_directory,
        model_settings::list_model_profiles,
        model_settings::create_model_profile,
        model_settings::update_model_profile,
        model_settings::select_model_profile,
        model_settings::delete_model_profile,
        llm_commands::request_model_html,
        report_commands::generate_report,
        report_commands::get_report,
        report_commands::get_report_status,
        preferences::get_preferences,
        preferences::set_region,
        preferences::set_language,
        preferences::import_language_pack,
        calendar_commands::get_calendar_days,
        calendar_commands::set_calendar_override,
        journal_commands::list_journal_entries,
        journal_commands::get_journal_entry,
        journal_commands::create_journal_entry,
        journal_commands::update_journal_entry,
        journal_commands::delete_journal_entry,
        schedule_commands::get_schedule,
        schedule_commands::create_schedule,
        schedule_commands::update_schedule,
        schedule_commands::set_schedule_cancelled,
        schedule_commands::list_schedules,
        schedule_commands::calendar_schedules
    ])
}

fn main() {
    commands(tauri::Builder::default())
        .setup(|app| {
            app.manage(llm::LlmTransport::new());
            app.manage(report_commands::ReportJobs::default());
            let (file, database) = startup::load(
                &std::env::current_exe()?,
                app.path().app_local_data_dir()?,
                &app.package_info().version.to_string(),
            )
            .map_err(|cause| {
                let message = format!("{}：{}", cause.source, cause.message);
                #[cfg(windows)]
                startup::show_failure(&message);
                std::io::Error::other(message)
            })?;
            app.manage(file);
            app.manage(database);
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
        })
        .run(tauri::generate_context!())
        .expect("WiseNote desktop runtime failed");
}

#[cfg(test)]
mod tests {
    use super::*;
    use models::{JournalEntry, JournalPage};
    use models::{ScheduleEntry, SchedulePage};
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};

    pub(super) fn request(command: &str, payload: &str) -> tauri::webview::InvokeRequest {
        tauri::webview::InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "http://tauri.localhost".parse().unwrap(),
            body: InvokeBody::Json(payload.parse().unwrap()),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.into(),
        }
    }

    #[test]
    fn ipc_returns_the_running_packages_metadata() {
        let app = commands(mock_builder())
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let info: AppInfo = get_ipc_response(&window, request("get_app_info", "{}"))
            .unwrap()
            .deserialize()
            .unwrap();
        assert_eq!(info.name, app.package_info().name);
        assert_eq!(info.version, app.package_info().version.to_string());
    }

    #[test]
    fn model_commands_use_the_saved_configuration_and_reject_empty_material() {
        let dir = tempfile::tempdir().unwrap();
        let app = commands(mock_builder())
            .manage(Database::new(dir.path().into()))
            .manage(llm::LlmTransport::new())
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let call = |cmd, args| get_ipc_response(&window, request(cmd, args));
        let empty = r#"{"request":{"kind":"day","periodStart":"2026-12-01","language":"en","material":" "}}"#;
        let material = r#"{"request":{"kind":"day","periodStart":"2026-12-01","language":"en","material":"fixture"}}"#;
        assert_eq!(
            call("request_model_html", empty).unwrap_err()["source"],
            "报告素材"
        );
        assert_eq!(
            call("request_model_html", material).unwrap_err()["source"],
            "settings"
        );
        call(
            "create_model_profile",
            r#"{"request":{"name":"","baseUrl":"https://example.test/v1/","model":"","apiKey":""}}"#,
        )
        .unwrap();
        let profiles: Vec<models::ModelProfile> = call("list_model_profiles", "{}")
            .unwrap()
            .deserialize()
            .unwrap();
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].base_url, "https://example.test/v1");
        assert_eq!(profiles[0].key_status, "missing");
        assert!(!profiles[0].selected);
    }

    #[test]
    fn journal_commands_round_trip_through_tauri() {
        let temp = tempfile::tempdir().unwrap();
        let app = commands(mock_builder())
            .manage(Database::new(temp.path().join("user-data")))
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let invoke = |cmd, args| get_ipc_response(&window, request(cmd, args));
        let key = r#"{"key":{"entryDate":"2026-11-29","id":1}}"#;
        let created: JournalEntry = invoke(
            "create_journal_entry",
            r#"{"request":{"entryDate":"2026-11-29","title":" 补记 ","body":""}}"#,
        )
        .unwrap()
        .deserialize()
        .unwrap();
        assert_eq!((created.id, created.title.as_str()), (1, "补记"));
        let updated: JournalEntry = invoke(
            "update_journal_entry",
            r#"{"request":{"entryDate":"2026-11-29","id":1,"title":"补记","body":"交付初稿"}}"#,
        )
        .unwrap()
        .deserialize()
        .unwrap();
        let found: JournalPage = invoke(
            "list_journal_entries",
            r#"{"query":{"entryDate":"2026-11-29","search":"初稿"}}"#,
        )
        .unwrap()
        .deserialize()
        .unwrap();
        assert_eq!(found.entries.len(), 1);
        assert_eq!(found.entries[0].id, updated.id);
        assert!(!found.has_more);
        let read: JournalEntry = invoke("get_journal_entry", key)
            .unwrap()
            .deserialize()
            .unwrap();
        assert_eq!(read.entry_date, created.entry_date);
        assert_eq!(read.body, "交付初稿");
        invoke("delete_journal_entry", key).unwrap();
        let error = invoke("get_journal_entry", key).err().unwrap();
        assert!(error["source"].is_string());
        assert!(error["message"].is_string());
    }

    #[test]
    fn preference_and_calendar_commands_round_trip_through_tauri() {
        use models::{CalendarDay, Preferences};
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("settings.toml"), "").unwrap();
        let app = commands(mock_builder())
            .manage(preferences::SettingsFile(dir.path().into()))
            .manage(Database::new(dir.path().into()))
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let call = |cmd: &str, args: &str| get_ipc_response(&window, request(cmd, args));
        let read = || {
            call("get_preferences", "{}")
                .unwrap()
                .deserialize::<Preferences>()
                .unwrap()
        };
        assert_eq!(read().language, "zh-CN");
        for (zone, country) in [
            ("Asia/Tokyo", "JP"),
            ("America/Denver", "US"),
            ("Asia/Shanghai", "CN"),
        ] {
            call("set_region", &format!(r#"{{"zone":"{zone}"}}"#)).unwrap();
            assert_eq!(read().country, country);
            assert_eq!(read().zone, zone);
        }
        assert!(call("set_region", r#"{"zone":"unsupported"}"#).is_err());
        assert!(call("set_language", r#"{"locale":"fr"}"#).is_err());
        for pack in [
            include_str!("../../docs/language-packs/template.json"),
            include_str!("../../docs/language-packs/fr.json"),
        ] {
            call("import_language_pack", &format!(r#"{{"pack":{pack}}}"#)).unwrap();
        }
        call("set_language", r#"{"locale":"fr"}"#).unwrap();
        let prefs = read();
        assert_eq!(prefs.language, "fr");
        assert_eq!(prefs.packs.len(), 2);
        let french = prefs.packs.iter().find(|pack| pack.locale == "fr").unwrap();
        assert_eq!(french.messages["界面语言"], "Langue");
        let query = r#"{"query":{"country":"CN","start":"2024-10-01","end":"2024-10-01"}}"#;
        let days = || {
            call("get_calendar_days", query)
                .unwrap()
                .deserialize::<Vec<CalendarDay>>()
                .unwrap()
        };
        assert_eq!(days()[0].effective_kind, "holiday");
        call(
            "set_calendar_override",
            r#"{"request":{"country":"CN","day":"2024-10-01","status":"workday"}}"#,
        )
        .unwrap();
        assert_eq!(days()[0].effective_kind, "workday");
    }

    #[test]
    fn schedule_ipc_persists_draft_and_cancellation_independently() {
        let dir = tempfile::tempdir().unwrap();
        let app = commands(mock_builder())
            .manage(Database::new(dir.path().to_owned()))
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let invoke = |cmd, args| get_ipc_response(&window, request(cmd, args)).unwrap();
        let created: ScheduleEntry = invoke("create_schedule", r#"{"request":{"name":"　复盘 ","description":"","startsAt":10,"endsAt":20,"countsAsOutput":false}}"#).deserialize().unwrap();
        assert_eq!(created.name, "复盘");
        assert!(!created.is_cancelled);
        invoke(
            "set_schedule_cancelled",
            r#"{"request":{"id":1,"isCancelled":true}}"#,
        );
        let updated: ScheduleEntry = invoke("update_schedule",r#"{"request":{"id":1,"name":"跟进","description":"进度","startsAt":15,"endsAt":25,"countsAsOutput":true}}"#).deserialize().unwrap();
        assert!(updated.is_cancelled && updated.counts_as_output);
        let range = r#"{"range":{"from":20,"until":30}}"#;
        let hidden: Vec<ScheduleEntry> = invoke("calendar_schedules", range).deserialize().unwrap();
        assert!(hidden.is_empty());
        let page: SchedulePage = invoke(
            "list_schedules",
            r#"{"query":{"now":25,"search":"进度","offset":0}}"#,
        )
        .deserialize()
        .unwrap();
        assert_eq!(page.entries.len(), 1);
        invoke(
            "set_schedule_cancelled",
            r#"{"request":{"id":1,"isCancelled":false}}"#,
        );
        let visible: Vec<ScheduleEntry> =
            invoke("calendar_schedules", range).deserialize().unwrap();
        assert_eq!(visible[0].name, "跟进");
        let read: ScheduleEntry = invoke("get_schedule", r#"{"id":1}"#).deserialize().unwrap();
        assert!(!read.is_cancelled);
        assert!(read.counts_as_output);
        assert_eq!((read.starts_at, read.ends_at), (15, 25));
        let reopened = database::Store::open(&dir.path().join("wisenote.sqlite3"))
            .unwrap()
            .get_schedule(read.id)
            .unwrap();
        assert_eq!(reopened.description, "进度");
    }
}
