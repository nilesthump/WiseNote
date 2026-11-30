import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { AppInfo } from "./models";
import "./style.css";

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

  const date = new Intl.DateTimeFormat("zh-CN", {
    year: "numeric",
    month: "long",
    day: "numeric",
    weekday: "long",
  }).format(new Date());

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
      <main>
        <div className="drop" aria-hidden="true" />
        <h1>智记</h1>
        <p>{date}</p>
      </main>
      <footer>
        {info ? `${info.name} · ${info.version}` : "WiseNote"}
        {error && <span role="alert">窗口通信失败 · {error}</span>}
      </footer>
    </>
  );
}

createRoot(document.getElementById("root")!).render(<App />);
