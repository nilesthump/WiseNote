import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { showBubble } from "./bubbles";
import { t } from "./i18n";
import { errorMessage } from "./journal";
import type { ReportSnapshot } from "./models";
import { reportDocument } from "./reportDocument";
import { reportNames, useReportStatus, type ReportKind } from "./reports";
import { ControlBar, WindowShell } from "./WindowShell";
import "./report.css";

export function ReportReader({
  kind,
  periodStart,
}: {
  kind: ReportKind;
  periodStart: string;
}) {
  const {
    status,
    error: statusError,
    refresh,
  } = useReportStatus(kind, periodStart);
  const [snapshot, setSnapshot] = useState<ReportSnapshot>();
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);
  const notified = useRef(0);
  const name = t(reportNames[kind]);
  const notice = t("新{report}已生成，刷新以更新", { report: name });
  const newRevision = status?.revision ?? 0;
  const updated = !!snapshot && newRevision > snapshot.revision;

  useEffect(() => {
    let active = true;
    invoke<ReportSnapshot>("get_report", { key: { kind, periodStart } })
      .then((result) => {
        if (active) {
          setSnapshot(result);
          setError("");
        }
      })
      .catch((cause) => {
        if (active) setError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [kind, periodStart, attempt]);

  useEffect(() => {
    if (updated && newRevision > notified.current) {
      notified.current = newRevision;
      void showBubble(notice).catch(() => {});
    }
  }, [updated, newRevision, notice]);
  const documentText = useMemo(
    () => snapshot && reportDocument(snapshot.html, name),
    [snapshot, name],
  );
  const controls = (
    <ControlBar
      left={
        <span className="window-title" data-tauri-drag-region>
          {t("{page} · {date}", { page: name, date: periodStart })}
        </span>
      }
      right={
        <div className="window-actions" role="group" aria-label={t("窗口控制")}>
          <button
            type="button"
            className="window-action"
            title={t("刷新")}
            aria-label={t("刷新")}
            onClick={() => {
              if (statusError) refresh();
              setAttempt((value) => value + 1);
            }}
          >
            ↻
          </button>
          <button
            type="button"
            className="window-action window-action-close"
            title={t("关闭")}
            aria-label={t("关闭")}
            onClick={() =>
              void getCurrentWindow()
                .close()
                .catch((cause) => setError(errorMessage(cause)))
            }
          >
            <span aria-hidden="true" />
          </button>
        </div>
      }
    />
  );
  return (
    <WindowShell controlBar={controls}>
      <main className="report-reader">
        {snapshot && (
          <p className="report-meta">
            {t("取数截止 {date} · 第 {revision} 版", {
              date: snapshot.cutoff,
              revision: snapshot.revision,
            })}
          </p>
        )}
        {updated && <p role="status">{notice}</p>}
        {(error || statusError) && <p role="alert">{error || statusError}</p>}
        {documentText && (
          <iframe
            title={name}
            sandbox=""
            referrerPolicy="no-referrer"
            srcDoc={documentText}
          />
        )}
      </main>
    </WindowShell>
  );
}
