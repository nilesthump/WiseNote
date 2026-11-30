use crate::database::{business_date, error};
use crate::llm::LlmTransport;
use crate::models::{ModelRequest, StorageError};
use crate::preferences::SettingsFile;
use chrono::{Datelike, NaiveDate, Weekday};
use tauri::State;

pub(crate) fn check_period(kind: &str, start: &str) -> Result<NaiveDate, StorageError> {
    let day = business_date(start)?;
    match kind {
        "day" => Ok(day),
        "week" if day.weekday() == Weekday::Sun => Ok(day),
        "month" if day.day() == 1 => Ok(day),
        "week" => Err(error("报告周期", "周报须从周日开始")),
        "month" => Err(error("报告周期", "月报须从每月第一天开始")),
        _ => Err(error("报告周期", "无法识别报告类型")),
    }
}

#[tauri::command]
pub(crate) async fn request_model_html(
    transport: State<'_, LlmTransport>,
    file: State<'_, SettingsFile>,
    request: ModelRequest,
) -> Result<String, StorageError> {
    check_period(&request.kind, &request.period_start)?;
    if request.material.trim().is_empty() {
        return Err(error("报告素材", "该周期没有可用于生成报告的素材"));
    }
    transport
        .generate(
            (request.kind, request.period_start),
            file.model_config()?,
            request.language,
            request.material,
        )
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_keys_use_the_business_day_sunday_or_month_start() {
        assert!(check_period("day", "2026-12-03").is_ok());
        assert!(check_period("week", "2026-11-29").is_ok());
        assert!(check_period("month", "2026-12-01").is_ok());
        for (kind, start) in [
            ("week", "2026-11-30"),
            ("month", "2026-12-03"),
            ("day", "2026-11-31"),
            ("year", "2026-01-01"),
        ] {
            assert!(check_period(kind, start).is_err());
        }
    }
}
