use super::*;
use crate::test_endpoint::TestEndpoint;
use crate::tests::request;
use serde_json::{Value, json};
use std::path::Path;
use tauri::test::{MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets};

fn desktop(dir: &Path) -> tauri::App<MockRuntime> {
    let (file, database) = startup::load(&dir.join("wisenote.exe"), dir.into(), "26.12.1").unwrap();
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
    let profile = || invoke(&win, "list_model_profiles", &json!({})).unwrap()[0].clone();
    let id = profile()["id"].clone();
    let save = |url: &str, model: &str| {
        invoke(
            &win,
            "update_model_profile",
            &json!({"request":{"id":id,"name":"","baseUrl":url,"model":model}}),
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
            save(&format!("{origin}{input}"), "explicit");
        }
        assert_eq!(profile()["baseUrl"], expected);
        revision += 1;
        assert_eq!(invoke(&win, "generate_report", &key).unwrap(), revision);
        save(&expected, "");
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
    invoke(
        &win,
        "create_model_profile",
        &json!({"request":{
            "name":"", "baseUrl":url, "model":"fixture-model", "apiKey":""
        }}),
    )
    .unwrap();
    let profiles = invoke(&win, "list_model_profiles", &json!({})).unwrap();
    invoke(
        &win,
        "select_model_profile",
        &json!({"id":profiles[0]["id"]}),
    )
    .unwrap();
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

#[cfg(windows)]
#[test]
fn changing_profile_during_discovery_preserves_the_request_and_restarts_with_the_new_profile() {
    const NEXT_URL: &str = "WISENOTE_TEST_NEXT_PROFILE_URL";
    let report = json!({"key":{"kind":"day","periodStart":"2024-05-15"}});
    let direct = json!({"request":{
        "kind":"day","periodStart":"2024-05-15","language":"en","material":"test"
    }});
    if let Ok(next_url) = std::env::var(NEXT_URL) {
        let first = tauri::async_runtime::block_on(TestEndpoint::new());
        let app = desktop(&std::env::current_dir().unwrap());
        let win = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        for (name, base, model, key) in [
            ("Account A", first.url("/a"), "", "fixture-key-alpha"),
            ("", next_url, "model-b", "fixture-key-beta"),
        ] {
            invoke(
                &win,
                "create_model_profile",
                &json!({"request":{
                    "name":name,"baseUrl":base,"model":model,"apiKey":key
                }}),
            )
            .unwrap();
        }
        let profiles = invoke(&win, "list_model_profiles", &json!({})).unwrap();
        let selected_id = |name| {
            profiles
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["name"] == name)
                .unwrap()["id"]
                .as_i64()
                .unwrap()
        };
        let b = selected_id("");
        invoke(
            &win,
            "select_model_profile",
            &json!({"id":selected_id("Account A")}),
        )
        .unwrap();
        invoke(
            &win,
            "create_journal_entry",
            &json!({"request":{
                "entryDate":"2024-05-15","title":"fixture","body":"completed"
            }}),
        )
        .unwrap();
        let settings = win.clone();
        let server = tauri::async_runtime::spawn(async move {
            let get = first.receive().await;
            assert!(get.headers.starts_with("GET /a/models "));
            assert!(get.has_bearer("fixture-key-alpha"));
            tauri::async_runtime::spawn_blocking(move || {
                invoke(&settings, "select_model_profile", &json!({"id":b})).unwrap();
            })
            .await
            .unwrap();
            get.respond(200, &json!({"data":[{"id":"model-a"}]})).await;
            expect_profile_completion(&first, "/a", "model-a", "fixture-key-alpha").await;
        });
        assert_eq!(invoke(&win, "generate_report", &report).unwrap(), 1);
        tauri::async_runtime::block_on(server).unwrap();
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("settings.toml"), "").unwrap();
    let second = tauri::async_runtime::block_on(TestEndpoint::new());
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", std::thread::current().name().unwrap()])
        .current_dir(dir.path())
        .env(NEXT_URL, second.url("/b"))
        .status()
        .unwrap();
    assert!(status.success());
    let app = desktop(dir.path());
    let win = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let server = tauri::async_runtime::spawn(async move {
        for _ in 0..2 {
            expect_profile_completion(&second, "/b", "model-b", "fixture-key-beta").await;
        }
    });
    assert_eq!(
        invoke(&win, "request_model_html", &direct).unwrap(),
        "<p>Done</p>"
    );
    assert_eq!(invoke(&win, "generate_report", &report).unwrap(), 2);
    tauri::async_runtime::block_on(server).unwrap();
}

#[cfg(windows)]
async fn expect_profile_completion(endpoint: &TestEndpoint, prefix: &str, model: &str, key: &str) {
    let post = endpoint.receive().await;
    assert!(
        post.headers
            .starts_with(&format!("POST {prefix}/chat/completions "))
    );
    assert!(post.has_bearer(key));
    assert_eq!(post.body["model"], model);
    post.respond(
        200,
        &json!({"choices":[{
            "finish_reason":"stop","message":{"content":"<p>Done</p>"}
        }]}),
    )
    .await;
}
