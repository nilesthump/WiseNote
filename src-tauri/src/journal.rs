use std::path::Path;

use chrono::{Datelike, NaiveDate};
use rusqlite::{Connection, Row, ToSql, TransactionBehavior, params};

use crate::models::{
    JournalDraft, JournalEdit, JournalEntry, JournalError, JournalKey, JournalPage, JournalQuery,
    JournalSummary,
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

pub struct JournalStore {
    connection: Connection,
}

fn error(source: &str, message: impl Into<String>) -> JournalError {
    JournalError {
        source: source.into(),
        message: message.into(),
    }
}

impl From<rusqlite::Error> for JournalError {
    fn from(cause: rusqlite::Error) -> Self {
        match cause {
            rusqlite::Error::QueryReturnedNoRows => error("SQLite", "所选日志已不存在"),
            _ => error("SQLite", cause.to_string()),
        }
    }
}

fn validate_date(value: &str) -> Result<(), JournalError> {
    if value.len() == 10
        && value
            .parse::<NaiveDate>()
            .is_ok_and(|d| d.year() >= 1 && d.to_string() == value)
    {
        Ok(())
    } else {
        Err(error("输入", "请选择有效日期（YYYY-MM-DD）"))
    }
}

fn validate_key(date: &str, id: i64) -> Result<(), JournalError> {
    validate_date(date)?;
    if id < 1 {
        return Err(error("输入", "日志 ID 必须为正整数"));
    }
    Ok(())
}

fn title_text(value: &str) -> Result<&str, JournalError> {
    let title = value.trim();
    if title.is_empty() {
        return Err(error("输入", "日志标题不能为空"));
    }
    Ok(title)
}

fn read_row(row: &Row<'_>) -> rusqlite::Result<JournalEntry> {
    Ok(JournalEntry {
        entry_date: row.get("entry_date")?,
        id: row.get("id")?,
        title: row.get("title")?,
        body: row.get("body")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

fn find(connection: &Connection, date: &str, id: i64) -> rusqlite::Result<JournalEntry> {
    connection.query_row(
        "SELECT * FROM journal_entry WHERE entry_date = ?1 AND id = ?2",
        params![date, id],
        read_row,
    )
}

fn initialize(connection: &mut Connection) -> Result<(), JournalError> {
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    match version {
        1 => (),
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
    tx.commit()?;
    Ok(())
}

impl JournalStore {
    pub fn open(db_path: &Path) -> Result<Self, JournalError> {
        let mut connection = Connection::open(db_path)?;
        initialize(&mut connection)?;
        Ok(Self { connection })
    }

    pub fn create(&mut self, request: JournalDraft) -> Result<JournalEntry, JournalError> {
        validate_date(&request.entry_date)?;
        let title = title_text(&request.title)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        // Keep the counter even when the latest entry is deleted: open editors retain their key.
        let id: i64 = tx.query_row(
            "INSERT INTO journal_sequence(entry_date, last_id) VALUES (?1, 1)
             ON CONFLICT(entry_date) DO UPDATE SET last_id = last_id + 1 RETURNING last_id",
            [&request.entry_date],
            |r| r.get(0),
        )?;
        tx.execute(
            "INSERT INTO journal_entry(entry_date, id, title, body) VALUES (?1, ?2, ?3, ?4)",
            params![request.entry_date, id, title, request.body],
        )?;
        let entry = find(&tx, &request.entry_date, id)?;
        tx.commit()?;
        Ok(entry)
    }

    pub fn update(&mut self, request: JournalEdit) -> Result<JournalEntry, JournalError> {
        validate_key(&request.entry_date, request.id)?;
        let title = title_text(&request.title)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("UPDATE journal_entry SET title = ?3, body = ?4,
                    updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE entry_date = ?1 AND id = ?2",
            params![request.entry_date, request.id, title, request.body])?;
        let entry = find(&tx, &request.entry_date, request.id)?;
        tx.commit()?;
        Ok(entry)
    }

    pub fn get(&self, key: JournalKey) -> Result<JournalEntry, JournalError> {
        validate_key(&key.entry_date, key.id)?;
        Ok(find(&self.connection, &key.entry_date, key.id)?)
    }

    pub fn delete(&mut self, key: JournalKey) -> Result<(), JournalError> {
        validate_key(&key.entry_date, key.id)?;
        let count = self.connection.execute(
            "DELETE FROM journal_entry WHERE entry_date = ?1 AND id = ?2",
            params![key.entry_date, key.id],
        )?;
        if count == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows.into());
        }
        Ok(())
    }

    pub fn list(&self, query: JournalQuery) -> Result<JournalPage, JournalError> {
        const PAGE_SIZE: usize = 10;
        validate_date(&query.entry_date)?;
        let fetch_limit = (PAGE_SIZE + 1) as i64;
        let mut bindings: Vec<&dyn ToSql> = vec![&query.entry_date, &query.search, &fetch_limit];
        let mut sql = String::from(
            "SELECT entry_date, id, title, created_at FROM journal_entry WHERE entry_date = ?1
             AND (?2 = '' OR instr(lower(title), lower(?2)) OR instr(lower(body), lower(?2)))",
        );
        if let Some(cursor) = &query.before {
            sql.push_str(" AND (created_at, id) < (?4, ?5)");
            bindings.push(&cursor.created_at);
            bindings.push(&cursor.id);
        }
        sql.push_str(" ORDER BY created_at DESC, id DESC LIMIT ?3");
        let mut stmt = self.connection.prepare(&sql)?;
        let rows = stmt.query_map(bindings.as_slice(), |row| {
            Ok(JournalSummary {
                entry_date: row.get("entry_date")?,
                id: row.get("id")?,
                title: row.get("title")?,
                created_at: row.get("created_at")?,
            })
        })?;
        let mut entries = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        let has_more = entries.len() > PAGE_SIZE;
        entries.truncate(PAGE_SIZE);
        Ok(JournalPage { entries, has_more })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::JournalCursor;
    use std::{
        sync::{Arc, Barrier},
        thread,
    };

    const DAY: &str = "2020-02-29";
    const NEXT: &str = "2020-03-01";

    fn draft(date: &str, title: &str, body: &str) -> JournalDraft {
        JournalDraft {
            entry_date: date.into(),
            title: title.into(),
            body: body.into(),
        }
    }

    fn key(entry: &JournalEntry) -> JournalKey {
        JournalKey {
            entry_date: entry.entry_date.clone(),
            id: entry.id,
        }
    }

    fn query(store: &JournalStore, search: &str) -> Vec<i64> {
        store
            .list(JournalQuery {
                entry_date: DAY.into(),
                search: search.into(),
                before: None,
            })
            .unwrap()
            .entries
            .into_iter()
            .map(|entry| entry.id)
            .collect()
    }

    #[test]
    fn backdated_edits_and_deletions_survive_reopening_and_only_change_the_selected_key() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("journal.sqlite");
        let mut store = JournalStore::open(&file).unwrap();
        let old = store.create(draft(DAY, "  会议　", "")).unwrap();
        let duplicate = store.create(draft(DAY, "会议", "")).unwrap();
        let next = store.create(draft(NEXT, "会议", "跨天")).unwrap();
        assert_eq!((old.id, duplicate.id, next.id), (1, 2, 1));
        assert_eq!(old.title, "会议");
        assert_eq!(old.body, "");
        assert!(old.created_at.ends_with('Z'));
        let updated = store
            .update(JournalEdit {
                entry_date: DAY.into(),
                id: old.id,
                title: "  复盘 ".into(),
                body: " 项目记录 ".into(),
            })
            .unwrap();
        assert_eq!(updated.created_at, old.created_at);
        assert!(updated.updated_at >= updated.created_at);
        store.delete(key(&duplicate)).unwrap();
        drop(store);

        let mut reopened = JournalStore::open(&file).unwrap();
        let restored = reopened.get(key(&old)).unwrap();
        assert_eq!(
            (restored.title.as_str(), restored.body.as_str()),
            ("复盘", " 项目记录 ")
        );
        assert!(reopened.get(key(&duplicate)).is_err());
        assert_eq!(reopened.get(key(&next)).unwrap().body, "跨天");
        assert_eq!(reopened.create(draft(DAY, "新增", "")).unwrap().id, 3);
        reopened.delete(key(&old)).unwrap();
        assert!(reopened.delete(key(&old)).is_err());
        assert_eq!(reopened.get(key(&next)).unwrap().title, "会议");
    }

    #[test]
    fn literal_search_matches_title_or_body_on_the_selected_date_in_creation_order() {
        let mut store = JournalStore::open(Path::new(":memory:")).unwrap();
        for item in [
            draft(DAY, "API", ""),
            draft(DAY, "发布", "api 100%"),
            draft(DAY, "工时", ""),
            draft(NEXT, "API", ""),
        ] {
            store.create(item).unwrap();
        }
        store.connection.execute("UPDATE journal_entry SET created_at = CASE WHEN id = 1 THEN '2025-01-02' ELSE '2025-01-01' END", []).unwrap();
        assert_eq!(query(&store, ""), [1, 3, 2]);
        assert_eq!(query(&store, "api"), [1, 2]);
        assert_eq!(query(&store, "%"), [2]);
        assert!(query(&store, "_").is_empty());
    }

    #[test]
    fn paging_past_equal_timestamps_does_not_repeat_entries_after_another_writer_inserts() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("journal.sqlite");
        let reader = JournalStore::open(&file).unwrap();
        let mut writer = JournalStore::open(&file).unwrap();
        for _ in 0..20 {
            writer.create(draft(DAY, "项目", "工作内容")).unwrap();
        }
        writer
            .connection
            .execute(
                "UPDATE journal_entry SET created_at = '2020-03-01T01:00:00.000Z'",
                [],
            )
            .unwrap();
        let mut request = JournalQuery {
            entry_date: DAY.into(),
            search: "工作".into(),
            before: None,
        };
        let first = reader.list(request.clone()).unwrap();
        assert!(first.has_more);
        let ids = |page: &JournalPage| {
            page.entries
                .iter()
                .map(|entry| entry.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&first), (11..=20).rev().collect::<Vec<_>>());

        writer.create(draft(DAY, "另一窗口", "新的工作")).unwrap();
        let last = first.entries.last().unwrap();
        request.before = Some(JournalCursor {
            created_at: last.created_at.clone(),
            id: last.id,
        });
        let second = reader.list(request).unwrap();
        assert!(!second.has_more);
        assert_eq!(ids(&second), (1..=10).rev().collect::<Vec<_>>());
    }

    #[test]
    fn invalid_dates_blank_titles_and_failed_inserts_do_not_consume_ids() {
        let mut store = JournalStore::open(Path::new(":memory:")).unwrap();
        for day in ["2023-02-29", "2020-2-29", "2020-13-01", "0000-01-01"] {
            assert!(store.create(draft(day, "标题", "")).is_err());
        }
        assert!(store.create(draft(DAY, "　 ", "")).is_err());
        store.connection.execute_batch("CREATE TRIGGER refuse BEFORE INSERT ON journal_entry BEGIN SELECT RAISE(ABORT, 'test'); END;").unwrap();
        assert!(store.create(draft(DAY, "标题", "")).is_err());
        store
            .connection
            .execute_batch("DROP TRIGGER refuse")
            .unwrap();
        assert_eq!(store.create(draft(DAY, "标题", "")).unwrap().id, 1);
    }

    #[test]
    fn simultaneous_writers_allocate_unique_daily_ids() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("journal.sqlite");
        let ready = Arc::new(Barrier::new(2));
        let writers = [
            JournalStore::open(&file).unwrap(),
            JournalStore::open(&file).unwrap(),
        ];
        let handles: Vec<_> = writers
            .into_iter()
            .map(|mut store| {
                let ready = ready.clone();
                thread::spawn(move || {
                    ready.wait();
                    store.create(draft(DAY, "并发写入", "")).unwrap().id
                })
            })
            .collect();
        let mut ids: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        ids.sort();
        assert_eq!(ids, [1, 2]);
    }

    #[test]
    fn opening_unrecognized_or_newer_database_preserves_its_content_and_version() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("journal.sqlite");
        let db = Connection::open(&file).unwrap();
        db.execute_batch("CREATE TABLE original(x); INSERT INTO original VALUES (42);")
            .unwrap();
        for version in [0, 2] {
            db.pragma_update(None, "user_version", version).unwrap();
            assert!(JournalStore::open(&file).is_err());
            assert_eq!(
                db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                version
            );
            assert_eq!(
                db.query_row("SELECT x FROM original", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                42
            );
        }
    }
}
