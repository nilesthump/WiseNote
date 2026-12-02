use crate::{database::error, models::StorageError};

#[cfg(windows)]
#[tauri::command]
pub(crate) async fn pick_data_directory<R: tauri::Runtime>(
    window: tauri::Window<R>,
    db: tauri::State<'_, crate::database::Database>,
) -> Result<Option<String>, StorageError> {
    let (send, receive) = tokio::sync::oneshot::channel();
    let owner = window.clone();
    let directory = db.directory();
    // Show the modal dialog on the WebView's STA after the IPC handler returns.
    window
        .run_on_main_thread(move || {
            let result = owner
                .hwnd()
                .map_err(|e| error("Windows", e.to_string()))
                .and_then(|hwnd| {
                    choose_folder(hwnd, &directory).map_err(|e| error("Windows", e.to_string()))
                });
            let _ = send.send(result);
        })
        .map_err(|e| error("Windows", e.to_string()))?;
    receive.await.map_err(|e| error("Windows", e.to_string()))?
}

#[cfg(windows)]
fn choose_folder(
    owner: windows::Win32::Foundation::HWND,
    directory: &std::path::Path,
) -> windows::core::Result<Option<String>> {
    use windows::Win32::Foundation::ERROR_CANCELLED;
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, IShellItem,
        SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
    };

    // COM is initialized by the desktop runtime on this thread. GetDisplayName
    // transfers a NUL-terminated UTF-16 string allocated by the COM allocator.
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(dialog.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
        let folder: IShellItem =
            SHCreateItemFromParsingName(&windows::core::HSTRING::from(directory), None)?;
        dialog.SetFolder(&folder)?;
        if let Err(e) = dialog.Show(Some(owner)) {
            if e.code() == ERROR_CANCELLED.to_hresult() {
                return Ok(None);
            }
            return Err(e);
        }
        let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = name.to_string();
        CoTaskMemFree(Some(name.0.cast()));
        Ok(Some(path?))
    }
}

#[cfg(not(windows))]
#[tauri::command]
pub(crate) fn pick_data_directory() -> Result<Option<String>, StorageError> {
    Err(error("settings", "请在 Windows 应用中选择文件夹"))
}
