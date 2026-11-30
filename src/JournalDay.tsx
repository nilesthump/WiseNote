import { useEffect, useRef, useState } from "react";
import type { JournalEntry } from "./models";
import {
  errorMessage,
  journal,
  journalChanges,
  notifyJournalChange,
  openJournalWindow,
} from "./journal";

function DeleteDialog({
  entry,
  onCancel,
  onDelete,
}: {
  entry: JournalEntry;
  onCancel: () => void;
  onDelete: () => Promise<void>;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    dialog.current?.showModal();
  }, []);
  return (
    <dialog
      ref={dialog}
      aria-labelledby="confirm-title"
      onCancel={(event) => {
        event.preventDefault();
        if (!busy) onCancel();
      }}
    >
      <h2 id="confirm-title">删除这条日志？</h2>
      <p>{entry.title}</p>
      <div className="actions">
        <button
          className="action danger"
          disabled={busy}
          onClick={() => {
            setBusy(true);
            void onDelete();
          }}
        >
          确认删除
        </button>
        <button autoFocus className="action" disabled={busy} onClick={onCancel}>
          取消
        </button>
      </div>
    </dialog>
  );
}

export function JournalDay({ entryDate }: { entryDate: string }) {
  const [input, setInput] = useState("");
  const [search, setSearch] = useState("");
  const [entries, setEntries] = useState<JournalEntry[]>();
  const [limit, setLimit] = useState(10);
  const [revision, setRevision] = useState(0);
  const [readError, setReadError] = useState("");
  const [actionError, setActionError] = useState("");
  const [notice, setNotice] = useState("");
  const [selected, setSelected] = useState<JournalEntry>();

  useEffect(() => {
    const timer = setTimeout(() => {
      setSearch(input);
      setLimit(10);
    }, 300);
    return () => clearTimeout(timer);
  }, [input]);

  useEffect(() => {
    const refresh = () => setRevision((n) => n + 1);
    const onChange = (
      event: MessageEvent<{ entryDate: string; message: string }>,
    ) => {
      if (event.data.entryDate !== entryDate) return;
      setNotice(event.data.message);
      refresh();
    };
    journalChanges.addEventListener("message", onChange);
    window.addEventListener("focus", refresh);
    return () => {
      journalChanges.removeEventListener("message", onChange);
      window.removeEventListener("focus", refresh);
    };
  }, [entryDate]);

  useEffect(() => {
    let active = true;
    setReadError("");
    journal
      .list({ entryDate, search })
      .then((rows) => {
        if (active) setEntries(rows);
      })
      .catch((cause) => {
        if (active) setReadError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [entryDate, search, revision]);

  async function openEditor(id?: number) {
    setActionError("");
    try {
      await openJournalWindow(id === undefined ? "new" : "edit", entryDate, id);
    } catch (cause) {
      setActionError(errorMessage(cause));
    }
  }

  async function remove(entry: JournalEntry) {
    setActionError("");
    setNotice("");
    try {
      await journal.remove({ entryDate, id: entry.id });
      setRevision((n) => n + 1);
      setNotice("已删除日志");
      notifyJournalChange(entryDate, "已删除日志");
    } catch (cause) {
      setActionError(errorMessage(cause));
    } finally {
      setSelected(undefined);
    }
  }

  return (
    <main className="journal-page">
      <div className="page-heading">
        <p>日期详情</p>
        <h1>{entryDate}</h1>
      </div>
      <label>
        搜索日志
        <input
          type="search"
          placeholder="搜索标题或正文"
          value={input}
          onChange={(e) => setInput(e.target.value)}
        />
      </label>
      {actionError && (
        <p className="feedback error" role="alert">
          {actionError}
        </p>
      )}
      {notice && (
        <p className="feedback" role="status">
          {notice}
        </p>
      )}
      {readError ? (
        <div className="feedback error">
          <p role="alert">{readError}</p>
          <button className="action" onClick={() => setRevision((n) => n + 1)}>
            重新读取
          </button>
        </div>
      ) : entries === undefined ? (
        <p>正在读取日志…</p>
      ) : entries.length === 0 ? (
        <p className="empty">{search ? "没有匹配的日志" : "当日暂无日志"}</p>
      ) : (
        <>
          <ul className="entries">
            {entries.slice(0, limit).map((entry) => (
              <li key={entry.id}>
                <button
                  className="entry"
                  title={entry.title}
                  onClick={() => openEditor(entry.id)}
                >
                  {entry.title}
                </button>
                <button
                  className="remove"
                  aria-label={`删除“${entry.title}”`}
                  onClick={() => setSelected(entry)}
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
          {limit < entries.length && (
            <button className="action" onClick={() => setLimit((n) => n + 10)}>
              显示更多
            </button>
          )}
        </>
      )}
      <div className="actions">
        <button className="action primary" onClick={() => openEditor()}>
          新增日志
        </button>
      </div>
      {selected && (
        <DeleteDialog
          entry={selected}
          onCancel={() => setSelected(undefined)}
          onDelete={() => remove(selected)}
        />
      )}
    </main>
  );
}
