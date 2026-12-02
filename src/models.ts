// Generated from openapi.yaml. Run pnpm models after editing the contract.

export interface ModelProfile {
  baseUrl: string;
  displayName: string;
  id: number;
  /**
   * missing、ready 或 unreadable
   */
  keyStatus: string;
  model: string;
  name: string;
  selected: boolean;
}

export interface NewModelProfile {
  /**
   * 免密时留空
   */
  apiKey: string;
  baseUrl: string;
  model: string;
  name: string;
}

export interface ModelProfileUpdate {
  baseUrl: string;
  id: number;
  model: string;
  name: string;
}

export interface ModelRequest {
  /**
   * day、week 或 month
   */
  kind: string;
  /**
   * 生成时的界面语言
   */
  language: string;
  /**
   * 已按本次报告周期选取的素材
   */
  material: string;
  periodStart: string;
}

export interface ReportKey {
  /**
   * day、week 或 month
   */
  kind: string;
  periodStart: string;
}

export interface ReportStatus {
  /**
   * 0 表示尚无版本
   */
  revision: number;
  running: boolean;
}

export interface ReportSnapshot {
  cutoff: string;
  generatedAt: string;
  html: string;
  revision: number;
}

export interface DataDirectory {
  path: string;
}

export interface Preferences {
  country: string;
  language: string;
  packs: LanguagePack[];
  zone: string;
}

export interface LanguagePack {
  locale: string;
  messages: { [key: string]: string };
  name: string;
}

export interface CalendarQuery {
  country: string;
  end: string;
  start: string;
}

export interface CalendarOverride {
  country: string;
  day: string;
  status: string;
}

export interface CalendarDay {
  country: string;
  day: string;
  dayKind: string;
  effectiveKind: string;
  label: string;
  overrideStatus: string;
  sourceVersion: string;
}

export interface AppInfo {
  name: string;
  version: string;
}

export interface JournalKey {
  /**
   * 选中日期，格式为 YYYY-MM-DD。
   */
  entryDate: string;
  id: number;
}

export interface JournalDraft {
  /**
   * 正文可以为空。
   */
  body: string;
  /**
   * 选中日期，格式为 YYYY-MM-DD。
   */
  entryDate: string;
  /**
   * 去除首尾空白后必填。
   */
  title: string;
}

export interface JournalEdit {
  /**
   * 正文可以为空。
   */
  body: string;
  /**
   * 选中日期，格式为 YYYY-MM-DD。
   */
  entryDate: string;
  id: number;
  /**
   * 去除首尾空白后必填。
   */
  title: string;
}

export interface JournalQuery {
  before?: JournalCursor;
  /**
   * 选中日期，格式为 YYYY-MM-DD。
   */
  entryDate: string;
  /**
   * 匹配当日标题或正文，空字符串匹配所有标题。
   */
  search: string;
}

export interface JournalCursor {
  /**
   * UTC 时间戳。
   */
  createdAt: string;
  id: number;
}

export interface JournalEntry {
  /**
   * 正文可以为空。
   */
  body: string;
  /**
   * UTC 时间戳。
   */
  createdAt: string;
  /**
   * 选中日期，格式为 YYYY-MM-DD。
   */
  entryDate: string;
  id: number;
  /**
   * 去除首尾空白后必填。
   */
  title: string;
  /**
   * UTC 时间戳。
   */
  updatedAt: string;
}

export interface JournalPage {
  entries: JournalSummary[];
  hasMore: boolean;
}

export interface JournalSummary {
  /**
   * UTC 时间戳。
   */
  createdAt: string;
  /**
   * 选中日期，格式为 YYYY-MM-DD。
   */
  entryDate: string;
  id: number;
  /**
   * 去除首尾空白后必填。
   */
  title: string;
}

export interface StorageError {
  affectedDates?: string[];
  message: string;
  source: string;
}

export interface ScheduleDraft {
  countsAsOutput: boolean;
  description: string;
  /**
   * UTC Unix 毫秒时间戳。
   */
  endsAt: number;
  /**
   * 去除首尾空白后必填。
   */
  name: string;
  /**
   * UTC Unix 毫秒时间戳。
   */
  startsAt: number;
}

export interface ScheduleEdit {
  countsAsOutput: boolean;
  description: string;
  /**
   * UTC Unix 毫秒时间戳。
   */
  endsAt: number;
  id: number;
  /**
   * 去除首尾空白后必填。
   */
  name: string;
  /**
   * UTC Unix 毫秒时间戳。
   */
  startsAt: number;
}

export interface ScheduleCancellation {
  id: number;
  isCancelled: boolean;
}

export interface ScheduleQuery {
  /**
   * UTC Unix 毫秒时间戳。
   */
  from?: number;
  /**
   * UTC Unix 毫秒时间戳。
   */
  now: number;
  offset: number;
  search: string;
  /**
   * UTC Unix 毫秒时间戳。
   */
  until?: number;
}

export interface ScheduleRange {
  /**
   * UTC Unix 毫秒时间戳。
   */
  from: number;
  /**
   * UTC Unix 毫秒时间戳。
   */
  until: number;
}

export interface SchedulePage {
  entries: ScheduleEntry[];
  hasMore: boolean;
}

export interface ScheduleEntry {
  countsAsOutput: boolean;
  description: string;
  /**
   * UTC Unix 毫秒时间戳。
   */
  endsAt: number;
  id: number;
  isCancelled: boolean;
  /**
   * 去除首尾空白后必填。
   */
  name: string;
  /**
   * UTC Unix 毫秒时间戳。
   */
  startsAt: number;
}
