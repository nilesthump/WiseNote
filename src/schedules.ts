import { t } from "./i18n";
import { invoke } from "@tauri-apps/api/core";
import type {
  ScheduleDraft,
  ScheduleEdit,
  ScheduleEntry,
  SchedulePage,
  ScheduleQuery,
} from "./models";
import { errorMessage } from "./journal";
import { openPageWindow } from "./pageWindow";

const changes = new BroadcastChannel("wisenote-schedules");

export function onScheduleChange(receive: () => void) {
  changes.addEventListener("message", receive);
  return () => changes.removeEventListener("message", receive);
}

async function read<T>(
  command: string,
  args: Record<string, unknown>,
  operation: string,
) {
  try {
    return await invoke<T>(command, args);
  } catch (cause) {
    throw new Error(
      t("{operation}失败 · {error}", {
        operation: t(operation),
        error: errorMessage(cause),
      }),
      { cause },
    );
  }
}

async function write(command: string, request: object, operation: string) {
  const entry = await read<ScheduleEntry>(command, { request }, operation);
  changes.postMessage(entry.id);
  return entry;
}

export const schedules = {
  get: (id: number) => read<ScheduleEntry>("get_schedule", { id }, "读取日程"),
  create: (draft: ScheduleDraft) => write("create_schedule", draft, "新增日程"),
  update: (edit: ScheduleEdit) => write("update_schedule", edit, "修改日程"),
  setCancelled: (id: number, isCancelled: boolean) =>
    write(
      "set_schedule_cancelled",
      { id, isCancelled },
      isCancelled ? "取消日程" : "恢复日程",
    ),
  list: (query: ScheduleQuery) =>
    read<SchedulePage>("list_schedules", { query }, "查询日程列表"),
  calendar: (range: { from: number; until: number }) =>
    read<ScheduleEntry[]>("calendar_schedules", { range }, "读取日历日程"),
};

export function openSchedule(id: number, zone: string) {
  return openPageWindow(
    "page",
    "日程详情",
    new URLSearchParams({ view: "schedule", id: String(id), zone }),
  );
}
