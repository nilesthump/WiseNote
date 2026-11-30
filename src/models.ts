// Generated from openapi.yaml. Run pnpm models after editing the contract.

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

export interface JournalError {
  message: string;
  source: string;
}
