import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { t } from "./i18n";
import { errorMessage } from "./journal";
import type { DataDirectory } from "./models";

const changes = new BroadcastChannel("wisenote-data-directory");

export function DataDirectorySetting() {
  const [active, setActive] = useState("");
  const [draft, setDraft] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const revision = useRef(0);

  async function read() {
    const id = ++revision.current;
    try {
      const { path } = await invoke<DataDirectory>("get_data_directory");
      if (id === revision.current) setActive(path);
    } catch (cause) {
      if (id === revision.current) setError(errorMessage(cause));
    }
  }

  useEffect(() => {
    const refresh = () => void read();
    changes.addEventListener("message", refresh);
    refresh();
    return () => {
      revision.current++;
      changes.removeEventListener("message", refresh);
    };
  }, []);

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setError("");
    try {
      await action();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  async function browse() {
    const path = await invoke<string | null>("pick_data_directory");
    if (path !== null) setDraft(path);
  }

  async function apply() {
    const { path } = await invoke<DataDirectory>("set_data_directory", {
      path: draft,
    });
    setActive(path);
    setDraft(null);
    changes.postMessage(null);
    await read();
  }

  return (
    <form
      className="directory-setting"
      onSubmit={(event) => {
        event.preventDefault();
        if (draft && !busy) void run(apply);
      }}
    >
      <label>
        {t("数据目录")}
        <input
          name="dataDirectory"
          value={draft ?? active}
          autoComplete="off"
          spellCheck={false}
          disabled={busy}
          onChange={(event) => {
            setDraft(event.target.value);
            setError("");
          }}
        />
      </label>
      {draft !== null && draft !== active && active && (
        <small>{t("当前目录：{path}", { path: active })}</small>
      )}
      <div className="directory-actions">
        <button
          type="button"
          className="action"
          disabled={busy}
          onClick={() => void run(browse)}
        >
          {t("选择文件夹")}
        </button>
        <button className="action primary" disabled={!draft || busy}>
          {t("应用目录")}
        </button>
      </div>
      {error && (
        <p className="feedback error" role="alert">
          {error}
        </p>
      )}
    </form>
  );
}
