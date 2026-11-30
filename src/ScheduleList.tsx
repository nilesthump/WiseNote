import { t } from "./i18n";
import { useCallback, useEffect, useMemo, useState } from "react";
import { DewButton } from "./DewButton";
import { errorMessage } from "./journal";
import type { SchedulePage, ScheduleQuery } from "./models";
import { onScheduleChange, openSchedule, schedules } from "./schedules";
import { dayBounds, localMinute, scheduleStatus } from "./scheduleTime";
import "./schedule-list.css";

function Results({
  filter,
  zone,
  reload,
}: {
  filter: Omit<ScheduleQuery, "now" | "offset">;
  zone: string;
  reload: () => void;
}) {
  const [now] = useState(Date.now);
  const [page, setPage] = useState<SchedulePage>({
    entries: [],
    hasMore: false,
  });
  const [offset, setOffset] = useState(0);
  const [attempt, setAttempt] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [openError, setOpenError] = useState("");
  useEffect(() => {
    let active = true;
    setError("");
    setLoading(true);
    schedules
      .list({ ...filter, now, offset })
      .then((next) => {
        if (active)
          setPage((previous) => ({
            entries: previous.entries.slice(0, offset).concat(next.entries),
            hasMore: next.hasMore,
          }));
      })
      .catch((cause) => {
        if (active) setError(errorMessage(cause));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [filter, now, offset, attempt]);

  useEffect(() => {
    const boundary = page.entries.reduce((next, entry) => {
      const point = entry.startsAt > now ? entry.startsAt : entry.endsAt;
      return point > now ? Math.min(next, point) : next;
    }, Infinity);
    if (!Number.isFinite(boundary)) return;
    const timer = window.setTimeout(
      reload,
      Math.max(0, Math.min(boundary - Date.now(), 2_147_483_647)),
    );
    return () => clearTimeout(timer);
  }, [page, now, reload]);

  return (
    <>
      {openError && (
        <p role="alert" className="feedback error">
          {openError}
        </p>
      )}
      <ul className="schedule-results">
        {page.entries.map((entry) => (
          <li key={entry.id}>
            <DewButton
              title={entry.name}
              onClick={() => {
                setOpenError("");
                openSchedule(entry.id, zone).catch((cause) =>
                  setOpenError(errorMessage(cause)),
                );
              }}
            >
              <span className="schedule-result-name">{entry.name}</span>
              <span>
                {localMinute(entry.startsAt, zone).slice(0, 10)} -{" "}
                {localMinute(entry.endsAt, zone).slice(0, 10)}　
                {t(scheduleStatus(entry, now))}
              </span>
            </DewButton>
          </li>
        ))}
      </ul>
      {loading ? (
        <p role="status">{t("正在读取日程…")}</p>
      ) : error ? (
        <div className="feedback error">
          <p role="alert">{error}</p>
          <button className="action" onClick={() => setAttempt((a) => a + 1)}>
            {t("重新读取")}
          </button>
        </div>
      ) : page.entries.length === 0 ? (
        <p className="empty">{t("没有匹配的日程")}</p>
      ) : (
        page.hasMore && (
          <DewButton onClick={() => setOffset(page.entries.length)}>
            {t("显示更多")}
          </DewButton>
        )
      )}
    </>
  );
}

export function ScheduleList({ zone }: { zone: string }) {
  const [input, setInput] = useState("");
  const [search, setSearch] = useState("");
  const [first, setFirst] = useState("");
  const [last, setLast] = useState("");
  const [revision, setRevision] = useState(0);
  const reload = useCallback(() => setRevision((r) => r + 1), []);
  useEffect(() => onScheduleChange(reload), [reload]);
  useEffect(() => {
    const timer = window.setTimeout(() => setSearch(input), 300);
    return () => clearTimeout(timer);
  }, [input]);
  const filter = useMemo(
    () => ({
      search,
      from: first ? dayBounds(first, first, zone).from : undefined,
      until: last ? dayBounds(last, last, zone).until : undefined,
    }),
    [search, first, last, zone],
  );
  return (
    <main className="journal-page schedule-list">
      <header className="page-heading">
        <h1>{t("查看日程")}</h1>
        <p>{zone}</p>
      </header>
      <div className="schedule-filters">
        <label>
          {t("搜索日程")}
          <input
            type="search"
            placeholder={t("名称或概述")}
            value={input}
            onChange={(e) => setInput(e.target.value)}
          />
        </label>
        <label>
          {t("起始日期")}
          <input
            type="date"
            max={last || "9999-12-31"}
            value={first}
            onChange={(e) => setFirst(e.target.value)}
          />
        </label>
        <label>
          {t("结束日期")}
          <input
            type="date"
            min={first || "0001-01-01"}
            max="9999-12-31"
            value={last}
            onChange={(e) => setLast(e.target.value)}
          />
        </label>
      </div>
      {first && last && first > last ? (
        <p className="feedback error" role="alert">
          {t("结束日期须在起始日期当天或之后")}
        </p>
      ) : (
        <Results
          key={JSON.stringify([filter, zone, revision])}
          filter={filter}
          zone={zone}
          reload={reload}
        />
      )}
    </main>
  );
}
