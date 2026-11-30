import { useEffect, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { t } from "./i18n";
import { errorMessage } from "./journal";
import type { CalendarDay, CalendarOverride } from "./models";

const channelName = "wisenote-calendar-overrides";
const kinds: Record<string, string> = {
  ordinary: "普通工作日",
  weekend: "普通周末",
  holiday: "法定休假",
  workday: "调休工作日",
  unknown: "待公布或缺失",
};
export function dayDescription(day: CalendarDay) {
  const national = [t(kinds[day.dayKind]), day.label]
    .filter(Boolean)
    .join(" · ");
  if (day.overrideStatus === "default") return national;
  return (
    national + " → " + t(day.overrideStatus === "holiday" ? "假日" : "工作日")
  );
}
export function dayBadge(day?: CalendarDay) {
  if (!day) return "";
  switch (day.effectiveKind) {
    case "holiday":
      return t("休");
    case "workday":
      return t("班");
    case "unknown":
      return t("未知");
    default:
      return "";
  }
}

export function useCalendarDays(country: string, start: string, end: string) {
  const [result, setResult] = useState<{
    key: string;
    days: Map<string, CalendarDay>;
  }>();
  const [error, setError] = useState("");
  const key = [country, start, end].join("/");
  useEffect(() => {
    if (!isTauri()) return;
    let revision = 0;
    const channel = new BroadcastChannel(channelName);
    async function load() {
      const generation = ++revision;
      try {
        const days = await invoke<CalendarDay[]>("get_calendar_days", {
          query: { country, start, end },
        });
        if (generation === revision) {
          setResult({ key, days: new Map(days.map((d) => [d.day, d])) });
          setError("");
        }
      } catch (cause) {
        if (generation === revision) setError(errorMessage(cause));
      }
    }
    channel.onmessage = ({ data }) => {
      if (data.country === country && data.day >= start && data.day <= end)
        void load();
    };
    setError("");
    void load();
    return () => {
      revision++;
      channel.close();
    };
  }, [country, start, end, key]);
  return { days: result?.key === key ? result.days : undefined, error };
}

export async function overrideDay(request: CalendarOverride) {
  await invoke<CalendarDay>("set_calendar_override", { request });
  const channel = new BroadcastChannel(channelName);
  channel.postMessage({ country: request.country, day: request.day });
  channel.close();
}
