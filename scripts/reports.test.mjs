import { testInEdge } from "./edge-fixture.mjs";

async function readSnapshot() {
  const key = { kind: "week", periodStart: "2026-11-29" };
  history.replaceState(null, "", "?view=report&" + new URLSearchParams(key));
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  const { emit } = await import("/node_modules/@tauri-apps/api/event.js");
  mockWindows("page-report");
  window.isTauri = true;
  let revision = 1;
  let reads = 0;
  mockIPC(
    (cmd) => {
      if (cmd === "get_preferences")
        return {
          country: "CN",
          zone: "Asia/Shanghai",
          language: "en",
          packs: [],
        };
      if (cmd === "get_report_status") return { running: false, revision };
      if (cmd === "get_report") {
        reads++;
        return {
          html:
            revision === 1
              ? '<h1>Week 1</h1><details open><summary>Notes</summary><p>Summary</p></details><a href="/unused">Source</a><img src="/unused"><style>p { color: blue }</style>'
              : "<section><h2>Week 2</h2><p>Summary</p></section>",
          revision,
          cutoff: "2026-12-03",
        };
      }
      return false;
    },
    { shouldMockEvents: true },
  );
  await import("/src/main.tsx");
  const wait = async (condition, message) => {
    for (let i = 0; i < 100; i++) {
      if (condition()) return;
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
    throw Error(message);
  };
  await wait(
    () => document.querySelector("iframe")?.srcdoc.includes("Week 1"),
    "No report snapshot",
  );
  const frame = document.querySelector("iframe");
  if (
    frame.getAttribute("sandbox") !== "" ||
    !frame.srcdoc.includes("<details open") ||
    !frame.srcdoc.includes("default-src") ||
    /<img|<style|href=/i.test(frame.srcdoc)
  )
    throw Error("Unexpected reader permissions or markup");
  if (
    !document.querySelector(".report-meta").textContent.includes("2026-12-03")
  )
    throw Error("Missing source cutoff");
  revision++;
  await emit("report-state", key);
  await wait(
    () =>
      document
        .querySelector('[role="status"]')
        ?.textContent.includes("Refresh"),
    "Missing update notification",
  );
  if (reads !== 1 || !frame.srcdoc.includes("Week 1"))
    throw Error("A notification replaced the displayed version");
  document.querySelector('[aria-label="Refresh"]').click();
  await wait(
    () =>
      frame.srcdoc.includes("<summary>Week 2</summary>") &&
      !document.querySelector('[role="status"]'),
    "Refresh did not load the new snapshot",
  );
}

testInEdge(
  "saved weekly snapshots stay isolated, retain folding markup and refresh only on request",
  readSnapshot,
  { realTime: true },
);

async function generateMonth() {
  history.replaceState(null, "", "?view=months&mode=reports&month=2026-12");
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("calendar-months");
  window.isTauri = true;
  let revision = 0;
  let calls = 0;
  let complete;
  let fail;
  mockIPC(
    (cmd, args) => {
      if (cmd === "get_preferences")
        return {
          country: "CN",
          zone: "Asia/Shanghai",
          language: "zh-CN",
          packs: [],
        };
      if (cmd === "get_report_status")
        return {
          running: false,
          revision: args.key.periodStart === "2026-12-01" ? revision : 0,
        };
      if (cmd === "generate_report") {
        calls++;
        if (args.key.kind !== "month" || args.key.periodStart !== "2026-12-01")
          throw Error("Wrong period");
        return new Promise((resolve, reject) => {
          complete = () => resolve(++revision);
          fail = () => reject({ source: "model", message: "HTTP 429" });
        });
      }
      return false;
    },
    { shouldMockEvents: true },
  );
  await import("/src/main.tsx");
  const wait = async (condition, message) => {
    for (let i = 0; i < 100; i++) {
      if (condition()) return;
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
    throw Error(message);
  };
  const row = () => document.querySelector('[data-period-start="2026-12-01"]');
  const open = () => row().querySelector(".period-dew").click();
  const button = (text) =>
    [...row().querySelectorAll("button")].find((b) => b.textContent === text);
  await wait(row, "Missing month grid");
  open();
  await wait(
    () => button("生成月报") && !button("生成月报").disabled,
    "Missing first generation action",
  );
  button("生成月报").click();
  await wait(
    () => button("生成中")?.disabled && calls === 1,
    "First generation did not disable the control",
  );
  complete();
  await wait(() => button("查看月报"), "Missing committed report");
  button("重新生成").click();
  await wait(
    () => document.querySelector("dialog[open]"),
    "Missing confirmation",
  );
  if (calls !== 1) throw Error("Regenerated before confirmation");
  document.querySelector("dialog .actions button").click();
  await wait(() => calls === 2, "Missing regeneration");
  fail();
  await wait(
    () =>
      document
        .querySelector("dialog [role=alert]")
        ?.textContent.includes("429"),
    "Endpoint failure was not shown",
  );
  document.querySelector("dialog .actions button").click();
  open();
  await wait(
    () => !button("重新生成")?.disabled && button("查看月报"),
    "Failed regeneration lost the old report",
  );
}

testInEdge(
  "monthly report actions confirm regeneration, show pending state and retain the old version on failure",
  generateMonth,
  { realTime: true },
);
