import assert from "node:assert/strict";
import { test } from "node:test";
import {
  calendarLabel,
  setLanguage,
  t,
  translateDiagnostic,
  translateEndpointError,
} from "../src/i18n.ts";
import { testInEdge } from "./edge-fixture.mjs";

test("local language packs interpolate values once and fall back to Simplified Chinese", () => {
  const sunday = new Date("2026-11-29T00:00:00Z");
  setLanguage("en");
  assert.equal(calendarLabel(sunday, "weekday"), "Sunday");
  assert.equal(t("生成日报"), "Generate daily report");
  setLanguage("fr", { "删除“{title}”": "Supprimer « {title} »" });
  assert.equal(
    t("删除“{title}”", { title: "<b>{title}</b>" }),
    "Supprimer « <b>{title}</b> »",
  );
  assert.equal(t("设置"), "设置");
  assert.equal(t("constructor"), "constructor");
  assert.equal(calendarLabel(sunday, "weekday"), "dimanche");
  setLanguage("invalid_locale");
  assert.equal(calendarLabel(sunday, "weekday"), "星期日");
  setLanguage("zh-CN");
  assert.equal(calendarLabel(sunday, "weekday"), "星期日");
  assert.equal(t("删除“{title}”", { title: "正文" }), "删除“正文”");
});

test("endpoint and discovery diagnostics retain their HTTP status in English and Chinese", () => {
  const missing = "模型端点或模型不存在，请检查地址和模型名称（HTTP 404）";
  const discovery =
    "获取模型列表失败，请填写模型名称。模型端点拒绝认证，请检查 API key 和模型权限（HTTP 401）";
  setLanguage("en");
  assert.equal(
    translateEndpointError(missing),
    "Endpoint or model not found. Check the URL and model name. (HTTP 404)",
  );
  assert.equal(
    translateEndpointError(discovery),
    "Could not retrieve the model list. Enter a model name. Authentication failed. Check your API key and model permissions. (HTTP 401)",
  );
  setLanguage("zh-CN");
  assert.equal(translateEndpointError(missing), missing);
  assert.equal(translateEndpointError(discovery), discovery);
});

test("report diagnostics retain both budget counts in the selected language", () => {
  const overBudget =
    "输入上下文过长，输入为 1010 tokens，超过有效输入上限 1000 tokens";
  setLanguage("en");
  assert.equal(
    translateEndpointError(overBudget),
    "The input contains 1010 tokens and exceeds the effective limit of 1000 tokens.",
  );
  assert.equal(
    translateEndpointError("网络异常，已自动重试 3 次"),
    "The network request failed after 3 automatic retries.",
  );
  setLanguage("zh-CN");
  assert.equal(translateEndpointError(overBudget), overBudget);
});

test("local packs translate diagnostic templates without interpreting their arguments", () => {
  const path = "D:\\工作：归档\\{error}";
  setLanguage("fr", {
    "{path}：目标文件已存在，请选择其他目录":
      "Fichier déjà présent dans {path}",
    "{country} 以下日期缺少日历数据，请在日期详情标记工作日或假日：{dates}":
      "Dates manquantes pour {country} : {dates}",
  });
  assert.equal(
    translateDiagnostic(
      "filesystem",
      `${path}：目标文件已存在，请选择其他目录`,
    ),
    `Fichier déjà présent dans ${path}`,
  );
  assert.equal(
    translateDiagnostic(
      "日历",
      "CN 以下日期缺少日历数据，请在日期详情标记工作日或假日：2026-12-01、2026-12-02",
    ),
    "Dates manquantes pour CN : 2026-12-01、2026-12-02",
  );
  const detail = `${path}：Access denied (os error 5)`;
  assert.equal(translateDiagnostic("filesystem", detail), detail);
  setLanguage("zh-CN");
});

async function changeEditorLanguage() {
  history.replaceState(null, "", "?view=new-schedule&title=新增日程");
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("page-language");
  window.isTauri = true;
  let language = "zh-CN";
  mockIPC(
    (cmd) => {
      if (cmd === "get_preferences")
        return {
          language,
          country: "CN",
          zone: "Asia/Shanghai",
          packs: [
            {
              locale: "fr",
              name: "Français",
              messages: { 新增日程: "Nouvel événement" },
            },
          ],
        };
      if (cmd === "get_app_info") return { name: "WiseNote", version: "test" };
      return false;
    },
    { shouldMockEvents: true },
  );
  await import("/src/main.tsx");
  const waitFor = async (predicate) => {
    for (let i = 0; i < 120; i++) {
      if (predicate()) return;
      await new Promise((resolve) => setTimeout(resolve, 25));
    }
    throw Error("The editor did not reflect the selected language");
  };
  await waitFor(() => document.querySelector("h1")?.textContent === "新增日程");
  const name = document.querySelector(".schedule-editor input");
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(
    name,
    "草稿 {name}",
  );
  name.dispatchEvent(new Event("input", { bubbles: true }));
  const channel = new BroadcastChannel("wisenote-preferences");
  language = "en";
  channel.postMessage(null);
  await waitFor(() => document.documentElement.lang === "en");
  if (
    document.title !== "New event" ||
    !document.querySelector('input[aria-label="Start time (year)"]') ||
    !document
      .querySelector(".schedule-range-help")
      .textContent.startsWith("Enter both")
  )
    throw Error(
      "Window title, time controls or validation feedback did not switch to English",
    );
  language = "fr";
  channel.postMessage(null);
  await waitFor(
    () => document.querySelector("h1").textContent === "Nouvel événement",
  );
  channel.close();
  if (
    document.querySelector(".schedule-editor input").value !== "草稿 {name}" ||
    !document.querySelector('input[aria-label="开始时间年"]')
  )
    throw Error(
      "Switching to a partial language pack lost the draft or fallback labels",
    );
}

testInEdge(
  "open editors adopt the saved language without losing their draft",
  changeEditorLanguage,
  { realTime: true },
);
