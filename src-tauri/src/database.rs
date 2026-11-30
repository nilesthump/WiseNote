use crate::models::StorageError;
use chrono::{Datelike, NaiveDate};
use rusqlite::{Connection, TransactionBehavior};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

const INITIAL_SCHEMA: &str = "
    CREATE TABLE journal_entry (
        entry_date TEXT NOT NULL,
        id INTEGER NOT NULL,
        title TEXT NOT NULL,
        body TEXT NOT NULL,
        created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
        updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
        PRIMARY KEY (entry_date, id)
    ) STRICT;
    CREATE INDEX journal_by_creation ON journal_entry(entry_date, created_at DESC, id DESC);
    CREATE TABLE journal_sequence (
        entry_date TEXT PRIMARY KEY,
        last_id INTEGER NOT NULL
    ) STRICT;
    PRAGMA user_version = 1;
";

const SCHEDULE_SCHEMA: &str = "
    CREATE TABLE schedule (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL CHECK (length(name) > 0),
        starts_at INTEGER NOT NULL,
        ends_at INTEGER NOT NULL CHECK (ends_at > starts_at),
        description TEXT NOT NULL,
        is_cancelled INTEGER NOT NULL DEFAULT 0 CHECK (is_cancelled IN (0, 1)),
        counts_as_output INTEGER NOT NULL CHECK (counts_as_output IN (0, 1))
    ) STRICT;
    CREATE INDEX schedule_by_end ON schedule(ends_at, starts_at);
    PRAGMA user_version = 2;
";

const CALENDAR_SCHEMA: &str = "
    CREATE TABLE calendar_year (
        country TEXT NOT NULL,
        year INTEGER NOT NULL,
        source_version TEXT NOT NULL,
        PRIMARY KEY (country, year)
    ) STRICT;
    CREATE TABLE calendar_day (
        country TEXT NOT NULL,
        day TEXT NOT NULL,
        day_kind TEXT NOT NULL CHECK(day_kind IN ('ordinary','holiday','workday')),
        label TEXT NOT NULL,
        source_version TEXT NOT NULL,
        PRIMARY KEY (country, day)
    ) STRICT;
    CREATE TABLE calendar_day_override (
        country TEXT NOT NULL,
        day TEXT NOT NULL,
        status TEXT NOT NULL CHECK(status IN ('holiday','workday')),
        PRIMARY KEY (country, day)
    ) STRICT;
    PRAGMA user_version = 3;
";

const REPORT_SCHEMA: &str = "
    CREATE TABLE report (
        kind TEXT NOT NULL CHECK (kind IN ('day', 'week', 'month')),
        period_start TEXT NOT NULL,
        html TEXT NOT NULL CHECK (length(html) > 0),
        generated_at TEXT NOT NULL,
        revision INTEGER NOT NULL CHECK (revision > 0),
        country TEXT NOT NULL,
        zone TEXT NOT NULL,
        cutoff TEXT NOT NULL,
        covered_dates TEXT NOT NULL,
        PRIMARY KEY (kind, period_start)
    ) STRICT;
    PRAGMA user_version = 4;
";

pub struct Store {
    pub(crate) connection: Connection,
}

pub(crate) fn error(source: &str, message: impl Into<String>) -> StorageError {
    StorageError {
        affected_dates: None,
        source: source.into(),
        message: message.into(),
    }
}

pub(crate) fn business_date(value: &str) -> Result<NaiveDate, StorageError> {
    value
        .parse::<NaiveDate>()
        .ok()
        .filter(|d| value.len() == 10 && d.year() >= 1 && d.to_string() == value)
        .ok_or_else(|| error("输入", "请选择有效日期（YYYY-MM-DD）"))
}

impl From<rusqlite::Error> for StorageError {
    fn from(cause: rusqlite::Error) -> Self {
        match cause {
            rusqlite::Error::QueryReturnedNoRows => error("SQLite", "所选记录已不存在"),
            _ => error("SQLite", cause.to_string()),
        }
    }
}

pub(crate) struct Database {
    directory: PathBuf,
    store: Mutex<Option<Store>>,
}

impl Database {
    pub(crate) fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            store: Mutex::new(None),
        }
    }

    fn open(&self) -> Result<Store, StorageError> {
        fs::create_dir_all(&self.directory).map_err(|cause| StorageError {
            affected_dates: None,
            source: "filesystem".into(),
            message: format!("创建本地数据目录失败：{cause}"),
        })?;
        Store::open(&self.directory.join("wisenote.sqlite3"))
    }

    pub(crate) fn with_store<T>(
        &self,
        operation: impl FnOnce(&mut Store) -> Result<T, StorageError>,
    ) -> Result<T, StorageError> {
        let mut guard = self.store.lock().expect("database lock poisoned");
        let store = match guard.as_mut() {
            Some(store) => store,
            None => guard.insert(self.open()?),
        };
        operation(store)
    }

    pub(crate) fn initialize(&self) -> Result<(), StorageError> {
        self.with_store(|_| Ok(()))
    }
}

fn backup_before_upgrade(path: &Path, version: i64) -> Result<(), StorageError> {
    let backup = tempfile::Builder::new()
        .prefix(&format!("wisenote-v{version}-"))
        .suffix(".sqlite3")
        .tempfile_in(path.parent().unwrap_or(Path::new(".")))
        .map_err(|e| error("filesystem", format!("创建升级备份失败：{e}")))?
        .into_temp_path();
    // VACUUM INTO includes committed WAL pages that copying the main file could miss.
    Connection::open(path)?
        .execute("VACUUM INTO ?1", [backup.to_string_lossy().as_ref()])
        .map_err(|e| error("SQLite", format!("备份升级前的数据库失败：{e}")))?;
    backup
        .keep()
        .map_err(|e| error("filesystem", format!("保留升级备份失败：{e}")))?;
    Ok(())
}

fn initialize(connection: &mut Connection, path: &Path) -> Result<(), StorageError> {
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    match version {
        4 => return Ok(()),
        1..=3 => backup_before_upgrade(path, version)?,
        0 => {
            // Version zero is only the initial, empty database. Never adopt unknown data.
            let populated: bool =
                tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema)", [], |r| {
                    r.get(0)
                })?;
            if populated {
                return Err(error("SQLite", "无法识别已有数据库版本"));
            }
            tx.execute_batch(INITIAL_SCHEMA)?;
        }
        _ => return Err(error("SQLite", format!("此版本不支持数据库版本 {version}"))),
    }
    if version < 2 {
        tx.execute_batch(SCHEDULE_SCHEMA)?;
    }
    if version < 3 {
        tx.execute_batch(CALENDAR_SCHEMA)?;
        tx.execute_batch(include_str!("../data/calendar.sql"))?;
    }
    tx.execute_batch(REPORT_SCHEMA)?;
    tx.commit()?;
    Ok(())
}

impl Store {
    pub fn open(db_path: &Path) -> Result<Self, StorageError> {
        let mut connection = Connection::open(db_path)?;
        initialize(&mut connection, db_path)?;
        Ok(Self { connection })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_one_is_backed_up_with_committed_wal_data_before_migration() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("wisenote.sqlite3");
        let db = Connection::open(&file).unwrap();
        db.execute_batch("PRAGMA journal_mode=WAL").unwrap();
        db.execute_batch(INITIAL_SCHEMA).unwrap();
        db.execute_batch("INSERT INTO journal_entry(entry_date,id,title,body) VALUES ('2026-12-01',1,'补记','旧库内容')").unwrap();
        Store::open(&file).unwrap();
        Store::open(&file).unwrap();
        let mut backups = fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .filter(|f| f.file_name().to_string_lossy().starts_with("wisenote-v1-"));
        let backup = Connection::open(backups.next().unwrap().path()).unwrap();
        assert!(backups.next().is_none());
        for (conn, version) in [(&db, 4), (&backup, 1)] {
            assert_eq!(
                conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                version
            );
            assert_eq!(
                conn.query_row("SELECT body FROM journal_entry", [], |r| r
                    .get::<_, String>(0))
                    .unwrap(),
                "旧库内容"
            );
        }
    }

    #[test]
    fn version_two_schedule_survives_calendar_migration_and_backup() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("wisenote.sqlite3");
        let db = Connection::open(&file).unwrap();
        db.execute_batch(INITIAL_SCHEMA).unwrap();
        db.execute_batch(SCHEDULE_SCHEMA).unwrap();
        db.execute_batch("INSERT INTO schedule(name,starts_at,ends_at,description,counts_as_output) VALUES ('交接', 10, 20, '', 1)").unwrap();
        let store = Store::open(&file).unwrap();
        assert_eq!(store.get_schedule(1).unwrap().name, "交接");
        let backup = fs::read_dir(dir.path())
            .unwrap()
            .map(Result::unwrap)
            .find(|f| f.file_name().to_string_lossy().starts_with("wisenote-v2-"))
            .unwrap();
        let snapshot = Connection::open(backup.path()).unwrap();
        assert_eq!(
            snapshot
                .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            snapshot
                .query_row("SELECT name FROM schedule", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "交接"
        );
    }

    #[test]
    fn version_three_upgrade_preserves_calendar_overrides_and_backs_up_once() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("wisenote.sqlite3");
        let db = Connection::open(&file).unwrap();
        for schema in [INITIAL_SCHEMA, SCHEDULE_SCHEMA, CALENDAR_SCHEMA] {
            db.execute_batch(schema).unwrap();
        }
        db.execute_batch("INSERT INTO calendar_day_override VALUES ('CN','2026-12-01','holiday')")
            .unwrap();
        for _ in 0..2 {
            let store = Store::open(&file).unwrap();
            let manual: String = store
                .connection
                .query_row("SELECT status FROM calendar_day_override", [], |r| r.get(0))
                .unwrap();
            assert_eq!(manual, "holiday");
        }
        let backups: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("wisenote-v3-"))
            .collect();
        assert_eq!(backups.len(), 1);
        let backup = Connection::open(backups[0].path()).unwrap();
        assert_eq!(
            backup
                .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            3
        );
    }

    #[test]
    fn failed_upgrade_rolls_back_schema_and_version() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("wisenote.sqlite3");
        let db = Connection::open(&file).unwrap();
        db.execute_batch(INITIAL_SCHEMA).unwrap();
        db.execute_batch("CREATE INDEX schedule_by_end ON journal_entry(id)")
            .unwrap();
        assert!(Store::open(&file).is_err());
        assert_eq!(
            db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name='schedule'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            0
        );
    }
}
