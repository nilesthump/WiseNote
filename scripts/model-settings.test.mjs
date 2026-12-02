import { testInEdge } from "./edge-fixture.mjs";

async function configureModel() {
  history.replaceState(null, "", "?view=settings");
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("page-settings");
  window.isTauri = true;
  const settings = {
    baseUrl: "https://example.test/v1",
    model: "old",
    keyStatus: "unreadable",
  };
  const changes = [];
  let failNext = false;
  mockIPC(
    (command, args) => {
      switch (command) {
        case "get_preferences":
          return {
            country: "CN",
            zone: "Asia/Shanghai",
            language: "en",
            packs: [],
          };
        case "get_app_info":
          return { name: "WiseNote", version: "test" };
        case "get_data_directory":
          return { path: "C:\\WiseNote" };
        case "get_model_settings":
          return { ...settings };
        case "set_model_setting": {
          const { field, value } = args.request;
          changes.push({ field, value });
          if (field === "baseUrl" && value === "bad")
            throw {
              source: "settings",
              message: "请输入 HTTP 或 HTTPS 地址，移除凭据、查询参数及片段",
            };
          if (failNext) {
            failNext = false;
            throw { source: "filesystem", message: "Write failed" };
          }
          if (field === "apiKey")
            settings.keyStatus = value ? "ready" : "missing";
          else if (
            field === "baseUrl" &&
            value === "https://local.test/v2/chat/completions/"
          )
            settings.baseUrl = "https://local.test/v2";
          else settings[field] = value.trim();
          return { ...settings };
        }
        default:
          return false;
      }
    },
    { shouldMockEvents: true },
  );
  await import("/src/main.tsx");
  const wait = async (reason, check) => {
    for (let i = 0; i < 150; i++) {
      if (check()) return;
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
    throw Error(reason);
  };
  const edit = async (input, value) => {
    input.focus();
    Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value",
    ).set.call(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
    await new Promise((resolve) => setTimeout(resolve, 0));
  };
  const enter = (input) =>
    input.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Enter", bubbles: true }),
    );
  const form = () => document.querySelector(".preferences-page");
  await wait(
    "Settings did not load",
    () => document.querySelectorAll("aside button").length === 2,
  );
  const [general, api] = document.querySelectorAll("aside button");
  api.click();
  await wait("Missing recovery instructions", () =>
    document
      .querySelector("#apiKey-hint")
      ?.textContent.includes("Enter a new key"),
  );
  const [base, key, model] = form().querySelectorAll("input");
  if (
    !document
      .getElementById(base.getAttribute("aria-describedby"))
      ?.textContent.includes("full /chat/completions URL")
  )
    throw Error("Missing instructions for full endpoint URLs");
  if (
    base.value !== settings.baseUrl ||
    model.value !== settings.model ||
    key.type !== "password" ||
    key.value ||
    !key.placeholder
  )
    throw Error("Expected a saved endpoint, model and masked key");
  key.focus();
  key.blur();
  await edit(model, "new-model");
  enter(model);
  await wait(
    "Enter did not save the model",
    () => settings.model === "new-model" && !model.readOnly,
  );
  if (changes.length !== 1 || settings.keyStatus !== "unreadable")
    throw Error("An untouched key or duplicate Enter/blur event was submitted");
  await edit(key, "fixture-key");
  key.blur();
  await wait(
    "Key recovery did not update its status",
    () =>
      settings.keyStatus === "ready" &&
      !document.querySelector("#apiKey-hint") &&
      key.value === "",
  );
  if (!key.placeholder || changes.length !== 2)
    throw Error("The replacement was not masked or was saved twice");
  await edit(base, "bad");
  base.blur();
  await wait("Invalid endpoint feedback was not localized", () =>
    form()
      .querySelector('[role="alert"]')
      ?.textContent.includes("Enter an HTTP or HTTPS URL. Remove credentials"),
  );
  failNext = true;
  await edit(base, "https://local.test/v2/chat/completions/");
  base.blur();
  await wait("Write error was not reported", () =>
    form()
      .querySelector('[role="alert"]')
      ?.textContent.includes("Write failed"),
  );
  if (
    base.value !== "https://local.test/v2/chat/completions/" ||
    settings.baseUrl !== "https://example.test/v1"
  )
    throw Error("Failed save lost the draft or changed the previous setting");
  base.focus();
  enter(base);
  await wait(
    "Retry did not save",
    () =>
      base.value === "https://local.test/v2" &&
      !form().querySelector('[role="alert"]'),
  );
  form().querySelector(".model-setting button").click();
  await wait(
    "Explicit clear did not remove the key",
    () =>
      settings.keyStatus === "missing" &&
      !key.placeholder &&
      !form().querySelector(".model-setting button"),
  );
  if (changes.at(-1).field !== "apiKey" || changes.at(-1).value !== "")
    throw Error("Clear did not send an explicit empty key");
  general.click();
  await wait("API settings did not close", () => !base.isConnected);
  api.click();
  await wait(
    "Reopened settings did not show the saved API prefix",
    () =>
      form().querySelector('input[name="baseUrl"]')?.value ===
      "https://local.test/v2",
  );
}

testInEdge(
  "model settings autosave each field, retain failed edits and recover a masked key",
  configureModel,
  { realTime: true },
);
