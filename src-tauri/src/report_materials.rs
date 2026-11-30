use crate::calendar::calendar_days;
use crate::database::{Store, error};
use crate::models::{Preferences, ReportKey, StorageError};
use chrono::{Datelike, Days, Months, NaiveDate, Weekday};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::time::SystemTime;

pub(crate) struct ReportMaterials {
    pub material: String,
    pub(super) country: String,
    pub(super) zone: String,
    pub(super) cutoff: String,
    pub(super) covered_dates: BTreeSet<String>,
}

fn zone_error(cause: jiff::Error) -> StorageError {
    error("报告时区", cause.to_string())
}

fn local_day(now: SystemTime, zone: &TimeZone) -> Result<NaiveDate, StorageError> {
    let date = Timestamp::try_from(now)
        .map_err(zone_error)?
        .to_zoned(zone.clone())
        .date();
    Ok(
        NaiveDate::from_ymd_opt(date.year().into(), date.month() as u32, date.day() as u32)
            .expect("jiff and chrono share Gregorian dates"),
    )
}

fn midnight(day: NaiveDate, zone: &TimeZone) -> Result<i64, StorageError> {
    let date =
        Date::new(day.year() as i16, day.month() as i8, day.day() as i8).map_err(zone_error)?;
    Ok(date
        .to_zoned(zone.clone())
        .map_err(zone_error)?
        .timestamp()
        .as_millisecond())
}

struct Sources<'a> {
    db: &'a Connection,
    prefs: &'a Preferences,
    zone: TimeZone,
    calendar: BTreeMap<String, String>,
}

#[derive(Serialize)]
struct WorkOutput {
    name: String,
    description: String,
    dates: Vec<String>,
}

#[derive(Default)]
struct Selection {
    entries: Vec<Value>,
    // A schedule spanning several fallback days is one piece of work.
    outputs: BTreeMap<i64, WorkOutput>,
    covered: BTreeSet<String>,
    unknown: BTreeSet<String>,
}

impl Selection {
    fn add_date(&mut self, day: String, calendar: &BTreeMap<String, String>) {
        if calendar[&day] == "unknown" {
            self.unknown.insert(day.clone());
        }
        self.covered.insert(day);
    }

    // Reuse an indivisible HTML snapshot only if its entire coverage fits
    // the current local period and calendar. Older/incomplete metadata falls back.
    fn select_snapshot(
        &mut self,
        sources: &Sources,
        kind: &str,
        start: NaiveDate,
        end: NaiveDate,
    ) -> Result<bool, StorageError> {
        let first = start.to_string();
        let last = end.to_string();
        let snapshot: Option<(String, String, String)> = sources.db.query_row(
            "SELECT html, covered_dates, cutoff FROM report
             WHERE kind=?1 AND period_start=?2 AND country=?3 AND zone=?4 AND cutoff BETWEEN ?2 AND ?5",
            params![kind, first, sources.prefs.country, sources.prefs.zone, last],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        ).optional()?;
        let Some((html, dates, cutoff)) = snapshot else {
            return Ok(false);
        };
        let Ok(covered) = serde_json::from_str::<Vec<String>>(&dates) else {
            return Ok(false);
        };
        if !sources.calendar.contains_key(&cutoff)
            || covered.is_empty()
            || !covered.iter().all(|d| {
                d >= &first
                    && d <= &cutoff
                    && sources.calendar.get(d).is_some_and(|k| k != "holiday")
            })
        {
            return Ok(false);
        }
        self.entries.push(json!({"kind":kind, "periodStart":first, "cutoff":cutoff, "dates":covered, "html":html}));
        for day in covered {
            self.add_date(day, &sources.calendar);
        }
        Ok(true)
    }

    fn select_base(
        &mut self,
        sources: &Sources,
        date: NaiveDate,
        day: String,
    ) -> Result<(), StorageError> {
        let mut journals = sources.db.prepare_cached(
            "SELECT title,body FROM journal_entry WHERE entry_date=?1 ORDER BY id",
        )?;
        let entries = journals
            .query_map([&day], |row| {
                Ok(json!({"title":row.get::<_, String>(0)?, "body":row.get::<_, String>(1)?}))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut used = !entries.is_empty();
        if used {
            self.entries
                .push(json!({"kind":"journals","date":day,"entries":entries}));
        }
        let from = midnight(date, &sources.zone)?;
        let until = midnight(date + Days::new(1), &sources.zone)?;
        let mut outputs = sources.db.prepare_cached(
            "SELECT id,name,description FROM schedule
             WHERE is_cancelled=0 AND counts_as_output=1 AND starts_at<?2 AND ends_at>?1 ORDER BY starts_at,id"
        )?;
        let mut rows = outputs.query(params![from, until])?;
        while let Some(row) = rows.next()? {
            self.outputs
                .entry(row.get(0)?)
                .or_insert(WorkOutput {
                    name: row.get(1)?,
                    description: row.get(2)?,
                    dates: Vec::new(),
                })
                .dates
                .push(day.clone());
            used = true;
        }
        if used {
            self.add_date(day, &sources.calendar);
        }
        Ok(())
    }

    fn finish(
        self,
        prefs: &Preferences,
        cutoff: NaiveDate,
    ) -> Result<ReportMaterials, StorageError> {
        if !self.unknown.is_empty() {
            let dates: Vec<_> = self.unknown.into_iter().collect();
            return Err(StorageError {
                source: "日历".into(),
                message: format!(
                    "{} 以下日期缺少日历数据，请在日期详情标记工作日或假日：{}",
                    prefs.country,
                    dates.join("、")
                ),
                affected_dates: Some(dates),
            });
        }
        if self.covered.is_empty() {
            return Err(error("报告素材", "该周期没有可用于生成报告的素材"));
        }
        let cutoff = cutoff.to_string();
        let material = json!({
            "cutoff":cutoff, "sources":self.entries,
            "workOutputs":self.outputs.into_values().collect::<Vec<_>>(),
        })
        .to_string();
        Ok(ReportMaterials {
            material,
            country: prefs.country.clone(),
            zone: prefs.zone.clone(),
            cutoff,
            covered_dates: self.covered,
        })
    }
}

fn period_end(kind: &str, start: NaiveDate) -> NaiveDate {
    match kind {
        "month" => start + Months::new(1) - Days::new(1),
        "week" => start + Days::new(6),
        _ => start,
    }
}

impl Store {
    pub(crate) fn report_materials(
        &mut self,
        key: &ReportKey,
        start: NaiveDate,
        prefs: &Preferences,
        now: SystemTime,
    ) -> Result<ReportMaterials, StorageError> {
        let zone = TimeZone::get(&prefs.zone).map_err(zone_error)?;
        let end = period_end(&key.kind, start);
        let cutoff = end.min(local_day(now, &zone)?);
        if cutoff < start {
            return Err(error("报告周期", "所选报告周期尚未开始"));
        }
        let tx = self.connection.transaction()?;
        let calendar = calendar_days(&tx, &prefs.country, &key.period_start, &cutoff.to_string())?
            .into_iter()
            .map(|day| (day.day, day.effective_kind))
            .collect();
        let sources = Sources {
            db: &tx,
            prefs,
            zone,
            calendar,
        };
        let mut selection = Selection::default();
        for date in start.iter_days().take_while(|day| *day <= cutoff) {
            if key.kind == "month" && date.weekday() == Weekday::Sun {
                let saturday = date + Days::new(6);
                if saturday <= end {
                    selection.select_snapshot(&sources, "week", date, saturday.min(cutoff))?;
                }
            }
            let day = date.to_string();
            if selection.covered.contains(&day) || sources.calendar[&day] == "holiday" {
                continue;
            }
            if key.kind != "day" && selection.select_snapshot(&sources, "day", date, date)? {
                continue;
            }
            selection.select_base(&sources, date, day)?;
        }
        tx.commit()?;
        selection.finish(prefs, cutoff)
    }
}

#[cfg(test)]
#[path = "report_materials_tests.rs"]
mod tests;
