use crate::database::Store;
use crate::models::{
    ScheduleCancellation, ScheduleDraft, ScheduleEdit, ScheduleEntry, SchedulePage, ScheduleQuery,
    ScheduleRange, StorageError,
};
use rusqlite::{Params, Row, named_params, params};

fn read_schedule(row: &Row<'_>) -> rusqlite::Result<ScheduleEntry> {
    Ok(ScheduleEntry {
        id: row.get("id")?,
        name: row.get("name")?,
        starts_at: row.get("starts_at")?,
        ends_at: row.get("ends_at")?,
        description: row.get("description")?,
        is_cancelled: row.get("is_cancelled")?,
        counts_as_output: row.get("counts_as_output")?,
    })
}

impl Store {
    pub(crate) fn get_schedule(&self, id: i64) -> Result<ScheduleEntry, StorageError> {
        Ok(self.connection.query_row(
            "SELECT * FROM schedule WHERE id = ?1",
            [id],
            read_schedule,
        )?)
    }

    fn write_schedule(
        &mut self,
        sql: &str,
        bindings: impl Params,
    ) -> Result<ScheduleEntry, StorageError> {
        let tx = self.connection.transaction()?;
        let entry = tx.query_row(sql, bindings, read_schedule)?;
        tx.commit()?;
        Ok(entry)
    }

    pub(crate) fn create_schedule(
        &mut self,
        draft: ScheduleDraft,
    ) -> Result<ScheduleEntry, StorageError> {
        self.write_schedule(
            "INSERT INTO schedule(name, starts_at, ends_at, description, counts_as_output)
             VALUES (?1, ?2, ?3, ?4, ?5) RETURNING *",
            params![
                draft.name.trim(),
                draft.starts_at,
                draft.ends_at,
                draft.description,
                draft.counts_as_output
            ],
        )
    }

    pub(crate) fn update_schedule(
        &mut self,
        draft: ScheduleEdit,
    ) -> Result<ScheduleEntry, StorageError> {
        self.write_schedule(
            "UPDATE schedule SET name = ?1, starts_at = ?2, ends_at = ?3, description = ?4, counts_as_output = ?5
             WHERE id = ?6 RETURNING *",
            params![draft.name.trim(), draft.starts_at, draft.ends_at, draft.description, draft.counts_as_output, draft.id],
        )
    }

    pub(crate) fn set_schedule_cancelled(
        &mut self,
        request: ScheduleCancellation,
    ) -> Result<ScheduleEntry, StorageError> {
        self.write_schedule(
            "UPDATE schedule SET is_cancelled = ?1 WHERE id = ?2 RETURNING *",
            params![request.is_cancelled, request.id],
        )
    }

    pub(crate) fn calendar_schedules(
        &self,
        range: ScheduleRange,
    ) -> Result<Vec<ScheduleEntry>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT * FROM schedule WHERE is_cancelled = 0 AND ends_at > ?1 AND starts_at < ?2
             ORDER BY starts_at, id",
        )?;
        let rows = statement.query_map(params![range.from, range.until], read_schedule)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub(crate) fn list_schedules(
        &self,
        query: ScheduleQuery,
    ) -> Result<SchedulePage, StorageError> {
        const PAGE_SIZE: usize = 10;
        let mut statement = self.connection.prepare(
            "SELECT * FROM schedule
             WHERE (:from IS NULL OR ends_at > :from) AND (:until IS NULL OR starts_at < :until)
               AND (instr(lower(name), lower(:search)) OR instr(lower(description), lower(:search)))
             ORDER BY CASE WHEN ends_at <= :now THEN 2 WHEN starts_at > :now THEN 1 ELSE 0 END,
                      CASE WHEN ends_at > :now THEN starts_at END,
                      CASE WHEN ends_at <= :now THEN ends_at END DESC, id
             LIMIT :limit OFFSET :offset",
        )?;
        let rows = statement.query_map(
            named_params! {
                ":from": query.from, ":until": query.until, ":search": query.search,
                ":now": query.now, ":limit": (PAGE_SIZE + 1) as i64, ":offset": query.offset,
            },
            read_schedule,
        )?;
        let mut entries = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        let has_more = entries.len() > PAGE_SIZE;
        entries.truncate(PAGE_SIZE);
        Ok(SchedulePage { entries, has_more })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn draft(name: &str, starts_at: i64, ends_at: i64) -> ScheduleDraft {
        ScheduleDraft {
            name: name.into(),
            starts_at,
            ends_at,
            description: String::new(),
            counts_as_output: false,
        }
    }

    fn query() -> ScheduleQuery {
        ScheduleQuery {
            now: 100,
            offset: 0,
            search: String::new(),
            from: None,
            until: None,
        }
    }

    fn ids(entries: Vec<ScheduleEntry>) -> Vec<i64> {
        entries.into_iter().map(|entry| entry.id).collect()
    }

    #[test]
    fn search_uses_time_groups_half_open_overlap_literal_substrings_and_id_ties() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        for (name, start, end) in [
            ("过去", 19, 30),
            ("未来", 110, 120),
            ("进行中", 100, 109),
            ("刚结束", 75, 100),
            ("进行中", 90, 115),
            ("未来", 110, 115),
        ] {
            let mut item = draft(name, start, end);
            if name == "刚结束" {
                item.description = "API 完成 100%".into();
            }
            store.create_schedule(item).unwrap();
        }
        store
            .set_schedule_cancelled(ScheduleCancellation {
                id: 5,
                is_cancelled: true,
            })
            .unwrap();
        let mut q = query();
        assert_eq!(
            ids(store.list_schedules(q.clone()).unwrap().entries),
            [5, 3, 2, 6, 4, 1]
        );
        q.search = "api 完成 100%".into();
        assert_eq!(ids(store.list_schedules(q.clone()).unwrap().entries), [4]);
        q.search = "进行".into();
        q.from = Some(109);
        q.until = Some(110);
        assert_eq!(ids(store.list_schedules(q).unwrap().entries), [5]);
        assert_eq!(
            ids(store
                .calendar_schedules(ScheduleRange {
                    from: 100,
                    until: 110
                })
                .unwrap()),
            [3]
        );
    }

    #[test]
    fn pages_hold_ten_entries_and_calendar_has_no_page_limit() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        for _ in 0..21 {
            store.create_schedule(draft("同一时间", 50, 150)).unwrap();
        }
        let mut q = query();
        for (offset, end, more) in [(0, 10, true), (10, 20, true), (20, 21, false)] {
            q.offset = offset;
            let page = store.list_schedules(q.clone()).unwrap();
            assert_eq!(ids(page.entries), (offset + 1..=end).collect::<Vec<_>>());
            assert_eq!(page.has_more, more);
        }
        assert_eq!(
            store
                .calendar_schedules(ScheduleRange {
                    from: 100,
                    until: 110
                })
                .unwrap()
                .len(),
            21
        );
    }

    #[test]
    fn invalid_edits_and_failed_commits_leave_the_saved_schedule_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("wisenote.sqlite3");
        let mut store = Store::open(&file).unwrap();
        let entry = store.create_schedule(draft("原名称", 0, 100)).unwrap();
        let mut edit = ScheduleEdit {
            id: entry.id,
            name: "更改名称".into(),
            description: String::new(),
            starts_at: 10,
            ends_at: 10,
            counts_as_output: true,
        };
        assert!(store.update_schedule(edit.clone()).is_err());
        edit.ends_at = 20;
        // Keep a concurrent reader open so the writer reaches RETURNING but cannot commit.
        let mut reader = Connection::open(&file).unwrap();
        let tx = reader.transaction().unwrap();
        tx.query_row("SELECT count(*) FROM schedule", [], |_| Ok(()))
            .unwrap();
        store
            .connection
            .busy_timeout(std::time::Duration::ZERO)
            .unwrap();
        assert!(store.update_schedule(edit).is_err());
        drop(tx);
        let persisted = Store::open(&file).unwrap().get_schedule(entry.id).unwrap();
        assert_eq!(persisted.name, "原名称");
        assert!(!persisted.counts_as_output);
    }

    use rusqlite::Connection;
}
