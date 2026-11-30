// Generated from openapi.yaml. Run pnpm models after editing the contract.
use serde::{Deserialize, Serialize};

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
pub struct JournalError {
    pub message: String,

    pub source: String,
}
