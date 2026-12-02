use super::*;
use crate::test_endpoint::TestEndpoint;
use crate::tests::request;
use serde_json::{Value, json};
use std::path::Path;
use tauri::test::{MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets};

fn desktop(dir: &Path) -> tauri::App<MockRuntime> {
    let file = preferences::SettingsFile(dir.into());
    let database = Database::load(dir.into(), || {
        preferences::SettingsFile::configured_directory(&file.document()?)
    })
    .unwrap();
    commands(mock_builder())
        .manage(database)
        .manage(file)
        .manage(llm::LlmTransport::new())
        .manage(report_commands::ReportJobs::default())
        .build(mock_context(noop_assets()))
        .unwrap()
}

fn invoke(
    window: &tauri::WebviewWindow<MockRuntime>,
    command: &str,
    args: &Value,
) -> Result<Value, Value> {
    get_ipc_response(window, request(command, &args.to_string()))
        .map(|result| result.deserialize().unwrap())
}

#[test]
fn saved_and_legacy_endpoint_addresses_route_explicit_and_discovered_models() {
    let endpoint = tauri::async_runtime::block_on(TestEndpoint::new());
    let dir = tempfile::tempdir().unwrap();
    let legacy = endpoint.url("/custom/v1/chat/completions/");
    std::fs::write(
        dir.path().join("settings.toml"),
        format!("[llm]\nbase_url = '{legacy}'\nmodel = 'explicit'\n"),
    )
    .unwrap();
    let app = desktop(dir.path());
    let win = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let key = json!({"key":{"kind":"day","periodStart":"2024-05-15"}});
    invoke(
        &win,
        "create_journal_entry",
        &json!({"request":{"entryDate":"2024-05-15","title":"fixture","body":"completed"}}),
    )
    .unwrap();
    let save = |field, value: &str| {
        invoke(
            &win,
            "set_model_setting",
            &json!({"request":{"field":field,"value":value}}),
        )
        .unwrap()
    };
    // Exercise the previously stored URL before the first settings write.
    let cases = [
        (None, "/custom/v1"),
        (Some(""), ""),
        (Some("/"), ""),
        (Some("/v1/"), "/v1"),
        (Some("/custom/v1"), "/custom/v1"),
        (Some("/chat/completions"), ""),
        (Some("/custom/v1/chat/completions/"), "/custom/v1"),
    ];
    let origin = endpoint.url("");
    let server = tauri::async_runtime::spawn(async move {
        for (_, prefix) in cases {
            for model in ["explicit", "discovered"] {
                if model == "discovered" {
                    let get = endpoint.receive().await;
                    assert!(get.headers.starts_with(&format!("GET {prefix}/models ")));
                    get.respond(200, &json!({"data":[{"id":model}]})).await;
                }
                let post = endpoint.receive().await;
                assert!(
                    post.headers
                        .starts_with(&format!("POST {prefix}/chat/completions "))
                );
                assert_eq!(post.body["model"], model);
                post.respond(
                    200,
                    &json!({"choices":[{"finish_reason":"stop","message":{"content":"<p>Done</p>"}}]}),
                )
                .await;
            }
        }
    });
    let mut revision = 0;
    for (input, prefix) in cases {
        let expected = format!("{origin}{prefix}");
        if let Some(input) = input {
            assert_eq!(
                save("baseUrl", &format!("{origin}{input}"))["baseUrl"],
                expected
            );
            save("model", "explicit");
        }
        assert_eq!(
            invoke(&win, "get_model_settings", &json!({})).unwrap()["baseUrl"],
            expected
        );
        revision += 1;
        assert_eq!(invoke(&win, "generate_report", &key).unwrap(), revision);
        save("model", "");
        revision += 1;
        assert_eq!(invoke(&win, "generate_report", &key).unwrap(), revision);
    }
    tauri::async_runtime::block_on(server).unwrap();
}

#[test]
fn report_ipc_commits_only_success_and_reopens_offline_after_restart() {
    const WRITER: &str = "WISENOTE_TEST_REPORT_WRITER";
    if std::env::var_os(WRITER).is_some() {
        generate_and_move(&std::env::current_dir().unwrap());
        return;
    }
    // A separate process exercises release of the real instance lock on exit.
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("settings.toml"), "").unwrap();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", std::thread::current().name().unwrap()])
        .env(WRITER, "1")
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert!(status.success());
    let old = rusqlite::Connection::open(dir.path().join("wisenote.sqlite3")).unwrap();
    let revision = old
        .query_row("SELECT revision FROM report", [], |r| r.get::<_, i64>(0))
        .unwrap();
    assert_eq!(revision, 1);
    let reopened = desktop(dir.path());
    let reader = tauri::WebviewWindowBuilder::new(&reopened, "page-report", Default::default())
        .build()
        .unwrap();
    let key = json!({"key":{"kind":"day","periodStart":"2024-05-15"}});
    let saved = invoke(&reader, "get_report", &key).unwrap();
    assert_eq!(saved["revision"], 2);
    assert_eq!(saved["html"], "<article>Revised report</article>");
}

fn generate_and_move(dir: &Path) {
    let endpoint = tauri::async_runtime::block_on(TestEndpoint::new());
    let url = endpoint.url("/custom/v1");
    let app = desktop(dir);
    let win = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let target = dir.join("迁移 目标");
    let settings_window = win.clone();
    let server = tauri::async_runtime::spawn(async move {
        for (status, html) in [
            (200, "<article>First draft</article>"),
            (429, ""),
            (200, "<article>Revised report</article>"),
        ] {
            let call = endpoint.receive().await;
            let material = call.body["messages"][1]["content"].as_str().unwrap();
            assert!(material.contains("signed-off deliverable"));
            assert!(!material.contains("unrelated day"));
            if html.contains("Revised") {
                let window = settings_window.clone();
                let path = target.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let selected =
                        invoke(&window, "set_data_directory", &json!({"path": path})).unwrap();
                    assert_eq!(
                        invoke(&window, "get_data_directory", &json!({})).unwrap(),
                        selected
                    );
                })
                .await
                .unwrap();
            }
            let reply = json!({"choices":[{
                "message":{"content":html},"finish_reason":"stop"
            }]});
            call.respond(status, &reply).await;
        }
    });
    let key = json!({"key":{"kind":"day","periodStart":"2024-05-15"}});
    for (field, value) in [("baseUrl", url.as_str()), ("model", "fixture-model")] {
        invoke(
            &win,
            "set_model_setting",
            &json!({"request":{ "field":field,"value":value }}),
        )
        .unwrap();
    }
    for (date, body) in [
        ("2024-05-15", "signed-off deliverable"),
        ("2024-05-16", "unrelated day"),
    ] {
        invoke(
            &win,
            "create_journal_entry",
            &json!({"request":{"entryDate":date,"title":"fixture","body":body}}),
        )
        .unwrap();
    }
    assert_eq!(invoke(&win, "generate_report", &key).unwrap(), 1);
    let first = invoke(&win, "get_report", &key).unwrap();
    assert_eq!(first["html"], "<article>First draft</article>");
    assert_eq!(first["cutoff"], "2024-05-15");
    let failure = invoke(&win, "generate_report", &key).unwrap_err();
    assert!(failure["message"].as_str().unwrap().contains("429"));
    assert_eq!(invoke(&win, "get_report", &key).unwrap(), first);
    assert_eq!(
        invoke(&win, "get_report_status", &key).unwrap(),
        json!({"running":false,"revision":1})
    );
    assert_eq!(invoke(&win, "generate_report", &key).unwrap(), 2);
    tauri::async_runtime::block_on(server).unwrap();
}
