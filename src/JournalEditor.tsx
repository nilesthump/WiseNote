import { t } from "./i18n";
import { useEffect, useState, type FormEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { errorMessage, journal, notifyJournalChange } from "./journal";

export function JournalEditor({
  entryDate,
  id,
}: {
  entryDate: string;
  id?: number;
}) {
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [ready, setReady] = useState(id === undefined);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");
  const [retry, setRetry] = useState(0);

  useEffect(() => {
    if (id === undefined) return;
    let active = true;
    setError("");
    journal
      .get({ entryDate, id })
      .then((entry) => {
        if (!active) return;
        setTitle(entry.title);
        setBody(entry.body);
        setReady(true);
      })
      .catch((cause) => {
        if (active) setError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [entryDate, id, retry]);

  async function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (saving) return;
    setSaving(true);
    setError("");
    const draft = { entryDate, title, body };
    try {
      if (id === undefined) await journal.create(draft);
      else await journal.update({ ...draft, id });
    } catch (cause) {
      setError(errorMessage(cause));
      setSaving(false);
      return;
    }
    notifyJournalChange(
      entryDate,
      id === undefined ? "成功新增日志" : "已保存更改",
    );
    try {
      await getCurrentWindow().close();
    } catch (cause) {
      setError(
        t("日志已保存，请关闭窗口。 {error}", { error: errorMessage(cause) }),
      );
    }
  }

  return (
    <main className="journal-page">
      <div className="page-heading">
        <p>{entryDate}</p>
        <h1>{t(id === undefined ? "新增日志" : "日志详情")}</h1>
      </div>
      {error && (
        <p className="feedback error" role="alert">
          {error}
        </p>
      )}
      {!ready ? (
        error ? (
          <button className="action" onClick={() => setRetry((n) => n + 1)}>
            {t("重新读取")}
          </button>
        ) : (
          <p>{t("正在读取日志…")}</p>
        )
      ) : (
        <form className="editor" onSubmit={save}>
          <label>
            {t("日志标题")}
            <input
              autoFocus
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              disabled={saving}
            />
          </label>
          <label>
            {t("正文（可选）")}
            <textarea
              rows={8}
              value={body}
              onChange={(e) => setBody(e.target.value)}
              disabled={saving}
            />
          </label>
          <button className="action primary" disabled={saving}>
            {t(
              saving ? "正在保存…" : id === undefined ? "提交日志" : "提交更改",
            )}
          </button>
        </form>
      )}
    </main>
  );
}
