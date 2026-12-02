import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { showBubble } from "./bubbles";
import { DewButton } from "./DewButton";
import { t } from "./i18n";
import { errorMessage, openJournalWindow } from "./journal";
import type { StorageError } from "./models";
import { openPageWindow } from "./pageWindow";
import { reportNames, useReportStatus, type ReportKind } from "./reports";
import "./report.css";

function ReportDialog({
  title,
  onClose,
  children,
}: {
  title: string;
  onClose: () => void;
  children: ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const id = useId();
  useEffect(() => {
    ref.current?.showModal();
  }, []);
  return (
    <dialog ref={ref} aria-labelledby={id} onCancel={onClose}>
      <h2 id={id}>{title}</h2>
      {children}
    </dialog>
  );
}

export function ReportActions({
  kind,
  periodStart,
  children,
}: {
  kind: ReportKind;
  periodStart: string;
  children?: ReactNode;
}) {
  const { status, error, refresh } = useReportStatus(kind, periodStart);
  const [expanded, setExpanded] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const [pending, setPending] = useState(false);
  const [committed, setCommitted] = useState(0);
  const [failure, setFailure] = useState<{
    message: string;
    dates?: string[];
  }>();
  const running = pending || status?.running;
  const saved = !!(committed || status?.revision);
  const id = useId();
  const name = reportNames[kind];
  const period = kind === "month" ? periodStart.slice(0, 7) : periodStart;
  const workingText = t("{period}{report}生成中", { period, report: t(name) });

  useEffect(() => {
    if (!pending) return;
    const controller = new AbortController();
    void showBubble(workingText, {
      rising: false,
      signal: controller.signal,
    }).catch(() => {
      // The same status remains visible on the originating button.
    });
    return () => controller.abort();
  }, [pending, workingText]);

  function showFailure(cause: unknown) {
    const dates = (cause as Partial<StorageError> | null)?.affectedDates;
    setFailure({ message: errorMessage(cause), dates });
  }

  async function generate() {
    setConfirm(false);
    setPending(true);
    try {
      setCommitted(
        await invoke<number>("generate_report", { key: { kind, periodStart } }),
      );
    } catch (cause) {
      showFailure(cause);
    } finally {
      refresh();
      setPending(false);
    }
  }

  function view() {
    void openPageWindow(
      "page",
      `${name} · ${periodStart}`,
      new URLSearchParams({ view: "report", kind, periodStart }),
    ).catch(showFailure);
  }

  const generateLabel = saved
    ? kind === "day"
      ? "重新生成日报"
      : "重新生成"
    : `生成${name}`;
  const buttons = (
    <>
      {error ? (
        <>
          <span role="alert">{error}</span>
          <DewButton onClick={refresh}>{t("重新读取")}</DewButton>
        </>
      ) : (
        <DewButton
          disabled={!status || running}
          title={running ? t("生成中") : undefined}
          onClick={() => (saved ? setConfirm(true) : void generate())}
        >
          {t(running ? "生成中" : generateLabel)}
        </DewButton>
      )}
      {saved && <DewButton onClick={view}>{t(`查看${name}`)}</DewButton>}
    </>
  );

  return (
    <>
      {children ? (
        <div
          className="report-action"
          data-period-start={periodStart}
          onPointerEnter={() => setExpanded(true)}
          onPointerLeave={(e) => {
            if (!e.currentTarget.contains(document.activeElement))
              setExpanded(false);
          }}
          onFocus={() => setExpanded(true)}
          onBlur={(e) => {
            if (!e.currentTarget.contains(e.relatedTarget)) setExpanded(false);
          }}
          onKeyDown={(e) => {
            if (e.key === "Escape") {
              e.currentTarget
                .querySelector<HTMLButtonElement>(".period-dew")
                ?.focus();
              setExpanded(false);
            }
          }}
        >
          <DewButton
            className="period-dew"
            aria-label={t("{period} {report}", {
              period: periodStart,
              report: t(name),
            })}
            aria-expanded={expanded}
            aria-controls={expanded ? id : undefined}
            title={running ? t("生成中") : undefined}
            onClick={() => setExpanded(true)}
          >
            {children}
          </DewButton>
          {expanded && (
            <div className="report-options" id={id}>
              {buttons}
            </div>
          )}
        </div>
      ) : (
        buttons
      )}
      {confirm && (
        <ReportDialog
          title={t("重新生成{report}？", { report: t(name) })}
          onClose={() => setConfirm(false)}
        >
          <p>{period}</p>
          <div className="actions">
            <DewButton onClick={() => void generate()}>{t("确认")}</DewButton>
            <DewButton autoFocus onClick={() => setConfirm(false)}>
              {t("取消")}
            </DewButton>
          </div>
        </ReportDialog>
      )}
      {failure && (
        <ReportDialog title={t(name)} onClose={() => setFailure(undefined)}>
          <p role="alert">{failure.message}</p>
          {failure.dates?.map((date) => (
            <DewButton
              key={date}
              onClick={() =>
                void openJournalWindow("day", date).catch(showFailure)
              }
            >
              {t("标记日期 {date}", { date })}
            </DewButton>
          ))}
          <div className="actions">
            <DewButton autoFocus onClick={() => setFailure(undefined)}>
              {t("关闭")}
            </DewButton>
          </div>
        </ReportDialog>
      )}
    </>
  );
}
