import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import type { AppInfo } from "./models";
import { Calendar, MonthPicker, openMonthPicker } from "./Calendar";
import { BubbleWindow } from "./BubbleWindow";
import { showBubble } from "./bubbles";
import { JournalDay } from "./JournalDay";
import { JournalEditor } from "./JournalEditor";
import { errorMessage, onJournalChange } from "./journal";
import { openPageWindow } from "./pageWindow";
import { MainSidebar, WindowShell } from "./WindowShell";
import "./style.css";

const params = new URLSearchParams(window.location.search);
const view = params.get("view");
const entryDate = params.get("entryDate") ?? "";
const pageTitles = {
  "new-schedule": "新增日程",
  schedules: "查看日程",
  settings: "设置",
} as const;

function Page() {
  switch (view) {
    case "months":
      return <MonthPicker />;
    case "day":
      return <JournalDay entryDate={entryDate} />;
    case "edit":
    case "new":
      return (
        <JournalEditor
          entryDate={entryDate}
          id={view === "edit" ? Number(params.get("id")) : undefined}
        />
      );
    case "new-schedule":
    case "schedules":
    case "settings":
      return (
        <main className="journal-page page-heading">
          <h1>{pageTitles[view]}</h1>
          <p>
            {view === "settings"
              ? "此开发版本尚未开放偏好设置。"
              : "此开发版本尚未开放日程管理。"}
          </p>
        </main>
      );
    default:
      return <Calendar />;
  }
}

function App() {
  const [info, setInfo] = useState<AppInfo>();
  const [feedback, setFeedback] = useState("");
  const desktop = isTauri();
  useEffect(() => {
    if (!desktop) return;
    invoke<AppInfo>("get_app_info")
      .then(setInfo)
      .catch((cause) => setFeedback(errorMessage(cause)));
    if (view) return;
    return onJournalChange(({ entryDate, message }) => {
      const text = `${entryDate} · ${message}`;
      showBubble(text).catch(() => setFeedback(text));
    });
  }, [desktop]);

  async function openSidebarPage(page: keyof typeof pageTitles | "reports") {
    setFeedback("");
    try {
      if (page === "reports") await openMonthPicker("reports");
      else
        await openPageWindow(
          "page",
          pageTitles[page],
          new URLSearchParams({ view: page }),
        );
    } catch (cause) {
      setFeedback(errorMessage(cause));
    }
  }

  return (
    <WindowShell
      title={params.get("title") ?? document.title}
      leftSidebar={!view && <MainSidebar onOpen={openSidebarPage} />}
      footer={
        <footer>
          <span>{info ? `${info.name} · ${info.version}` : "WiseNote"}</span>
          {feedback && <span role="status">{feedback}</span>}
        </footer>
      }
    >
      <Page />
    </WindowShell>
  );
}

createRoot(document.getElementById("root")!).render(
  view === "bubble" ? <BubbleWindow /> : <App />,
);
