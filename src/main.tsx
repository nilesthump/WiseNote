import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { AppInfo } from "./models";
import { JournalDay } from "./JournalDay";
import { JournalEditor } from "./JournalEditor";
import { errorMessage, onJournalChange, openJournalWindow } from "./journal";
import "./style.css";

function localDate() {
  const now = new Date();
  return [
    now.getFullYear(),
    String(now.getMonth() + 1).padStart(2, "0"),
    String(now.getDate()).padStart(2, "0"),
  ].join("-");
}

function Home({ desktop }: { desktop: boolean }) {
  const [entryDate, setEntryDate] = useState(localDate);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  useEffect(
    () =>
      onJournalChange((change) => {
        setNotice(`${change.entryDate} · ${change.message}`);
      }),
    [],
  );
  return (
    <main className="home">
      <div className="drop" aria-hidden="true" />
      <h1>智记</h1>
      <form
        className="launcher"
        onSubmit={(e) => {
          e.preventDefault();
          setError("");
          openJournalWindow("day", entryDate).catch((cause) =>
            setError(errorMessage(cause)),
          );
        }}
      >
        <label>
          日志日期
          <input
            required
            type="date"
            value={entryDate}
            onChange={(e) => setEntryDate(e.target.value)}
          />
        </label>
        <button disabled={!desktop} className="action primary">
          查看当日日志
        </button>
      </form>
      {!desktop && <p className="feedback">请在桌面应用中打开日志。</p>}
      {notice && (
        <p className="feedback" role="status">
          {notice}
        </p>
      )}
      {error && (
        <p className="feedback error" role="alert">
          {error}
        </p>
      )}
    </main>
  );
}

const params = new URLSearchParams(window.location.search);
const view = params.get("view");
const entryDate = params.get("entryDate") ?? "";

function App() {
  const [info, setInfo] = useState<AppInfo>();
  const [error, setError] = useState("");
  const [maximized, setMaximized] = useState(false);
  const desktop = isTauri();

  useEffect(() => {
    if (!desktop) return;
    const win = getCurrentWindow();
    const refresh = async () => setMaximized(await win.isMaximized());
    const onError = (cause: unknown) => setError(String(cause));
    invoke<AppInfo>("get_app_info").then(setInfo).catch(onError);
    refresh().catch(onError);
    const subscription = win.onResized(() => refresh().catch(onError));
    subscription.catch(onError);
    return () => {
      subscription.then((unlisten) => unlisten()).catch(onError);
    };
  }, [desktop]);

  return (
    <>
      <header data-tauri-drag-region className="titlebar">
        <span data-tauri-drag-region>WiseNote</span>
        {desktop && (
          <nav aria-label="窗口控制">
            <button
              aria-label="最小化"
              title="最小化"
              onClick={() =>
                getCurrentWindow()
                  .minimize()
                  .catch((e) => setError(String(e)))
              }
            >
              ─
            </button>
            <button
              aria-label={maximized ? "还原" : "最大化"}
              title={maximized ? "还原" : "最大化"}
              onClick={() =>
                getCurrentWindow()
                  .toggleMaximize()
                  .catch((e) => setError(String(e)))
              }
            >
              {maximized ? "❐" : "□"}
            </button>
            <button
              className="close"
              aria-label="关闭"
              title="关闭"
              onClick={() =>
                getCurrentWindow()
                  .close()
                  .catch((e) => setError(String(e)))
              }
            >
              ×
            </button>
          </nav>
        )}
      </header>
      {view === "day" ? (
        <JournalDay entryDate={entryDate} />
      ) : view === "edit" || view === "new" ? (
        <JournalEditor
          entryDate={entryDate}
          id={view === "edit" ? Number(params.get("id")) : undefined}
        />
      ) : (
        <Home desktop={desktop} />
      )}
      <footer>
        {info ? `${info.name} · ${info.version}` : "WiseNote"}
        {error && <span role="alert">窗口通信失败 · {error}</span>}
      </footer>
    </>
  );
}

createRoot(document.getElementById("root")!).render(<App />);
