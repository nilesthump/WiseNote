#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;

use models::AppInfo;

#[tauri::command]
fn get_app_info<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> AppInfo {
    let package = app.package_info();
    AppInfo {
        name: package.name.clone(),
        version: package.version.to_string(),
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_app_info])
        .run(tauri::generate_context!())
        .expect("WiseNote desktop runtime failed");
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::ipc::CallbackFn;
    use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};

    #[test]
    fn ipc_returns_the_running_packages_metadata() {
        let app = mock_builder()
            .invoke_handler(tauri::generate_handler![get_app_info])
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let request = tauri::webview::InvokeRequest {
            cmd: "get_app_info".into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "http://tauri.localhost".parse().unwrap(),
            body: Default::default(),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.into(),
        };
        let info: AppInfo = get_ipc_response(&window, request)
            .unwrap()
            .deserialize()
            .unwrap();
        assert_eq!(info.name, app.package_info().name);
        assert_eq!(info.version, app.package_info().version.to_string());
    }
}
