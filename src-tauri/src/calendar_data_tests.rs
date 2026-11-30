use crate::database::Store;
use rusqlite::OptionalExtension;
use std::path::Path;

#[test]
fn published_years_have_a_row_for_every_calendar_date() {
    let store = Store::open(Path::new(":memory:")).unwrap();
    for (country, last_year) in [("CN", 2027), ("JP", 2027), ("US", 2030)] {
        let mut query = store
            .connection
            .prepare(
                "SELECT substr(day, 1, 4), min(day), max(day), count(*) FROM calendar_day
             WHERE country = ?1 GROUP BY substr(day, 1, 4) ORDER BY 1",
            )
            .unwrap();
        let years: Vec<_> = query
            .query_map([country], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(years.len(), last_year - 2020 + 1);
        for (year, (text, first, last, count)) in (2020..=last_year).zip(years) {
            assert_eq!(text, year.to_string());
            assert_eq!(first, format!("{year}-01-01"));
            assert_eq!(last, format!("{year}-12-31"));
            assert_eq!(count, if year.is_multiple_of(4) { 366 } else { 365 });
        }
    }
}

#[test]
fn published_exceptions_include_substitutions_and_preserve_ordinary_weekends() {
    let store = Store::open(Path::new(":memory:")).unwrap();
    for (country, day, expected) in [
        ("CN", "2020-02-01", "holiday"), // Extended Spring Festival
        ("CN", "2020-02-03", "ordinary"),
        ("CN", "2022-12-31", "holiday"), // From the following year's announcement
        ("CN", "2024-02-09", "ordinary"), // Encouraged leave, not a nationwide holiday
        ("CN", "2027-01-31", "workday"),
        ("CN", "2027-02-13", "holiday"),
        ("CN", "2027-02-14", "workday"),
        ("CN", "2027-02-20", "ordinary"),
        ("JP", "2020-07-24", "holiday"), // Olympics
        ("JP", "2021-08-09", "holiday"),
        ("JP", "2021-08-11", "ordinary"),
        ("JP", "2026-09-22", "holiday"), // Between two national holidays
        ("JP", "2027-03-22", "holiday"),
        ("US", "2020-06-19", "ordinary"),
        ("US", "2021-06-18", "holiday"),
        ("US", "2021-06-19", "holiday"),
        ("US", "2021-12-31", "holiday"),
        ("US", "2022-01-01", "holiday"),
        ("US", "2021-01-20", "ordinary"), // Inauguration Day is regional
        ("US", "2030-11-28", "holiday"),
    ] {
        let kind: String = store
            .connection
            .query_row(
                "SELECT day_kind FROM calendar_day WHERE country = ?1 AND day = ?2",
                [country, day],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(kind, expected, "{country} {day}");
    }
    for (country, day) in [
        ("CN", "2028-01-01"),
        ("JP", "2028-01-01"),
        ("US", "2031-01-01"),
    ] {
        let row = store
            .connection
            .query_row(
                "SELECT 1 FROM calendar_day WHERE country = ?1 AND day = ?2",
                [country, day],
                |_| Ok(()),
            )
            .optional()
            .unwrap();
        assert!(row.is_none(), "{country} {day}");
    }
}
