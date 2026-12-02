use super::{Store, error};
use crate::models::StorageError;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fmt::Display,
    fs::{self, File},
    io::{self, ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

const DATABASE: &str = "wisenote.sqlite3";
const PENDING: &str = "wisenote-directory-switch.json";
const SIDECARS: [&str; 3] = ["-journal", "-wal", "-shm"];

fn path_error(path: &Path, cause: impl Display) -> StorageError {
    error("filesystem", format!("{}：{cause}", path.display()))
}

fn canonical(path: &Path) -> Result<PathBuf, StorageError> {
    dunce::canonicalize(path).map_err(|e| path_error(path, e))
}

fn remove_file(path: &Path) -> Result<(), StorageError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(path_error(path, e)),
    }
}

struct Active {
    directory: PathBuf,
    store: Store,
}

pub(crate) struct Database {
    active: Mutex<Active>,
    default_dir: PathBuf,
    // Only one running process may route writes. The mutex also covers all business windows.
    _instance: File,
}

impl Database {
    #[cfg(test)]
    pub(crate) fn new(directory: PathBuf) -> Self {
        Self::load(directory, || Ok(None)).unwrap()
    }

    pub(crate) fn load(
        default_dir: PathBuf,
        read_directory: impl FnOnce() -> Result<Option<PathBuf>, StorageError>,
    ) -> Result<Self, StorageError> {
        fs::create_dir_all(&default_dir).map_err(|e| path_error(&default_dir, e))?;
        let default_dir = canonical(&default_dir)?;
        let lock_path = default_dir.join("wisenote-instance.lock");
        let instance = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|e| path_error(&lock_path, e))?;
        instance.try_lock().map_err(|e| {
            path_error(
                &lock_path,
                format!("无法独占数据库，请关闭其他智记进程：{e}"),
            )
        })?;
        let configured = read_directory()?;
        let initialized = instance
            .metadata()
            .map_err(|e| path_error(&lock_path, e))?
            .len()
            != 0;
        let create = configured.is_none() && !initialized;
        let directory = configured.unwrap_or_else(|| default_dir.clone());
        let directory = canonical(&directory)?;
        PendingSwitch::recover(&default_dir, &directory, Recovery::Startup)?;
        let db = directory.join(DATABASE);
        let store = if create {
            Store::open(&db)
        } else {
            Store::open_existing(&db)
        }
        .map_err(|e| error(&e.source, format!("{}：{}", db.display(), e.message)))?;
        if !initialized {
            instance
                .set_len(1)
                .and_then(|()| instance.sync_all())
                .map_err(|e| path_error(&lock_path, e))?;
        }
        Ok(Self {
            active: Mutex::new(Active { directory, store }),
            default_dir,
            _instance: instance,
        })
    }

    pub(crate) fn directory(&self) -> PathBuf {
        self.active
            .lock()
            .expect("database lock poisoned")
            .directory
            .clone()
    }

    pub(crate) fn with_store<T>(
        &self,
        operation: impl FnOnce(&mut Store) -> Result<T, StorageError>,
    ) -> Result<T, StorageError> {
        operation(&mut self.active.lock().expect("database lock poisoned").store)
    }

    pub(crate) fn switch_directory(
        &self,
        target: &Path,
        save: impl FnOnce(&Path) -> Result<(), StorageError>,
    ) -> Result<PathBuf, StorageError> {
        if !target.is_absolute() {
            return Err(path_error(target, "请输入数据目录的绝对路径"));
        }
        let mut active = self.active.lock().expect("database lock poisoned");
        fs::create_dir_all(target).map_err(|e| path_error(target, e))?;
        let target = canonical(target)?;
        if target == active.directory {
            return Ok(target);
        }
        PendingSwitch::recover(&self.default_dir, &active.directory, Recovery::BeforeMove)?;
        let staged = tempfile::Builder::new()
            .prefix(".wisenote-switch-")
            .rand_bytes(24)
            .tempfile_in(&target)
            .map_err(|e| path_error(&target, e))?;
        let mut pending = PendingSwitch {
            directory: target.clone(),
            digest: None,
            stage: staged
                .path()
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned(),
        };
        let record = self.default_dir.join(PENDING);
        pending.record(&record)?;
        let switch: Result<PathBuf, StorageError> = (|| {
            let store = pending.publish(&active.store.connection, staged, &record)?;
            save(&target)?;
            *active = Active {
                directory: target.clone(),
                store,
            };
            Ok(target)
        })();
        match switch {
            Ok(directory) => {
                // Path and connection are already committed. Startup can finish journal cleanup.
                let _ = remove_file(&record);
                Ok(directory)
            }
            Err(cause) => {
                pending
                    .finish(&record, &active.directory)
                    .map_err(|cleanup| {
                        error(
                            &cause.source,
                            format!("{}；清理迁移文件失败：{}", cause.message, cleanup.message),
                        )
                    })?;
                Err(cause)
            }
        }
    }
}

fn ensure_target_free(directory: &Path) -> Result<(), StorageError> {
    for suffix in std::iter::once("").chain(SIDECARS) {
        let path = directory.join(format!("{DATABASE}{suffix}"));
        match fs::symlink_metadata(&path) {
            Ok(_) => return Err(path_error(&path, "目标文件已存在，请选择其他目录")),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(path_error(&path, e)),
        }
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct PendingSwitch {
    directory: PathBuf,
    stage: String,
    digest: Option<[u8; 32]>,
}

enum Recovery {
    Startup,
    BeforeMove,
}

impl PendingSwitch {
    fn record(&self, record: &Path) -> Result<(), StorageError> {
        let mut file = tempfile::NamedTempFile::new_in(record.parent().unwrap())
            .map_err(|e| path_error(record, e))?;
        let bytes = serde_json::to_vec(self).map_err(|e| path_error(record, e))?;
        file.write_all(&bytes)
            .and_then(|()| file.as_file().sync_all())
            .map_err(|e| path_error(record, e))?;
        if self.digest.is_some() {
            file.persist(record)
        } else {
            file.persist_noclobber(record)
        }
        .map_err(|e| path_error(record, e.error))?;
        Ok(())
    }

    fn publish(
        &mut self,
        source: &Connection,
        staged: tempfile::NamedTempFile,
        record: &Path,
    ) -> Result<Store, StorageError> {
        self.snapshot(source, staged.path())?;
        let mut file = staged.as_file();
        file.sync_all().map_err(|e| path_error(staged.path(), e))?;
        ensure_target_free(&self.directory)?;
        self.digest = Some(digest(&mut file).map_err(|e| path_error(staged.path(), e))?);
        self.record(record)?;
        let published = self.directory.join(DATABASE);
        if let Err(failure) = staged.persist_noclobber(&published) {
            self.digest = None;
            return Err(path_error(&published, failure.error));
        }
        let connection =
            Connection::open_with_flags(&published, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        if !self.matches_stage(&connection) {
            return Err(path_error(&published, "目标已被替换，请选择其他目录"));
        }
        Ok(Store { connection })
    }

    fn snapshot(&self, source: &Connection, path: &Path) -> Result<(), StorageError> {
        source.execute("VACUUM INTO ?1", [path.to_string_lossy().as_ref()])?;
        let copy = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        // A random operation ID lets recovery distinguish this publication from a competing file.
        copy.execute_batch(
            "PRAGMA journal_mode=DELETE;
            CREATE TABLE IF NOT EXISTS wisenote_directory_switch (
                id INTEGER PRIMARY KEY CHECK(id=1), stage TEXT NOT NULL
            ) STRICT;",
        )?;
        copy.execute(
            "INSERT OR REPLACE INTO wisenote_directory_switch VALUES (1, ?1)",
            [&self.stage],
        )?;
        let source_version: i64 = source.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let version: i64 = copy.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let integrity: String = copy.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        if version != source_version || integrity != "ok" {
            return Err(path_error(
                path,
                format!("迁移副本校验失败，版本 {version}，完整性 {integrity}"),
            ));
        }
        Ok(())
    }

    fn matches_stage(&self, connection: &Connection) -> bool {
        connection
            .query_row(
                "SELECT stage FROM wisenote_directory_switch WHERE id=1",
                [],
                |r| r.get::<_, String>(0),
            )
            .is_ok_and(|stage| stage == self.stage)
    }

    fn recover(default_dir: &Path, active: &Path, recovery: Recovery) -> Result<(), StorageError> {
        let record = default_dir.join(PENDING);
        let bytes = match fs::read(&record) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(path_error(&record, e)),
        };
        let pending: Self = serde_json::from_slice(&bytes).map_err(|e| path_error(&record, e))?;
        if !pending.directory.is_absolute()
            || !pending
                .stage
                .strip_prefix(".wisenote-switch-")
                .is_some_and(|id| id.len() == 24 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
        {
            return Err(path_error(&record, "迁移记录格式无效"));
        }
        // If the destination is locked or offline, the old library remains usable. Retain
        // the journal and complete cleanup before accepting the next move.
        let cleanup = pending.finish(&record, active);
        if matches!(recovery, Recovery::Startup) && active != pending.directory {
            Ok(())
        } else {
            cleanup
        }
    }

    fn finish(&self, record: &Path, active: &Path) -> Result<(), StorageError> {
        let published = self.directory.join(DATABASE);
        fs::metadata(&self.directory).map_err(|e| path_error(&self.directory, e))?;
        if active == self.directory {
            let connection =
                Connection::open_with_flags(&published, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            if !self.matches_stage(&connection) {
                return Err(path_error(&published, "活动数据库与迁移记录不符"));
            }
        } else if let Some(expected) = self.digest {
            remove_matching_snapshot(&published, expected)
                .map_err(|e| path_error(&published, e))?;
        }
        for suffix in std::iter::once("").chain(SIDECARS) {
            remove_file(&self.directory.join(format!("{}{suffix}", self.stage)))?;
        }
        remove_file(record)
    }
}

fn digest(reader: &mut impl Read) -> io::Result<[u8; 32]> {
    let mut hash = Sha256::new();
    let mut buffer = [0; 32768];
    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            return Ok(hash.finalize().into());
        }
        hash.update(&buffer[..n]);
    }
}

fn remove_matching_snapshot(path: &Path, expected: [u8; 32]) -> io::Result<()> {
    let mut options = File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::{
            Foundation::GENERIC_READ,
            Storage::FileSystem::{DELETE, FILE_FLAG_OPEN_REPARSE_POINT},
        };
        // Keep this exact file stable while checking it and marking it for deletion.
        options
            .access_mode(GENERIC_READ | DELETE)
            .share_mode(0)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let mut file = match options.open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    if !file.metadata()?.is_file() || digest(&mut file)? != expected {
        return Ok(());
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_DISPOSITION_INFO, FileDispositionInfo, SetFileInformationByHandle,
        };
        let info = FILE_DISPOSITION_INFO { DeleteFile: true };
        // The open handle has DELETE access. No second lookup of the user-controlled filename occurs.
        let result = unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileDispositionInfo,
                (&raw const info).cast(),
                std::mem::size_of_val(&info) as u32,
            )
        };
        if result == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        fs::remove_file(path)
    }
}

#[cfg(test)]
mod tests;
