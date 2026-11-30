import { useEffect, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ReportKey, ReportStatus } from "./models";
import { errorMessage } from "./journal";

export const reportNames = {
  day: "日报",
  week: "周报",
  month: "月报",
} as const;
export type ReportKind = keyof typeof reportNames;

export function useReportStatus(kind: ReportKind, periodStart: string) {
  const [status, setStatus] = useState<ReportStatus>();
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (!isTauri()) return;
    const key = { kind, periodStart };
    let active = true;
    let sequence = 0;
    const refresh = async () => {
      const id = ++sequence;
      try {
        const result = await invoke<ReportStatus>("get_report_status", { key });
        if (active && id === sequence) {
          setStatus(result);
          setError("");
        }
      } catch (cause) {
        if (active && id === sequence) setError(errorMessage(cause));
      }
    };
    // Subscribe before the initial read so a write in another window is seen.
    const subscription = listen<ReportKey>("report-state", ({ payload }) => {
      if (payload.kind === kind && payload.periodStart === periodStart)
        void refresh();
    });
    void subscription.then(refresh).catch((cause) => {
      if (active) setError(errorMessage(cause));
    });
    return () => {
      active = false;
      void subscription.then((unlisten) => unlisten()).catch(() => {});
    };
  }, [kind, periodStart, attempt]);
  return { status, error, refresh: () => setAttempt((value) => value + 1) };
}
