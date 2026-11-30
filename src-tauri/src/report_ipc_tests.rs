use super::*;
use crate::test_endpoint::TestEndpoint;
use crate::tests::request;
use serde_json::{Value, json};
use std::path::Path;
use tauri::test::{MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets};

fn desktop(dir: &Path) -> tauri::App<MockRuntime> {
    commands(mock_builder())
        .manage(Database::new(dir.into()))
        .manage(preferences::SettingsFile(dir.into()))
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
fn report_ipc_commits_only_success_and_reopens_offline_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let endpoint = tauri::async_runtime::block_on(TestEndpoint::new());
    let url = endpoint.url();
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
            let reply = json!({"choices":[{
                "message":{"content":html},"finish_reason":"stop"
            }]});
            call.respond(status, &reply).await;
        }
    });
    let key = json!({"key":{"kind":"day","periodStart":"2024-05-15"}});
    let app = desktop(dir.path());
    let win = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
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
    drop(win);
    drop(app);

    let reopened = desktop(dir.path());
    let reader = tauri::WebviewWindowBuilder::new(&reopened, "page-report", Default::default())
        .build()
        .unwrap();
    let saved = invoke(&reader, "get_report", &key).unwrap();
    assert_eq!(saved["revision"], 2);
    assert_eq!(saved["html"], "<article>Revised report</article>");
}
