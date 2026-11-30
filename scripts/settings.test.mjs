import { testInEdge } from "./edge-fixture.mjs";

async function configureSettings() {
  history.replaceState(null, "", "?view=settings&title=设置");
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("page-settings");
  window.isTauri = true;
  const state = {
    language: "zh-CN",
    country: "CN",
    zone: "Asia/Shanghai",
    packs: [],
  };
  mockIPC(
    (cmd, args) => {
      switch (cmd) {
        case "get_model_settings":
          return { baseUrl: "", model: "", keyStatus: "missing" };
        case "get_preferences":
          return structuredClone(state);
        case "import_language_pack":
          state.packs.push(args.pack);
          break;
        case "set_language":
          state.language = args.locale;
          break;
        case "set_region":
          state.zone = args.zone;
          state.country = "JP";
          break;
        case "get_app_info":
          return { name: "WiseNote", version: "test" };
        default:
          return false;
      }
      return structuredClone(state);
    },
    { shouldMockEvents: true },
  );
  await import("/src/main.tsx");
  const waitFor = async (message, test) => {
    for (let i = 0; i < 100; i++) {
      if (test()) return;
      await new Promise((resolve) => setTimeout(resolve, 25));
    }
    throw Error(message);
  };
  const select = (element, value) => {
    element.value = value;
    element.dispatchEvent(new Event("change", { bubbles: true }));
  };
  const chooseFile = (contents) => {
    const transfer = new DataTransfer();
    transfer.items.add(
      new File([contents], "fr.json", { type: "application/json" }),
    );
    const picker = document.querySelector('input[type="file"]');
    picker.files = transfer.files;
    picker.dispatchEvent(new Event("change", { bubbles: true }));
  };
  await waitFor(
    "General settings should open first",
    () => document.querySelector("h1")?.textContent === "常规",
  );
  const tabs = document.querySelectorAll("aside button");
  if (
    tabs.length !== 2 ||
    tabs[0].textContent !== "常规" ||
    tabs[1].textContent !== "API-KEY"
  )
    throw Error("Settings navigation order is incorrect");
  chooseFile("{");
  await waitFor("Malformed JSON should be reported", () =>
    document.querySelector('[role="alert"]')?.textContent.includes("JSON"),
  );
  const pack = {
    locale: "fr",
    name: "Français",
    messages: {
      设置: "Paramètres",
      常规: "Général",
      "日本 · 东京": "Japon · Tokyo",
    },
  };
  chooseFile(JSON.stringify(pack));
  const language = document.querySelector(".preferences-page select");
  await waitFor(
    "Imported language should appear in the selector",
    () =>
      language.querySelector('option[value="fr"]')?.textContent === "Français",
  );
  if (state.language !== "zh-CN" || state.packs.length !== 1)
    throw Error("Import must preserve the selected language");
  select(language, "fr");
  await waitFor(
    "Selected pack should localize the page and window",
    () =>
      document.querySelector("h1").textContent === "Général" &&
      document.title === "Paramètres",
  );
  const region = document.querySelector(".schedule-zone select");
  select(region, "Asia/Tokyo");
  await waitFor(
    "Regional preference should survive a state reload",
    () =>
      state.zone === "Asia/Tokyo" &&
      region.selectedOptions[0].textContent === "Japon · Tokyo" &&
      !region.matches(":disabled"),
  );
  tabs[1].click();
  await waitFor(
    "API-KEY tab should show its own content",
    () =>
      document.querySelector("h1").textContent === "API-KEY" &&
      !document.querySelector('input[type="file"]'),
  );
  tabs[0].click();
  await waitFor(
    "General tab should retain saved selections",
    () =>
      document.querySelector(".schedule-zone select")?.value === "Asia/Tokyo" &&
      document.querySelector(".preferences-page select")?.value === "fr",
  );
}

testInEdge(
  "general settings import a local pack, select a region and switch tabs",
  configureSettings,
  { realTime: true },
);
