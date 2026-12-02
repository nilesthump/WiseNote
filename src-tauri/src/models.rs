// Generated from openapi.yaml. Run pnpm models after editing the contract.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelProfile {
    pub base_url: String,

    pub display_name: String,

    pub id: i64,

    /// missing、ready 或 unreadable
    pub key_status: String,

    pub model: String,

    pub name: String,

    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewModelProfile {
    /// 免密时留空
    pub api_key: String,

    pub base_url: String,

    pub model: String,

    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelProfileUpdate {
    pub base_url: String,

    pub id: i64,

    pub model: String,

    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelRequest {
    /// day、week 或 month
    pub kind: String,

    /// 生成时的界面语言
    pub language: String,

    /// 已按本次报告周期选取的素材
    pub material: String,

    pub period_start: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportKey {
    /// day、week 或 month
    pub kind: String,

    pub period_start: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportStatus {
    /// 0 表示尚无版本
    pub revision: i64,

    pub running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportSnapshot {
    pub cutoff: String,

    pub generated_at: String,

    pub html: String,

    pub revision: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataDirectory {
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preferences {
    pub country: String,

    pub language: String,

    pub packs: Vec<LanguagePack>,

    pub zone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguagePack {
    pub locale: String,

    pub messages: HashMap<String, String>,

    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarQuery {
    pub country: String,

    pub end: String,

    pub start: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarOverride {
    pub country: String,

    pub day: String,

    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarDay {
    pub country: String,

    pub day: String,

    pub day_kind: String,

    pub effective_kind: String,

    pub label: String,

    pub override_status: String,

    pub source_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppInfo {
    pub name: String,

    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalKey {
    /// 选中日期，格式为 YYYY-MM-DD。
    pub entry_date: String,

    pub id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalDraft {
    /// 正文可以为空。
    pub body: String,

    /// 选中日期，格式为 YYYY-MM-DD。
    pub entry_date: String,

    /// 去除首尾空白后必填。
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEdit {
    /// 正文可以为空。
    pub body: String,

    /// 选中日期，格式为 YYYY-MM-DD。
    pub entry_date: String,

    pub id: i64,

    /// 去除首尾空白后必填。
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalQuery {
    pub before: Option<JournalCursor>,

    /// 选中日期，格式为 YYYY-MM-DD。
    pub entry_date: String,

    /// 匹配当日标题或正文，空字符串匹配所有标题。
    pub search: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalCursor {
    /// UTC 时间戳。
    pub created_at: String,

    pub id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntry {
    /// 正文可以为空。
    pub body: String,

    /// UTC 时间戳。
    pub created_at: String,

    /// 选中日期，格式为 YYYY-MM-DD。
    pub entry_date: String,

    pub id: i64,

    /// 去除首尾空白后必填。
    pub title: String,

    /// UTC 时间戳。
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalPage {
    pub entries: Vec<JournalSummary>,

    pub has_more: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalSummary {
    /// UTC 时间戳。
    pub created_at: String,

    /// 选中日期，格式为 YYYY-MM-DD。
    pub entry_date: String,

    pub id: i64,

    /// 去除首尾空白后必填。
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageError {
    pub affected_dates: Option<Vec<String>>,

    pub message: String,

    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleDraft {
    pub counts_as_output: bool,

    pub description: String,

    /// UTC Unix 毫秒时间戳。
    pub ends_at: i64,

    /// 去除首尾空白后必填。
    pub name: String,

    /// UTC Unix 毫秒时间戳。
    pub starts_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleEdit {
    pub counts_as_output: bool,

    pub description: String,

    /// UTC Unix 毫秒时间戳。
    pub ends_at: i64,

    pub id: i64,

    /// 去除首尾空白后必填。
    pub name: String,

    /// UTC Unix 毫秒时间戳。
    pub starts_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleCancellation {
    pub id: i64,

    pub is_cancelled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleQuery {
    /// UTC Unix 毫秒时间戳。
    pub from: Option<i64>,

    /// UTC Unix 毫秒时间戳。
    pub now: i64,

    pub offset: i64,

    pub search: String,

    /// UTC Unix 毫秒时间戳。
    pub until: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleRange {
    /// UTC Unix 毫秒时间戳。
    pub from: i64,

    /// UTC Unix 毫秒时间戳。
    pub until: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchedulePage {
    pub entries: Vec<ScheduleEntry>,

    pub has_more: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleEntry {
    pub counts_as_output: bool,

    pub description: String,

    /// UTC Unix 毫秒时间戳。
    pub ends_at: i64,

    pub id: i64,

    pub is_cancelled: bool,

    /// 去除首尾空白后必填。
    pub name: String,

    /// UTC Unix 毫秒时间戳。
    pub starts_at: i64,
}
