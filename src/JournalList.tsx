import { t } from "./i18n";
import { useEffect, useState } from "react";
import type { JournalPage, JournalQuery, JournalSummary } from "./models";
import { errorMessage, journal } from "./journal";

export function JournalList({
  entryDate,
  search,
  onEdit,
  onDelete,
}: {
  entryDate: string;
  search: string;
  onEdit: (id: number) => void;
  onDelete: (entry: JournalSummary) => void;
}) {
  const [page, setPage] = useState<JournalPage>({
    entries: [],
    hasMore: false,
  });
  const [before, setBefore] = useState<JournalQuery["before"]>();
  const [attempt, setAttempt] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");

  useEffect(() => {
    let active = true;
    setLoading(true);
    setError("");
    journal
      .list({ entryDate, search, before })
      .then((next) => {
        if (active)
          setPage((previous) => ({
            entries: before
              ? previous.entries.concat(next.entries)
              : next.entries,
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
  }, [entryDate, search, before, attempt]);

  const last = page.entries.at(-1);
  return (
    <>
      {last && (
        <ul className="entries">
          {page.entries.map((entry) => (
            <li key={entry.id}>
              <button
                className="entry"
                title={entry.title}
                onClick={() => onEdit(entry.id)}
              >
                {entry.title}
              </button>
              <button
                className="remove"
                aria-label={t("删除“{title}”", { title: entry.title })}
                onClick={() => onDelete(entry)}
              >
                ×
              </button>
            </li>
          ))}
        </ul>
      )}
      {loading ? (
        <p role="status">{t("正在读取日志…")}</p>
      ) : error ? (
        <div className="feedback error">
          <p role="alert">{error}</p>
          <button className="action" onClick={() => setAttempt((n) => n + 1)}>
            {t("重新读取")}
          </button>
        </div>
      ) : !last ? (
        <p className="empty">{t(search ? "没有匹配的日志" : "当日暂无日志")}</p>
      ) : (
        page.hasMore && (
          <button
            className="action"
            onClick={() =>
              setBefore({ createdAt: last.createdAt, id: last.id })
            }
          >
            {t("显示更多")}
          </button>
        )
      )}
    </>
  );
}
