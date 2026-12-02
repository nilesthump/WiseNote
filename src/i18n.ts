import { preferencesEnglish } from "./preferencesEnglish.ts";

// The Simplified Chinese UI copy is also the stable key in local JSON packs.
export const english: Readonly<Record<string, string>> = {
  ...preferencesEnglish,
  智记: "WiseNote",
  "智记 · WiseNote": "WiseNote",
  智记提示: "WiseNote notification",
  点击关闭提示: "Dismiss notification",
  无法定位主窗口所在的显示器:
    "Could not locate the display containing the main window",
  "请在桌面应用中打开独立窗口。": "Open this window in the desktop app.",
  最小化: "Minimize",
  最大化: "Maximize",
  还原: "Restore",
  关闭: "Close",
  窗口控制: "Window controls",
  "窗口操作失败 · {error}": "Window operation failed · {error}",
  主导航: "Main navigation",
  新增日程: "New event",
  查看日程: "Events",
  查看月报: "Monthly reports",
  设置: "Settings",
  年历: "Year calendar",
  日历: "Calendar",
  "{month} 日历": "Calendar for {month}",
  上一个月: "Previous month",
  下一个月: "Next month",
  上一年: "Previous year",
  下一年: "Next year",
  选择月份: "Choose month",
  选择年份: "Choose year",
  周报: "Weekly report",
  日报: "Daily report",
  月报: "Monthly report",
  生成周报: "Generate weekly report",
  生成月报: "Generate monthly report",
  查看日报: "View daily report",
  查看周报: "View weekly report",
  重新生成: "Regenerate",
  重新生成日报: "Regenerate daily report",
  "重新生成{report}？": "Regenerate {report}?",
  确认: "Confirm",
  生成中: "Generating",
  "{period}{report}生成中": "Generating {report} for {period}",
  "{period} {report}": "{period} {report}",
  "{page} · {date}": "{page} · {date}",
  "{date} · {message}": "{date} · {message}",
  "新{report}已生成，刷新以更新": "A new {report} is ready. Refresh to update.",
  "标记日期 {date}": "Set day status for {date}",
  "取数截止 {date} · 第 {revision} 版": "Through {date} · Revision {revision}",
  刷新: "Refresh",
  报告: "Report",
  报告素材: "Report sources",
  报告时区: "Report time zone",
  报告周期: "Report period",
  该周期尚无已生成的报告: "There is no saved report for this period.",
  该周期没有可用于生成报告的素材:
    "There are no eligible sources for this period.",
  "{country} 以下日期缺少日历数据，请在日期详情标记工作日或假日：{dates}":
    "Calendar data is missing for {country}. Mark these dates as workdays or holidays in Day details: {dates}",
  周报须从周日开始: "A weekly report must start on Sunday.",
  月报须从每月第一天开始:
    "A monthly report must start on the first day of the month.",
  无法识别报告类型: "Unknown report type.",
  无法初始化模型连接: "Could not initialize the model connection.",
  所选报告周期尚未开始: "The selected report period has not started.",
  报告任务已中止: "Report generation was interrupted.",
  "模型未返回可用的 HTML 报告": "The model did not return readable HTML.",
  "去掉 Markdown 围栏，直接返回 HTML":
    "Remove the Markdown code fences and return the HTML directly.",
  离线阅读器中没有可见正文:
    "The report has no visible text in the offline reader.",
  "报告内容不是完整的 HTML": "The report does not contain complete HTML.",
  "网络异常，已自动重试 3 次":
    "The network request failed after 3 automatic retries.",
  "模型端点返回了无效 SSE 事件":
    "The model endpoint sent an invalid SSE event.",
  "模型输出已截断，请缩短素材或更换模型":
    "The model output was truncated. Shorten the source material or switch models.",
  模型端点过滤了输出: "The model endpoint filtered the output.",
  "模型输出超过 256K tokens": "The model output exceeded 256K tokens.",
  "输入上下文过长，输入为 {tokens} tokens，超过有效输入上限 {limit} tokens":
    "The input contains {tokens} tokens and exceeds the effective limit of {limit} tokens.",
  日程详情: "Event details",
  "日程详情 · {name}": "Event details · {name}",
  年份: "Year",
  确定: "OK",
  取消: "Cancel",
  日期详情: "Day details",
  "删除这条日志？": "Delete this journal entry?",
  确认删除: "Delete",
  已删除日志: "Entry deleted",
  搜索日志: "Search entries",
  搜索标题或正文: "Search title or body",
  新增日志: "New entry",
  生成日报: "Generate daily report",
  日志详情: "Entry details",
  成功新增日志: "Entry created",
  已保存更改: "Changes saved",
  "日志已保存，请关闭窗口。 {error}":
    "Entry saved. Please close this window. {error}",
  重新读取: "Reload",
  "正在读取日志…": "Loading entries…",
  日志标题: "Entry title",
  "正文（可选）": "Body (optional)",
  "正在保存…": "Saving…",
  提交日志: "Save entry",
  提交更改: "Save changes",
  "删除“{title}”": "Delete “{title}”",
  没有匹配的日志: "No matching entries",
  当日暂无日志: "No entries for this day",
  显示更多: "Show more",
  日程名称不能为空: "Enter an event name",
  "{error}，请重试": "{error}. Please try again",
  成功修改日程: "Event updated",
  成功新增日程: "Event created",
  "日程已保存，请关闭窗口。": "Event saved. Please close this window.",
  "{message} {error}": "{message} {error}",
  成功恢复日程: "Event restored",
  成功取消日程: "Event cancelled",
  日程名称: "Event name",
  起止时间: "Start and end",
  开始时间: "Start time",
  结束时间: "End time",
  "日程概述（可选）": "Description (optional)",
  计入工作产出: "Include in work output",
  提交日程: "Save event",
  恢复日程: "Restore event",
  取消日程: "Cancel event",
  "正在读取日程…": "Loading events…",
  没有匹配的日程: "No matching events",
  搜索日程: "Search events",
  名称或概述: "Name or description",
  起始日期: "Start date",
  结束日期: "End date",
  结束日期须在起始日期当天或之后: "End date must be on or after the start date",
  年: "year",
  月: "month",
  日: "day",
  时: "hour",
  分: "minute",
  "{title}{field}": "{title} ({field})",
  "{title}选择器": "{title} picker",
  "请填写完整的开始和结束时间。": "Enter both the start and end times.",
  "开始时间无效，请检查日期和当地时间。":
    "Invalid start time. Check the date and local time.",
  "结束时间无效，请检查日期和当地时间。":
    "Invalid end time. Check the date and local time.",
  "开始时间须早于结束时间。": "Start time must be before end time.",
  已取消: "Cancelled",
  已结束: "Ended",
  正常: "Scheduled",
  "{operation}失败 · {error}": "{operation} failed · {error}",
  "{source} · {detail}": "{source} · {detail}",
  HTTP: "HTTP",
  LLM: "LLM",
  DPAPI: "DPAPI",
  Windows: "Windows",
  SQLite: "SQLite",
  TOML: "TOML",
  settings: "settings",
  filesystem: "filesystem",
  "language pack": "language pack",
  查询日志列表: "Search entries",
  读取日志: "Read entry",
  修改日志: "Update entry",
  删除日志: "Delete entry",
  读取日程: "Read event",
  修改日程: "Update event",
  查询日程列表: "Search events",
  读取日历日程: "Load calendar events",
  输入: "Input",
  日志标题不能为空: "Enter an entry title",
  "日志 ID 必须为正整数": "The entry ID must be a positive integer",
  "请选择有效日期（YYYY-MM-DD）": "Choose a valid date (YYYY-MM-DD)",
  所选记录已不存在: "The selected record no longer exists",
  无法识别已有数据库版本: "Unrecognized database version",
  已有数据库缺少版本信息: "The existing database has no version information.",
};

let locale = "zh-CN";
let messages: Readonly<Record<string, string>> = {};
const formats = {
  weekday: { weekday: "long" },
  shortWeekday: { weekday: "short" },
  month: { month: "short" },
} as const;
const formatters = new Map<keyof typeof formats, Intl.DateTimeFormat>();

export function setLanguage(
  selected: string,
  imported?: Readonly<Record<string, string>>,
) {
  if (selected !== locale) formatters.clear();
  locale = selected;
  messages = selected === "en" ? english : (imported ?? {});
}

export function t(key: string, values?: Record<string, string | number>) {
  const message = Object.hasOwn(messages, key) ? messages[key] : key;
  if (!values) return message;
  return message.replace(/\{(\w+)\}/g, (token, name: string) =>
    Object.hasOwn(values, name) ? String(values[name]) : token,
  );
}

export function translateEndpointError(message: string) {
  if (Object.hasOwn(messages, message)) return t(message);
  const budget =
    /^输入上下文过长，输入为 (\d+) tokens，超过有效输入上限 (\d+) tokens$/u.exec(
      message,
    );
  if (budget)
    return t(
      "输入上下文过长，输入为 {tokens} tokens，超过有效输入上限 {limit} tokens",
      {
        tokens: budget[1],
        limit: budget[2],
      },
    );
  const discovery = "获取模型列表失败，请填写模型名称。";
  const isDiscovery = message.startsWith(discovery);
  const reason = isDiscovery ? message.slice(discovery.length) : message;
  const http = /^(.*)（HTTP (\d{3})）$/u.exec(reason);
  const detail = http
    ? t("{detail}（HTTP {status}）", { detail: t(http[1]), status: http[2] })
    : t(reason);
  return isDiscovery
    ? t("获取模型列表失败，请填写模型名称。{detail}", { detail })
    : detail;
}

// IPC returns formatted diagnostics. Only match application-owned wording,
// leaving paths, dates and details from the OS untouched during interpolation.
const diagnosticPatterns = [
  [
    "{error}；清理迁移文件失败：{detail}",
    /^(?<error>.+)；清理迁移文件失败：(?<detail>.+)$/su,
  ],
  [
    "保存配置失败：{error}；恢复配置副本失败：{detail}",
    /^保存配置失败：(?<error>.+)；恢复配置副本失败：(?<detail>.+)$/su,
  ],
  ["配置文件缺失：{path}", /^配置文件缺失：(?<path>.+)$/su],
  [
    "{path} 第 {line} 行：{detail}",
    /^(?<path>.+) 第 (?<line>\d+) 行：(?<detail>.+)$/su,
  ],
  [
    "{path}：迁移副本校验失败，版本 {version}，完整性 {integrity}",
    /^(?<path>.+)：迁移副本校验失败，版本 (?<version>\d+)，完整性 (?<integrity>.+)$/su,
  ],
] as const;

export function translateDiagnostic(source: string, message: string) {
  if (source === "HTTP" || source === "LLM")
    return translateEndpointError(message);
  if (Object.hasOwn(messages, message)) return t(message);
  if (source === "日历") {
    const missing =
      /^(\w+) 以下日期缺少日历数据，请在日期详情标记工作日或假日：(.+)$/u.exec(
        message,
      );
    if (missing)
      return t(
        "{country} 以下日期缺少日历数据，请在日期详情标记工作日或假日：{dates}",
        {
          country: missing[1],
          dates: missing[2],
        },
      );
  }
  if (source === "filesystem" || source === "TOML" || source === "SQLite") {
    for (const [key, pattern] of diagnosticPatterns) {
      const values = pattern.exec(message)?.groups;
      if (values) return t(key, values);
    }
    const separator = message.lastIndexOf("：");
    if (separator >= 0) {
      const key = "{path}" + message.slice(separator);
      if (Object.hasOwn(english, key))
        return t(key, { path: message.slice(0, separator) });
    }
  }
  return message;
}

export function calendarLabel(date: Date, style: keyof typeof formats) {
  let formatter = formatters.get(style);
  if (!formatter) {
    const options = {
      ...formats[style],
      calendar: "gregory",
      timeZone: "UTC",
    };
    try {
      formatter = new Intl.DateTimeFormat([locale, "zh-CN"], options);
    } catch (error) {
      if (!(error instanceof RangeError)) throw error;
      formatter = new Intl.DateTimeFormat("zh-CN", options);
    }
    formatters.set(style, formatter);
  }
  return formatter.format(date);
}
