import { useState } from "react";
import { DataDirectorySetting } from "./DataDirectorySetting";
import { DewButton, DewContainer } from "./DewButton";
import { Sidebar } from "./WindowShell";
import { t } from "./i18n";
import { errorMessage } from "./journal";
import type { Preferences } from "./models";
import { savePreference } from "./preferences";
import { ScheduleZone } from "./ScheduleZone";
import { ModelSettingsPanel } from "./ModelSettings";

export type SettingsTab = "常规" | "API-KEY";
export function SettingsSidebar({
  tab,
  select,
}: {
  tab: SettingsTab;
  select: (tab: SettingsTab) => void;
}) {
  return (
    <Sidebar
      label={t("设置")}
      groups={[
        {
          id: "settings",
          weight: 1,
          content: (
            <DewContainer motion>
              {(["常规", "API-KEY"] as const).map((item) => (
                <DewButton
                  key={item}
                  collision
                  aria-pressed={tab === item}
                  onClick={() => select(item)}
                >
                  {t(item)}
                </DewButton>
              ))}
            </DewContainer>
          ),
        },
      ]}
    />
  );
}

export function Settings({
  preferences,
  tab,
}: {
  preferences: Preferences;
  tab: SettingsTab;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [installed, setInstalled] = useState(false);
  async function save(action: () => Promise<void>) {
    setBusy(true);
    setError("");
    setInstalled(false);
    try {
      await action();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }
  async function importFile(file: File) {
    const text = await file.text();
    let pack: unknown;
    try {
      pack = JSON.parse(text);
    } catch {
      throw new Error(t("语言包不是有效的 JSON 文件"));
    }
    await savePreference("import_language_pack", { pack });
    setInstalled(true);
  }
  return (
    <main className="journal-page preferences-page">
      <header className="page-heading">
        <h1>{t(tab)}</h1>
      </header>
      {tab === "常规" ? (
        <fieldset disabled={busy}>
          <DataDirectorySetting />
          <label>
            {t("界面语言")}
            <select
              value={preferences.language}
              onChange={(e) =>
                void save(() =>
                  savePreference("set_language", { locale: e.target.value }),
                )
              }
            >
              <option value="zh-CN">简体中文</option>
              <option value="en">English</option>
              {preferences.packs.map((pack) => (
                <option key={pack.locale} value={pack.locale}>
                  {pack.name}
                </option>
              ))}
            </select>
          </label>
          <label>
            {t("导入本地语言包（JSON）")}
            <input
              type="file"
              accept=".json,application/json"
              onChange={(e) => {
                const file = e.target.files?.[0];
                e.target.value = "";
                if (file) void save(() => importFile(file));
              }}
            />
          </label>
          {installed && (
            <p role="status">{t("语言包已导入，可在界面语言中选择。")}</p>
          )}
          <ScheduleZone
            settings
            zone={preferences.zone}
            onChange={(zone) =>
              void save(() => savePreference("set_region", { zone }))
            }
          />
        </fieldset>
      ) : (
        <ModelSettingsPanel />
      )}
      {tab === "常规" && error && (
        <p className="feedback error" role="alert">
          {error}
        </p>
      )}
    </main>
  );
}
