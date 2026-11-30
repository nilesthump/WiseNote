import { useEffect, useRef, useState } from "react";
import type { JournalSummary } from "./models";
import { JournalList } from "./JournalList";
import {
  errorMessage,
  journal,
  onJournalChange,
  notifyJournalChange,
  openJournalWindow,
} from "./journal";

function DeleteDialog({
  entry,
  onCancel,
  onDelete,
}: {
  entry: JournalSummary;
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
  const [revision, setRevision] = useState(0);
  const [actionError, setActionError] = useState("");
  const [notice, setNotice] = useState("");
  const [selected, setSelected] = useState<JournalSummary>();

  useEffect(() => {
    const timer = setTimeout(() => setSearch(input), 300);
    return () => clearTimeout(timer);
  }, [input]);

  useEffect(() => {
    const refresh = () => setRevision((n) => n + 1);
    const unsubscribe = onJournalChange((change) => {
      if (change.entryDate !== entryDate) return;
      setNotice(change.message);
      refresh();
    });
    window.addEventListener("focus", refresh);
    return () => {
      unsubscribe();
      window.removeEventListener("focus", refresh);
    };
  }, [entryDate]);

  async function openEditor(id?: number) {
    setActionError("");
    try {
      await openJournalWindow(id === undefined ? "new" : "edit", entryDate, id);
    } catch (cause) {
      setActionError(errorMessage(cause));
    }
  }

  async function remove(entry: JournalSummary) {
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
      <JournalList
        key={`${entryDate}:${revision}:${search}`}
        entryDate={entryDate}
        search={search}
        onEdit={openEditor}
        onDelete={setSelected}
      />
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
