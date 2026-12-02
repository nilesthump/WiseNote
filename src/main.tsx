import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import type { AppInfo, Preferences } from "./models";
import { setLanguage, t } from "./i18n";
import { savePreference, usePreferences } from "./preferences";
import { Settings, SettingsSidebar, type SettingsTab } from "./Settings";
import { Calendar, MonthPicker, openMonthPicker } from "./Calendar";
import { BubbleWindow } from "./BubbleWindow";
import { businessDate } from "./businessDate";
import { showBubble } from "./bubbles";
import { JournalDay } from "./JournalDay";
import { JournalEditor } from "./JournalEditor";
import { ReportReader } from "./ReportReader";
import { ScheduleEditor } from "./ScheduleEditor";
import { ScheduleList } from "./ScheduleList";
import { errorMessage, onJournalChange } from "./journal";
import { openPageWindow, translatedWindowTitle } from "./pageWindow";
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
  preferences,
  tab,
  onZoneChange,
}: {
  preferences: Preferences;
  tab: SettingsTab;
  onZoneChange: (zone: string) => void;
}) {
  const { country, zone } = preferences;
  const [editorZone] = useState(() => params.get("zone") ?? zone);
  switch (view) {
    case "months":
      return <MonthPicker />;
    case "day":
      return <JournalDay entryDate={entryDate} country={country} />;
    case "edit":
    case "new":
      return (
        <JournalEditor
          entryDate={entryDate}
          id={view === "edit" ? Number(params.get("id")) : undefined}
        />
      );
    case "new-schedule":
      return <ScheduleEditor zone={editorZone} />;
    case "schedule":
      return <ScheduleEditor zone={editorZone} id={Number(params.get("id"))} />;
    case "schedules":
      return <ScheduleList zone={zone} />;
    case "settings":
      return <Settings preferences={preferences} tab={tab} />;
    default:
      return (
        <Calendar country={country} zone={zone} onZoneChange={onZoneChange} />
      );
  }
}

function App() {
  const { preferences, error } = usePreferences();
  useEffect(() => {
    if (!preferences) return;
    document.documentElement.lang = preferences.language;
    document.title = translatedWindowTitle(
      params.get("title") ?? "智记 · WiseNote",
    );
  }, [preferences]);
  if (!preferences) return null;
  setLanguage(
    preferences.language,
    preferences.packs.find((p) => p.locale === preferences.language)?.messages,
  );
  if (view === "report") {
    const kind = params.get("kind");
    if (kind === "day" || kind === "week" || kind === "month") {
      return (
        <ReportReader
          kind={kind}
          periodStart={params.get("periodStart") ?? ""}
        />
      );
    }
  }
  return <AppContents preferences={preferences} settingsError={error} />;
}

function AppContents({
  preferences,
  settingsError,
}: {
  preferences: Preferences;
  settingsError: string;
}) {
  const { zone } = preferences;
  const [tab, setTab] = useState<SettingsTab>("常规");
  async function changeZone(selected: string) {
    setFeedback("");
    try {
      await savePreference("set_region", { zone: selected });
    } catch (cause) {
      setFeedback(errorMessage(cause));
    }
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
      const text = t("{date} · {message}", { date: entryDate, message });
      showBubble(text).catch(() => setFeedback(text));
    });
  }, [desktop]);

  async function openSidebarPage(page: keyof typeof pageTitles | "reports") {
    setFeedback("");
    try {
      if (page === "reports")
        await openMonthPicker(
          "reports",
          businessDate(new Date(), zone).slice(0, 7),
        );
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
      title={translatedWindowTitle(params.get("title") ?? "智记 · WiseNote")}
      leftSidebar={
        view === "settings" ? (
          <SettingsSidebar tab={tab} select={setTab} />
        ) : (
          !view && <MainSidebar onOpen={openSidebarPage} />
        )
      }
      footer={
        <footer>
          <span>{info ? `${info.name} · ${info.version}` : "WiseNote"}</span>
          {(feedback || settingsError) && (
            <span role="status">{feedback || settingsError}</span>
          )}
        </footer>
      }
    >
      <Page preferences={preferences} tab={tab} onZoneChange={changeZone} />
    </WindowShell>
  );
}

createRoot(document.getElementById("root")!).render(
  view === "bubble" ? <BubbleWindow /> : <App />,
);
