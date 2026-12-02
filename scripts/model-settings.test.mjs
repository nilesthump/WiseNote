import { testInEdge } from "./edge-fixture.mjs";

async function configureModel() {
  history.replaceState(null, "", "?view=settings");
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("page-settings");
  window.isTauri = true;
  const profiles = [
    {
      id: 1,
      name: "Old",
      displayName: "Old",
      baseUrl: "https://old.test",
      model: "old",
      keyStatus: "unreadable",
      selected: true,
    },
  ];
  const changes = [];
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
        case "list_model_profiles":
          return structuredClone(profiles);
        case "create_model_profile": {
          const { apiKey, ...metadata } = args.request;
          if (apiKey !== "fixture") throw Error("Missing new key");
          changes.push(command);
          profiles.push({
            ...metadata,
            id: 2,
            displayName: "••••",
            selected: false,
            keyStatus: "ready",
          });
          return;
        }
        case "update_model_profile": {
          const { id, name, baseUrl, model } = args.request;
          if (Object.hasOwn(args.request, "apiKey"))
            throw Error("Edit included a key");
          if (baseUrl === "bad")
            throw {
              source: "settings",
              message: "请输入 HTTP 或 HTTPS 地址，移除凭据、查询参数及片段",
            };
          changes.push(command);
          Object.assign(
            profiles.find((p) => p.id === id),
            {
              name,
              model,
              displayName: name,
              baseUrl: baseUrl.replace(/\/chat\/completions\/$/, ""),
            },
          );
          return;
        }
        case "select_model_profile":
          changes.push(command);
          for (const profile of profiles)
            profile.selected = profile.id === args.id;
          return;
        case "delete_model_profile":
          changes.push(command);
          profiles.splice(
            profiles.findIndex((p) => p.id === args.id),
            1,
          );
          return;
        default:
          return false;
      }
    },
    { shouldMockEvents: true },
  );
  await import("/src/main.tsx");
  const wait = async (message, check) => {
    for (let i = 0; i < 150; i++) {
      if (check()) return;
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
    throw Error(message);
  };
  const page = () => document.querySelector(".preferences-page");
  const rows = () => page().querySelectorAll(".model-profile");
  const input = (name) => page().querySelector(`input[name="${name}"]`);
  const button = (caption, scope = page()) =>
    [...scope.querySelectorAll("button")].find(
      (b) => b.textContent === caption,
    );
  await wait(
    "Settings did not load",
    () => document.querySelectorAll("aside button").length === 2,
  );
  const [general, api] = document.querySelectorAll("aside button");
  api.click();
  await wait("Missing unreadable credential warning", () =>
    page()?.textContent.includes("Add a replacement profile"),
  );
  button("Add profile").click();
  await wait("New profile form did not open", () => input("apiKey"));
  if (
    input("apiKey").type !== "password" ||
    input("apiKey").value ||
    !page()
      .querySelector("#baseUrl-hint")
      .textContent.includes("full /chat/completions URL")
  )
    throw Error("Missing protected key input or endpoint help");
  input("apiKey").value = "fixture";
  input("baseUrl").value = "https://local.test/v2";
  button("Save profile").click();
  await wait("Add did not refresh the list", () => rows().length === 2);
  if (
    !rows()[0].querySelector("input").checked ||
    !rows()[1].textContent.includes("••••") ||
    page().textContent.includes("fixture") ||
    input("apiKey")
  )
    throw Error("Adding a profile changed selection or exposed the key");

  button("Edit profile", rows()[1]).click();
  await wait("Edit did not open", () => input("baseUrl"));
  if (input("name").value || input("apiKey"))
    throw Error("Metadata editor contains a mask or a key field");
  input("name").value = "Local";
  input("model").value = "second";
  input("baseUrl").value = "bad";
  button("Save profile").click();
  await wait("Invalid endpoint feedback was not localized", () =>
    page()
      .querySelector('[role="alert"]')
      ?.textContent.includes("Enter an HTTP or HTTPS URL"),
  );
  if (input("name").value !== "Local" || profiles[1].name)
    throw Error("Failed edit lost draft or modified saved profile");
  input("baseUrl").value = "https://local.test/v2/chat/completions/";
  button("Save profile").click();
  await wait("Saved metadata did not refresh", () =>
    rows()[1]?.textContent.includes("Local"),
  );
  rows()[1].querySelector("input").click();
  await wait(
    "Radio switch did not persist",
    () =>
      profiles[1].selected &&
      !rows()[1].querySelector("input").matches(":disabled"),
  );
  general.click();
  await wait("Settings did not close", () => !rows().length);
  api.click();
  await wait("Reopened list did not render", () => rows().length === 2);
  if (
    !rows()[1].querySelector("input").checked ||
    rows()[0].querySelector("input").checked
  )
    throw Error("Reopened list did not restore selected item");
  button("Edit profile", rows()[1]).click();
  await wait(
    "Reopened editor must show the normalized prefix",
    () => input("baseUrl")?.value === "https://local.test/v2",
  );
  button("Cancel").click();
  await wait("Editor did not close", () => rows().length === 2);
  button("Delete profile", rows()[1]).click();
  await wait(
    "Deleting selected profile did not clear selection",
    () =>
      rows().length === 1 &&
      !rows()[0].querySelector("input").checked &&
      page().textContent.includes("Select or add a model profile"),
  );
  button("Delete profile", rows()[0]).click();
  await wait(
    "Last deletion did not empty the list",
    () => rows().length === 0 && button("Add profile"),
  );
  if (
    changes.join(",") !==
    "create_model_profile,update_model_profile,select_model_profile,delete_model_profile,delete_model_profile"
  )
    throw Error("Unexpected or duplicate mutations");
}

testInEdge(
  "model profiles keep keys write-only, preserve failed drafts and refresh persisted choices",
  configureModel,
  { realTime: true },
);
