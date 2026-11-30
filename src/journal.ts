import { invoke } from "@tauri-apps/api/core";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import type {
  JournalDraft,
  JournalEdit,
  JournalEntry,
  JournalKey,
  JournalPage,
  JournalQuery,
} from "./models";

async function invokeJournal<T>(
  command: string,
  args: Record<string, unknown>,
  operation: string,
) {
  try {
    return await invoke<T>(command, args);
  } catch (cause) {
    throw new Error(`${operation}失败 · ${errorMessage(cause)}`, { cause });
  }
}

export const journal = {
  list: (query: JournalQuery) =>
    invokeJournal<JournalPage>(
      "list_journal_entries",
      { query },
      "查询日志列表",
    ),
  get: (key: JournalKey) =>
    invokeJournal<JournalEntry>("get_journal_entry", { key }, "读取日志"),
  create: (request: JournalDraft) =>
    invokeJournal<JournalEntry>(
      "create_journal_entry",
      { request },
      "新增日志",
    ),
  update: (request: JournalEdit) =>
    invokeJournal<JournalEntry>(
      "update_journal_entry",
      { request },
      "修改日志",
    ),
  remove: (key: JournalKey) =>
    invokeJournal<void>("delete_journal_entry", { key }, "删除日志"),
};

export function errorMessage(cause: unknown) {
  if (cause && typeof cause === "object" && "message" in cause) {
    const source = "source" in cause ? `${cause.source} · ` : "";
    return source + String(cause.message);
  }
  return String(cause);
}

type JournalView = "day" | "new" | "edit";
const windowTitles = { day: "日期详情", new: "新增日志", edit: "日志详情" };

export async function openJournalWindow(
  view: JournalView,
  entryDate: string,
  id?: number,
) {
  const params = new URLSearchParams({ view, entryDate });
  if (id !== undefined) params.set("id", String(id));
  const win = new WebviewWindow(`journal-${crypto.randomUUID()}`, {
    title: `${windowTitles[view]} · ${entryDate}`,
    url: `index.html?${params}`,
    width: 640,
    height: 560,
    minWidth: 360,
    minHeight: 360,
    decorations: false,
  });
  await new Promise<void>((resolve, reject) => {
    win.once("tauri://created", () => resolve()).catch(reject);
    win.once("tauri://error", (event) => reject(event.payload)).catch(reject);
  });
}

const journalChanges = new BroadcastChannel("wisenote-journal");

type JournalChange = { entryDate: string; message: string };

export function onJournalChange(receive: (change: JournalChange) => void) {
  const listener = (event: MessageEvent<JournalChange>) => receive(event.data);
  journalChanges.addEventListener("message", listener);
  return () => journalChanges.removeEventListener("message", listener);
}

export function notifyJournalChange(entryDate: string, message: string) {
  journalChanges.postMessage({ entryDate, message });
}
