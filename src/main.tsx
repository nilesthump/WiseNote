import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import type { AppInfo } from "./models";
import { Calendar, MonthPicker, openMonthPicker } from "./Calendar";
import { BubbleWindow } from "./BubbleWindow";
import { showBubble } from "./bubbles";
import { JournalDay } from "./JournalDay";
import { JournalEditor } from "./JournalEditor";
import { ScheduleEditor } from "./ScheduleEditor";
import { ScheduleList } from "./ScheduleList";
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

function Page({
  zone,
  onZoneChange,
}: {
  zone: string;
  onZoneChange: (zone: string) => void;
}) {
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
      return <ScheduleEditor zone={zone} />;
    case "schedule":
      return <ScheduleEditor zone={zone} id={Number(params.get("id"))} />;
    case "schedules":
      return <ScheduleList zone={zone} />;
    case "settings":
      return (
        <main className="journal-page page-heading">
          <h1>{pageTitles[view]}</h1>
          <p>此开发版本尚未开放偏好设置。</p>
        </main>
      );
    default:
      return <Calendar zone={zone} onZoneChange={onZoneChange} />;
  }
}

function App() {
  const [zone, setZone] = useState(
    () =>
      params.get("zone") ?? Intl.DateTimeFormat().resolvedOptions().timeZone,
  );
  useEffect(() => {
    if (view !== "schedules") return;
    const channel = new BroadcastChannel("wisenote-schedule-zone");
    channel.onmessage = (event) => setZone(event.data);
    return () => channel.close();
  }, []);
  function changeZone(selected: string) {
    setZone(selected);
    const channel = new BroadcastChannel("wisenote-schedule-zone");
    channel.postMessage(selected);
    channel.close();
  }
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
          new URLSearchParams({ view: page, zone }),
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
      <Page zone={zone} onZoneChange={changeZone} />
    </WindowShell>
  );
}

createRoot(document.getElementById("root")!).render(
  view === "bubble" ? <BubbleWindow /> : <App />,
);
