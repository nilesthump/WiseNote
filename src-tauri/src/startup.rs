use crate::database::{Database, error};
use crate::model_settings::migration::LegacyModel;
use crate::models::StorageError;
use crate::preferences::SettingsFile;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAX_ATTEMPTS: usize = 4;

// An outer error means the repair process could not be launched or waited for.
// A nonzero installer exit still requires checking whether the file appeared.
type RepairResult = Result<Result<(), String>, StorageError>;

fn restore_config(
    file: &SettingsFile,
    mut repair: impl FnMut() -> RepairResult,
) -> Result<toml::Table, StorageError> {
    if let Some(doc) = file.read_if_present()? {
        return Ok(doc);
    }
    for attempt in 1..=MAX_ATTEMPTS {
        let result = repair()?;
        if let Some(doc) = file.read_if_present()? {
            result.map_err(|reason| error("安装器", reason))?;
            return Ok(doc);
        }
        if attempt == MAX_ATTEMPTS {
            let reason = result
                .err()
                .unwrap_or_else(|| "安装器已退出，未补齐文件".into());
            return Err(error(
                "安装器",
                format!(
                    "配置文件 {} 缺失。已调用 {attempt} 次（额外重试 3 次），最近原因：{reason}",
                    file.0.join("settings.toml").display()
                ),
            ));
        }
    }
    unreachable!()
}

fn run_installer(directory: &Path, version: &str) -> RepairResult {
    let path = directory.join("WiseNote-repair.exe");
    let status = Command::new(&path)
        .arg("/S")
        .arg(format!("/WISECONFIG={version}"))
        .status()
        .map_err(|e| error("安装器", format!("无法运行 {}：{e}", path.display())))?;
    let reason = match status.code() {
        Some(0) => return Ok(Ok(())),
        Some(5) => "无法读写配置文件",
        Some(13) => "安装器版本与应用不匹配",
        Some(12029) => "配置下载失败",
        _ => "安装器未能完成配置修复",
    };
    Ok(Err(format!("{reason}（{status}）")))
}

pub(crate) fn load(
    executable: &Path,
    default_dir: PathBuf,
    version: &str,
) -> Result<(SettingsFile, Database), StorageError> {
    let directory = executable
        .parent()
        .ok_or_else(|| error("filesystem", "无法定位程序目录"))?;
    let file = SettingsFile(directory.into());
    let mut legacy = None;
    let database = Database::load(default_dir, || {
        let doc = restore_config(&file, || run_installer(directory, version))?;
        let selected = SettingsFile::configured_directory(&doc)?;
        legacy = LegacyModel::read(&doc)?;
        // A crash between the mirror and primary renames leaves the primary authoritative.
        // Repair the mirror before database recovery removes an uncommitted snapshot.
        if let Err(e) = file.reconcile_recovery_copy() {
            // A read-only install can still use its valid primary configuration.
            // Changes require both files to be writable in update_document.
            eprintln!("无法刷新设置恢复副本：{e}");
        }
        Ok(selected)
    })?;
    database.with_store(|store| store.import_legacy_model(legacy.as_ref()))?;
    if legacy.is_some()
        && let Err(cause) = file.clear_legacy_model()
    {
        // The active database is authoritative after commit. A read-only installation
        // can use it immediately; the import marker makes a later cleanup safe.
        eprintln!("旧模型配置已迁入数据库，稍后重试清理：{}", cause.message);
    }
    Ok((file, database))
}

#[cfg(windows)]
pub(crate) fn show_failure(message: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    // The Windows subsystem build has no visible stderr at desktop launch.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide(message).as_ptr(),
            wide("WiseNote 启动失败").as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn only_missing_settings_launch_repair() {
        let dir = tempfile::tempdir().unwrap();
        let file = SettingsFile(dir.path().into());
        let path = file.0.join("settings.toml");
        fs::write(&path, "language = 'en'").unwrap();
        assert_eq!(
            restore_config(&file, || panic!()).unwrap()["language"].as_str(),
            Some("en")
        );
        fs::write(&path, "[").unwrap();
        assert_eq!(
            restore_config(&file, || panic!()).unwrap_err().source,
            "TOML"
        );
        assert_eq!(fs::read_to_string(path).unwrap(), "[");
    }

    #[test]
    fn startup_reconciles_an_interrupted_settings_write_before_opening_the_database() {
        let install = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let path = install.path().join("settings.toml");
        let mirror = install.path().join("settings.recovery.toml");
        fs::write(&path, "# last committed configuration\n").unwrap();
        fs::write(&mirror, "data_directory = 'interrupted'").unwrap();
        let (_file, db) = load(
            &install.path().join("wisenote.exe"),
            data.path().into(),
            "26.12.1",
        )
        .unwrap();
        assert_eq!(fs::read(mirror).unwrap(), fs::read(path).unwrap());
        assert_eq!(db.directory(), dunce::canonicalize(data.path()).unwrap());
    }

    #[test]
    fn unreadable_configuration_fails_without_launching_repair() {
        let dir = tempfile::tempdir().unwrap();
        let file = SettingsFile(dir.path().into());
        fs::create_dir(file.0.join("settings.toml")).unwrap();
        let err = restore_config(&file, || panic!()).unwrap_err();
        assert_eq!(err.source, "filesystem");
        assert!(err.message.contains("settings.toml"));
    }

    #[test]
    fn installer_can_restore_on_first_or_final_attempt() {
        for expected in [1, 4] {
            let dir = tempfile::tempdir().unwrap();
            let file = SettingsFile(dir.path().into());
            let mut attempts = 0;
            restore_config(&file, || {
                attempts += 1;
                if attempts == expected {
                    fs::write(file.0.join("settings.toml"), "").unwrap();
                    return Ok(Ok(()));
                }
                Ok(Err("下载中断".into()))
            })
            .unwrap();
            assert_eq!(attempts, expected);
        }
    }

    #[test]
    fn missing_after_four_attempts_reports_last_reason_and_count() {
        let dir = tempfile::tempdir().unwrap();
        let file = SettingsFile(dir.path().into());
        let mut attempts = 0;
        let err = restore_config(&file, || {
            attempts += 1;
            Ok(Err(format!("下载失败 {attempts}")))
        })
        .unwrap_err();
        assert_eq!(attempts, 4);
        for detail in ["settings.toml", "4 次", "重试 3 次", "下载失败 4"] {
            assert!(err.message.contains(detail));
        }
    }

    #[test]
    fn launch_failure_failed_repair_with_file_and_invalid_replacement_are_terminal() {
        for (content, source) in [
            (None, "无法启动"),
            (Some(""), "安装器"),
            (Some("["), "TOML"),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let file = SettingsFile(dir.path().into());
            let mut attempts = 0;
            let err = restore_config(&file, || {
                attempts += 1;
                let Some(text) = content else {
                    return Err(error("无法启动", "找不到安装器"));
                };
                fs::write(file.0.join("settings.toml"), text).unwrap();
                if text.is_empty() {
                    Ok(Err("写入失败".into()))
                } else {
                    Ok(Ok(()))
                }
            })
            .unwrap_err();
            assert_eq!(err.source, source);
            assert_eq!(attempts, 1);
        }
    }
}
