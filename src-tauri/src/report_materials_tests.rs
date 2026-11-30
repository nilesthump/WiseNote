use super::*;
use crate::models::{CalendarOverride, JournalDraft};
use std::path::Path;

fn store() -> Store {
    Store::open(Path::new(":memory:")).unwrap()
}

fn key(kind: &str, start: &str) -> ReportKey {
    ReportKey {
        kind: kind.into(),
        period_start: start.into(),
    }
}

fn select(
    store: &mut Store,
    key: &ReportKey,
    prefs: &Preferences,
    instant: &str,
) -> Result<ReportMaterials, StorageError> {
    store.report_materials(
        key,
        key.period_start.parse().unwrap(),
        prefs,
        instant.parse::<Timestamp>().unwrap().into(),
    )
}

fn journal(store: &mut Store, day: &str, title: &str) {
    store
        .create(JournalDraft {
            entry_date: day.into(),
            title: title.into(),
            body: String::new(),
        })
        .unwrap();
}

fn generate_fixture(store: &mut Store, key: &ReportKey, instant: &str, html: &str) -> i64 {
    let selected = select(store, key, &Preferences::default(), instant).unwrap();
    store.save_report(key, &selected, html).unwrap()
}

#[test]
fn month_reuses_partial_weeks_and_fills_only_uncovered_days_within_month() {
    let mut db = store();
    let prefs = Preferences::default();
    for (date, title) in [
        ("2026-11-30", "November only"),
        ("2026-12-01", "Tuesday raw"),
        ("2026-12-06", "Sunday raw"),
        ("2026-12-07", "Monday raw"),
        ("2026-12-11", "Friday raw"),
        ("2026-12-12", "Saturday raw"),
    ] {
        journal(&mut db, date, title);
    }
    generate_fixture(
        &mut db,
        &key("week", "2026-11-29"),
        "2026-12-31T12:00Z",
        "cross month",
    );
    generate_fixture(
        &mut db,
        &key("day", "2026-12-01"),
        "2026-12-31T12:00Z",
        "Tuesday HTML",
    );
    generate_fixture(
        &mut db,
        &key("week", "2026-12-06"),
        "2026-12-10T12:00Z",
        "partial week HTML",
    );
    generate_fixture(
        &mut db,
        &key("day", "2026-12-11"),
        "2026-12-31T12:00Z",
        "Friday HTML",
    );
    let month = key("month", "2026-12-01");
    let text = select(&mut db, &month, &prefs, "2026-12-31T12:00Z")
        .unwrap()
        .material;
    for expected in [
        "partial week HTML",
        "Tuesday HTML",
        "Friday HTML",
        "Saturday raw",
    ] {
        assert_eq!(text.matches(expected).count(), 1, "{text}");
    }
    for excluded in [
        "cross month",
        "November only",
        "Tuesday raw",
        "Sunday raw",
        "Monday raw",
        "Friday raw",
    ] {
        assert!(!text.contains(excluded), "{text}");
    }
    let partial = select(&mut db, &month, &prefs, "2026-12-10T12:00Z").unwrap();
    assert_eq!(partial.cutoff, "2026-12-10");
    assert!(!partial.material.contains("Friday HTML"));
}

#[test]
fn region_holiday_and_unverifiable_coverage_force_finer_sources() {
    let mut db = store();
    let week = key("week", "2026-12-06");
    let month = key("month", "2026-12-01");
    let end = "2026-12-31T12:00Z";
    journal(&mut db, "2026-12-07", "Monday raw");
    journal(&mut db, "2026-12-08", "Tuesday raw");
    generate_fixture(&mut db, &week, end, "weekly snapshot");
    let japan = Preferences {
        country: "JP".into(),
        zone: "Asia/Tokyo".into(),
        ..Preferences::default()
    };
    let output = select(&mut db, &month, &japan, end).unwrap();
    assert!(output.material.contains("Monday raw") && !output.material.contains("weekly snapshot"));
    db.set_calendar_override(CalendarOverride {
        country: "CN".into(),
        day: "2026-12-07".into(),
        status: "holiday".into(),
    })
    .unwrap();
    let output = select(&mut db, &month, &Preferences::default(), end).unwrap();
    assert!(output.material.contains("Tuesday raw"));
    assert!(
        !output.material.contains("Monday raw") && !output.material.contains("weekly snapshot")
    );
    assert_eq!(
        db.read_report(&week).unwrap().unwrap().html,
        "weekly snapshot"
    );
    db.set_calendar_override(CalendarOverride {
        country: "CN".into(),
        day: "2026-12-07".into(),
        status: "default".into(),
    })
    .unwrap();
    db.connection
        .execute("UPDATE report SET covered_dates='[]'", [])
        .unwrap();
    let output = select(&mut db, &month, &Preferences::default(), end).unwrap();
    assert!(output.material.contains("Monday raw") && !output.material.contains("weekly snapshot"));
}

#[test]
fn outputs_use_region_midnights_through_dst_and_merge_multiday_schedule() {
    let mut db = store();
    let us = Preferences {
        country: "US".into(),
        zone: "America/New_York".into(),
        ..Preferences::default()
    };
    let insert = |name: &str, from: &str, until: &str, counts: bool, cancelled: bool| {
        db.connection.execute(
            "INSERT INTO schedule(name,description,starts_at,ends_at,counts_as_output,is_cancelled) VALUES (?1,'',?2,?3,?4,?5)",
            params![name,from.parse::<Timestamp>().unwrap().as_millisecond(),until.parse::<Timestamp>().unwrap().as_millisecond(),counts,cancelled],
        ).unwrap();
    };
    insert(
        "eligible",
        "2026-03-07T23:00Z",
        "2026-03-09T04:00Z",
        true,
        false,
    );
    insert(
        "cancelled",
        "2026-03-08T06:00Z",
        "2026-03-10T06:00Z",
        true,
        true,
    );
    insert(
        "unchecked",
        "2026-03-08T06:00Z",
        "2026-03-10T06:00Z",
        false,
        false,
    );
    let end = "2026-03-10T12:00Z";
    let day = select(&mut db, &key("day", "2026-03-08"), &us, end)
        .unwrap()
        .material;
    assert!(day.contains("eligible") && !day.contains("cancelled") && !day.contains("unchecked"));
    assert!(select(&mut db, &key("day", "2026-03-09"), &us, end).is_err());
    let month = select(&mut db, &key("month", "2026-03-01"), &us, end).unwrap();
    assert_eq!(
        month.covered_dates.into_iter().collect::<Vec<_>>(),
        ["2026-03-07", "2026-03-08"]
    );
    assert_eq!(month.material.matches("eligible").count(), 1);
    let early = select(
        &mut db,
        &key("week", "2026-03-01"),
        &us,
        "2026-03-08T02:00Z",
    )
    .unwrap();
    assert_eq!(early.cutoff, "2026-03-07");
    assert!(select(&mut db, &key("day", "2026-03-08"), &us, "2026-03-08T02:00Z").is_err());
}

#[test]
fn unknown_calendar_reports_only_affected_dates_until_manually_classified() {
    let mut db = store();
    let prefs = Preferences::default();
    let end = "2034-12-31T04:00Z";
    let month = key("month", "2034-12-01");
    journal(&mut db, "2034-12-10", "future work");
    journal(&mut db, "2034-12-13", "exclude me");
    let error = select(&mut db, &month, &prefs, end).err().unwrap();
    assert_eq!(error.affected_dates.unwrap(), ["2034-12-10", "2034-12-13"]);
    for (d, status) in [("2034-12-10", "workday"), ("2034-12-13", "holiday")] {
        db.set_calendar_override(CalendarOverride {
            country: "CN".into(),
            day: d.into(),
            status: status.into(),
        })
        .unwrap();
    }
    let data = select(&mut db, &month, &prefs, end).unwrap();
    assert!(data.material.contains("future work") && !data.material.contains("exclude me"));
}

#[test]
fn atomic_replacement_retains_last_successful_revision_after_failure_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("reports.sqlite3");
    let mut db = Store::open(&path).unwrap();
    let day = key("day", "2026-12-01");
    assert_eq!(db.report_revision(&day).unwrap(), None);
    journal(&mut db, "2026-12-01", "initial draft");
    let material = select(&mut db, &day, &Preferences::default(), "2026-12-01T10:00Z").unwrap();
    assert_eq!(db.save_report(&day, &material, "first HTML").unwrap(), 1);
    assert_eq!(db.save_report(&day, &material, "second HTML").unwrap(), 2);
    assert!(db.save_report(&day, &material, "").is_err());
    drop(db);
    let reopened = Store::open(&path).unwrap();
    let snapshot = reopened.read_report(&day).unwrap().unwrap();
    assert_eq!(
        (
            snapshot.html.as_str(),
            snapshot.revision,
            snapshot.cutoff.as_str()
        ),
        ("second HTML", 2, "2026-12-01")
    );
}
