import { t } from "./i18n";
import { useEffect, useMemo, useState, type FormEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { showBubble } from "./bubbles";
import { DewButton } from "./DewButton";
import { errorMessage } from "./journal";
import type { ScheduleEntry } from "./models";
import { ScheduleMinuteInput } from "./ScheduleMinuteInput";
import { compareScheduleTimes, minuteFields } from "./scheduleRange";
import { schedules } from "./schedules";
import { localMinute, scheduleStatus } from "./scheduleTime";
import { useScheduleClock } from "./useScheduleClock";
import "./schedule-editor.css";

function ScheduleForm({
  entry,
  zone,
}: {
  entry?: ScheduleEntry;
  zone: string;
}) {
  const [name, setName] = useState(entry?.name ?? "");
  const [description, setDescription] = useState(entry?.description ?? "");
  const [countsAsOutput, setCountsAsOutput] = useState(
    entry?.countsAsOutput ?? false,
  );
  const [isCancelled, setIsCancelled] = useState(entry?.isCancelled ?? false);
  const [start, setStart] = useState(() =>
    minuteFields(entry && localMinute(entry.startsAt, zone)),
  );
  const [end, setEnd] = useState(() =>
    minuteFields(entry && localMinute(entry.endsAt, zone)),
  );
  const checked = useMemo(
    () => compareScheduleTimes(start, end, zone, entry),
    [start, end, zone, entry],
  );
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState("");
  const now = useScheduleClock(entry?.endsAt);

  async function announce(message: string) {
    try {
      await showBubble(message);
      return true;
    } catch {
      setFeedback(message);
      return false;
    }
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy || !checked.range) return;
    setBusy(true);
    setFeedback("");
    const draft = {
      ...checked.range,
      name: name.trim(),
      description,
      countsAsOutput,
    };
    try {
      if (!draft.name) throw new Error("日程名称不能为空");
      if (entry) await schedules.update({ ...draft, id: entry.id });
      else await schedules.create(draft);
    } catch (cause) {
      await announce(t("{error}，请重试", { error: errorMessage(cause) }));
      setBusy(false);
      return;
    }
    // After commit, never offer another submit if notification or closing fails.
    if (!(await announce(t(entry ? "成功修改日程" : "成功新增日程")))) {
      setFeedback(t("日程已保存，请关闭窗口。"));
      return;
    }
    try {
      await getCurrentWindow().close();
    } catch (cause) {
      setFeedback(
        t("{message} {error}", {
          message: t("日程已保存，请关闭窗口。"),
          error: errorMessage(cause),
        }),
      );
    }
  }

  async function toggleCancellation() {
    if (!entry || busy) return;
    setBusy(true);
    setFeedback("");
    try {
      await schedules.setCancelled(entry.id, !isCancelled);
      setIsCancelled(!isCancelled);
      await announce(t(isCancelled ? "成功恢复日程" : "成功取消日程"));
    } catch (cause) {
      await announce(t("{error}，请重试", { error: errorMessage(cause) }));
    } finally {
      setBusy(false);
    }
  }

  return (
    <form className="editor schedule-editor" onSubmit={submit}>
      <fieldset disabled={busy}>
        <label>
          {t("日程名称")}
          <input
            autoFocus
            value={name}
            onChange={(e) => setName(e.target.value)}
          />
        </label>
        <div>
          <div className="schedule-time-heading">
            <span>{t("起止时间")}</span>
            <small>{zone}</small>
          </div>
          <div className="schedule-range">
            <ScheduleMinuteInput
              title={t("开始时间")}
              fields={start}
              valid={checked.startsAt !== undefined}
              onChange={setStart}
            />
            <span aria-hidden="true">-</span>
            <ScheduleMinuteInput
              title={t("结束时间")}
              fields={end}
              valid={checked.endsAt !== undefined}
              onChange={setEnd}
            />
          </div>
          <p
            className="schedule-range-help"
            id="schedule-range-help"
            aria-live="polite"
          >
            {t(checked.message)}
          </p>
        </div>
        <label>
          {t("日程概述（可选）")}
          <textarea
            rows={3}
            value={description}
            onChange={(e) => setDescription(e.target.value)}
          />
        </label>
        <label className="schedule-output">
          <input
            type="checkbox"
            checked={countsAsOutput}
            onChange={(e) => setCountsAsOutput(e.target.checked)}
          />
          {t("计入工作产出")}
        </label>
        <div className="actions">
          <DewButton type="submit" disabled={!checked.range}>
            {t(entry ? "提交更改" : "提交日程")}
          </DewButton>
          {entry && (
            <>
              <DewButton onClick={toggleCancellation}>
                {t(isCancelled ? "恢复日程" : "取消日程")}
              </DewButton>
              <span className="schedule-saved-status" role="status">
                {t(scheduleStatus({ endsAt: entry.endsAt, isCancelled }, now))}
              </span>
            </>
          )}
        </div>
      </fieldset>
      {feedback && (
        <p className="feedback" role="alert">
          {feedback}
        </p>
      )}
    </form>
  );
}

export function ScheduleEditor({ id, zone }: { id?: number; zone: string }) {
  const [entry, setEntry] = useState<ScheduleEntry>();
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (id === undefined) return;
    let active = true;
    setError("");
    setEntry(undefined);
    schedules.get(id).then(
      (result) => {
        if (active) setEntry(result);
      },
      (cause) => {
        if (active) setError(errorMessage(cause));
      },
    );
    return () => {
      active = false;
    };
  }, [id, attempt]);
  return (
    <main className="journal-page">
      <div className="page-heading">
        <h1>{t(id === undefined ? "新增日程" : "日程详情")}</h1>
      </div>
      {id === undefined || entry ? (
        <ScheduleForm key={id} entry={entry} zone={zone} />
      ) : error ? (
        <>
          <p className="feedback error" role="alert">
            {error}
          </p>
          <DewButton onClick={() => setAttempt((n) => n + 1)}>
            {t("重新读取")}
          </DewButton>
        </>
      ) : (
        <p>{t("正在读取日程…")}</p>
      )}
    </main>
  );
}
