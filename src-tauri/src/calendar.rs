use crate::database::{Store, business_date, error};
use crate::models::{CalendarDay, CalendarOverride, CalendarQuery, StorageError};
use rusqlite::{Connection, Row, params};

#[cfg(test)]
#[path = "calendar_data_tests.rs"]
mod calendar_data_tests;

fn validate_country(country: &str) -> Result<(), StorageError> {
    match country {
        "CN" | "US" | "JP" => Ok(()),
        _ => Err(error("输入", "请选择支持的工作国家／地区")),
    }
}

fn read_day(row: &Row<'_>) -> rusqlite::Result<CalendarDay> {
    let day_kind: String = row.get("day_kind")?;
    let manual: Option<String> = row.get("status")?;
    Ok(CalendarDay {
        country: row.get("country")?,
        day: row.get("day")?,
        effective_kind: manual.clone().unwrap_or_else(|| day_kind.clone()),
        override_status: manual.unwrap_or_else(|| "default".into()),
        day_kind,
        label: row.get("label")?,
        source_version: row.get("source_version")?,
    })
}

// Anchor on requested dates, so a missing national record still returns its
// business date and can have a manually assigned workday or holiday status.
pub(crate) fn calendar_days(
    db: &Connection,
    country: &str,
    start: &str,
    end: &str,
) -> Result<Vec<CalendarDay>, StorageError> {
    let mut stmt = db.prepare_cached(
        "WITH RECURSIVE dates(day) AS (
            SELECT ?2 UNION ALL SELECT date(day, '+1 day') FROM dates WHERE day < ?3
         )
         SELECT ?1 AS country, dates.day,
              CASE WHEN national.day_kind = 'ordinary' AND strftime('%w', dates.day) IN ('0','6')
                   THEN 'weekend' ELSE COALESCE(national.day_kind, 'unknown') END AS day_kind,
              COALESCE(national.label, '') AS label, COALESCE(national.source_version, '') AS source_version,
              manual.status
         FROM dates
         LEFT JOIN calendar_day national ON national.country = ?1 AND national.day = dates.day
         LEFT JOIN calendar_day_override manual ON manual.country = ?1 AND manual.day = dates.day
         ORDER BY dates.day",
    )?;
    Ok(stmt
        .query_map(params![country, start, end], read_day)?
        .collect::<rusqlite::Result<_>>()?)
}

impl Store {
    pub(crate) fn get_calendar_days(
        &self,
        query: CalendarQuery,
    ) -> Result<Vec<CalendarDay>, StorageError> {
        validate_country(&query.country)?;
        let start = business_date(&query.start)?;
        let end = business_date(&query.end)?;
        if !(0..366).contains(&(end - start).num_days()) {
            return Err(error("输入", "日期范围须为连续的 1 至 366 天"));
        }
        calendar_days(&self.connection, &query.country, &query.start, &query.end)
    }

    pub(crate) fn set_calendar_override(
        &mut self,
        request: CalendarOverride,
    ) -> Result<CalendarDay, StorageError> {
        validate_country(&request.country)?;
        business_date(&request.day)?;
        let tx = self.connection.transaction()?;
        match request.status.as_str() {
            "default" => tx.execute(
                "DELETE FROM calendar_day_override WHERE country=?1 AND day=?2",
                params![request.country, request.day],
            )?,
            "workday" | "holiday" => tx.execute(
                "INSERT INTO calendar_day_override(country,day,status) VALUES (?1,?2,?3)
                 ON CONFLICT(country,day) DO UPDATE SET status = excluded.status",
                params![request.country, request.day, request.status],
            )?,
            _ => return Err(error("输入", "请选择工作日、假日或恢复国家日历")),
        };
        let day = calendar_days(&tx, &request.country, &request.day, &request.day)?
            .pop()
            .expect("the date series includes its start");
        tx.commit()?;
        Ok(day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{JournalDraft, JournalKey};
    use std::path::Path;

    fn query(country: &str, start: &str, end: &str) -> CalendarQuery {
        CalendarQuery {
            country: country.into(),
            start: start.into(),
            end: end.into(),
        }
    }

    fn mark(store: &mut Store, country: &str, day: &str, status: &str) -> CalendarDay {
        store
            .set_calendar_override(CalendarOverride {
                country: country.into(),
                day: day.into(),
                status: status.into(),
            })
            .unwrap()
    }

    #[test]
    fn calendar_distinguishes_adjusted_days_weekends_and_missing_rows() {
        let store = Store::open(Path::new(":memory:")).unwrap();
        store
            .connection
            .execute(
                "DELETE FROM calendar_day WHERE country='CN' AND day='2024-02-17'",
                [],
            )
            .unwrap();
        let days = store
            .get_calendar_days(query("CN", "2024-02-16", "2024-02-24"))
            .unwrap();
        assert_eq!(days.len(), 9);
        assert_eq!(days[0].day_kind, "holiday");
        assert!(!days[0].source_version.is_empty());
        assert_eq!(days[1].effective_kind, "unknown");
        assert_eq!(days[2].effective_kind, "workday");
        assert_eq!(days[3].day_kind, "ordinary");
        assert_eq!(days[8].day_kind, "weekend");
    }

    #[test]
    fn overrides_survive_restart_stay_local_and_preserve_journals() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("wisenote.sqlite3");
        let day = "2024-10-01";
        let mut store = Store::open(&file).unwrap();
        let entry = store
            .create(JournalDraft {
                entry_date: day.into(),
                title: "补记".into(),
                body: String::new(),
            })
            .unwrap();
        let marked = mark(&mut store, "CN", day, "workday");
        assert_eq!(
            (marked.day_kind.as_str(), marked.effective_kind.as_str()),
            ("holiday", "workday")
        );
        let us = mark(&mut store, "US", day, "holiday");
        assert_eq!(us.day_kind, "ordinary");
        drop(store);
        let mut reopened = Store::open(&file).unwrap();
        assert_eq!(
            reopened.get_calendar_days(query("CN", day, day)).unwrap()[0].override_status,
            "workday"
        );
        let restored = mark(&mut reopened, "CN", day, "default");
        assert_eq!(
            (
                restored.effective_kind.as_str(),
                restored.override_status.as_str()
            ),
            ("holiday", "default")
        );
        assert_eq!(
            reopened.get_calendar_days(query("US", day, day)).unwrap()[0].effective_kind,
            "holiday"
        );
        assert_eq!(
            mark(&mut reopened, "US", day, "default").effective_kind,
            "ordinary"
        );
        assert_eq!(
            reopened
                .get(JournalKey {
                    entry_date: day.into(),
                    id: entry.id
                })
                .unwrap()
                .title,
            "补记"
        );
    }

    #[test]
    fn unpublished_year_can_be_marked_and_reset_at_both_calendar_limits() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        for day in ["0001-01-01", "9999-12-31"] {
            assert_eq!(
                store.get_calendar_days(query("JP", day, day)).unwrap()[0].day_kind,
                "unknown"
            );
            assert_eq!(
                mark(&mut store, "JP", day, "holiday").effective_kind,
                "holiday"
            );
            assert_eq!(
                mark(&mut store, "JP", day, "workday").effective_kind,
                "workday"
            );
            assert_eq!(
                mark(&mut store, "JP", day, "default").effective_kind,
                "unknown"
            );
        }
    }

    #[test]
    fn invalid_ranges_countries_and_overrides_leave_data_intact() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        for request in [
            query("cn", "2024-01-01", "2024-01-01"),
            query("CN", "2024-02-30", "2024-03-01"),
            query("US", "2024-03-01", "2024-02-29"),
            query("JP", "2024-01-01", "2025-01-01"),
        ] {
            assert!(store.get_calendar_days(request).is_err());
        }
        assert_eq!(
            store
                .get_calendar_days(query("JP", "2024-01-01", "2024-12-31"))
                .unwrap()
                .len(),
            366
        );
        for (country, day, status) in [
            ("US", "2024-02-30", "workday"),
            ("XX", "2024-02-29", "holiday"),
            ("CN", "2024-01-01", "bad"),
        ] {
            assert!(
                store
                    .set_calendar_override(CalendarOverride {
                        country: country.into(),
                        day: day.into(),
                        status: status.into()
                    })
                    .is_err()
            );
        }
        let count: i64 = store
            .connection
            .query_row("SELECT count(*) FROM calendar_day_override", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(count, 0);
    }
}
