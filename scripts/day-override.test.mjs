import { testInEdge } from "./edge-fixture.mjs";

async function changeDay() {
  const date = "2045-12-01";
  history.replaceState(null, "", "?view=day&entryDate=" + date);
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("journal-day");
  window.isTauri = true;
  let status = "default";
  let country = "CN";
  const requests = [];
  mockIPC(
    (command, args) => {
      if (command === "get_preferences")
        return {
          country,
          language: "zh-CN",
          zone: country === "CN" ? "Asia/Shanghai" : "Asia/Tokyo",
          packs: [],
        };
      if (command === "get_app_info")
        return { name: "WiseNote", version: "test" };
      if (command === "list_journal_entries")
        return { entries: [], hasMore: false };
      if (command === "set_calendar_override") {
        if (args.request.day !== date || args.request.country !== country)
          throw Error("Incorrect override target");
        status = args.request.status;
        requests.push(status);
      }
      if (
        command === "get_calendar_days" ||
        command === "set_calendar_override"
      ) {
        const row = {
          country,
          day: date,
          dayKind: "unknown",
          effectiveKind: status === "default" ? "unknown" : status,
          label: "",
          sourceVersion: "",
          overrideStatus: status,
        };
        return command === "get_calendar_days" ? [row] : row;
      }
      return false;
    },
    { shouldMockEvents: true },
  );
  await import("/src/main.tsx");
  async function waitFor(predicate) {
    for (let i = 0; i < 100; i++) {
      if (predicate()) return;
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
    throw Error("Date details did not reflect the saved override");
  }
  const warning = () =>
    document.querySelector(".day-status [role=status]")?.textContent;
  await waitFor(() => warning()?.includes(date));
  for (const value of ["workday", "holiday", "default"]) {
    const select = document.querySelector(".day-status select");
    select.value = value;
    select.dispatchEvent(new Event("change", { bubbles: true }));
    await waitFor(
      () =>
        requests.at(-1) === value &&
        !select.disabled &&
        select.value === value &&
        (value === "default" ? !!warning() : !warning()),
    );
  }
  country = "JP";
  const channel = new BroadcastChannel("wisenote-preferences");
  channel.postMessage(null);
  await waitFor(
    () =>
      document.querySelector(".day-status p")?.textContent.includes("日本") &&
      warning()?.includes(date),
  );
  channel.close();
}

testInEdge(
  "day details allow both overrides and restoration for an unpublished date",
  changeDay,
  { realTime: true },
);
