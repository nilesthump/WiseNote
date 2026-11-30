import { t } from "./i18n";
import { useEffect, useRef, useState } from "react";
import type { JournalSummary } from "./models";
import { JournalList } from "./JournalList";
import { DayStatus } from "./DayStatus";
import { ReportActions } from "./ReportActions";
import { DewButton } from "./DewButton";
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
      <h2 id="confirm-title">{t("删除这条日志？")}</h2>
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
          {t("确认删除")}
        </button>
        <button autoFocus className="action" disabled={busy} onClick={onCancel}>
          {t("取消")}
        </button>
      </div>
    </dialog>
  );
}

export function JournalDay({
  entryDate,
  country,
}: {
  entryDate: string;
  country: string;
}) {
  const [input, setInput] = useState("");
  const [search, setSearch] = useState("");
  const [revision, setRevision] = useState(0);
  const [actionError, setActionError] = useState("");
  const [selected, setSelected] = useState<JournalSummary>();

  useEffect(() => {
    const timer = setTimeout(() => setSearch(input), 300);
    return () => clearTimeout(timer);
  }, [input]);

  useEffect(() => {
    return onJournalChange((change) => {
      if (change.entryDate !== entryDate) return;
      setRevision((n) => n + 1);
    });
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
    try {
      await journal.remove({ entryDate, id: entry.id });
      setRevision((n) => n + 1);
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
        <p>{t("日期详情")}</p>
        <h1>{entryDate}</h1>
      </div>
      <DayStatus key={country} country={country} day={entryDate} />
      <label>
        {t("搜索日志")}
        <input
          type="search"
          placeholder={t("搜索标题或正文")}
          value={input}
          onChange={(e) => setInput(e.target.value)}
        />
      </label>
      {actionError && (
        <p className="feedback error" role="alert">
          {actionError}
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
        <DewButton onClick={() => openEditor()}>{t("新增日志")}</DewButton>
        <ReportActions kind="day" periodStart={entryDate} />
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
