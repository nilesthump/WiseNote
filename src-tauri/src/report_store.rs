use crate::database::Store;
use crate::models::{ReportKey, ReportSnapshot, StorageError};
use crate::report_materials::ReportMaterials;
use rusqlite::{OptionalExtension, params};

impl Store {
    pub(crate) fn report_revision(&self, key: &ReportKey) -> Result<Option<i64>, StorageError> {
        Ok(self
            .connection
            .query_row(
                "SELECT revision FROM report WHERE kind=?1 AND period_start=?2",
                params![key.kind, key.period_start],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub(crate) fn read_report(
        &self,
        key: &ReportKey,
    ) -> Result<Option<ReportSnapshot>, StorageError> {
        Ok(self.connection.query_row(
            "SELECT html, revision, generated_at, cutoff FROM report WHERE kind=?1 AND period_start=?2",
            params![key.kind, key.period_start],
            |row| Ok(ReportSnapshot {
                html: row.get(0)?, revision: row.get(1)?, generated_at: row.get(2)?, cutoff: row.get(3)?,
            }),
        ).optional()?)
    }

    pub(crate) fn save_report(
        &self,
        key: &ReportKey,
        materials: &ReportMaterials,
        html: &str,
    ) -> Result<i64, StorageError> {
        let dates =
            serde_json::to_string(&materials.covered_dates).expect("string dates serialize");
        Ok(self.connection.query_row(
            "INSERT INTO report(kind,period_start,html,generated_at,revision,country,zone,cutoff,covered_dates)
             VALUES (?1,?2,?3,strftime('%Y-%m-%dT%H:%M:%fZ','now'),1,?4,?5,?6,?7)
             ON CONFLICT(kind,period_start) DO UPDATE SET
                html=excluded.html, generated_at=excluded.generated_at, revision=report.revision+1,
                country=excluded.country, zone=excluded.zone, cutoff=excluded.cutoff, covered_dates=excluded.covered_dates
             RETURNING revision",
            params![key.kind, key.period_start, html, materials.country, materials.zone, materials.cutoff, dates],
            |row| row.get(0),
        )?)
    }
}
