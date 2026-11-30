import { testInEdge } from "./edge-fixture.mjs";
// This function runs inside Edge with only Tauri's desktop commands mocked.
async function checkHitTargets() {
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("main");
  window.isTauri = true;
  const date = new Date().toISOString().slice(0, 7) + "-15";
  mockIPC(
    (cmd) => {
      if (cmd === "get_app_info") return { name: "WiseNote", version: "test" };
      if (cmd === "get_preferences")
        return {
          country: "CN",
          zone: "Asia/Shanghai",
          language: "zh-CN",
          packs: [],
        };
      if (cmd === "get_calendar_days") return [];
      if (cmd === "calendar_schedules")
        return [
          {
            id: 1,
            name: "Hit test",
            startsAt: Date.parse(date + "T09:00Z"),
            endsAt: Date.parse(date + "T10:00Z"),
            isCancelled: false,
          },
        ];
      return false;
    },
    { shouldMockEvents: true },
  );
  await import("/src/main.tsx");
  for (let i = 0; i < 100 && !document.querySelector(".schedule-bar"); i++) {
    await new Promise((resolve) => setTimeout(resolve, 30));
  }
  const day = document.querySelector(`button[aria-label="${date}"]`);
  const bar = document.querySelector(".schedule-bar");
  const d = day.getBoundingClientRect();
  const b = bar.getBoundingClientRect();
  const number = document.createRange();
  number.selectNodeContents(day);
  if (number.getBoundingClientRect().bottom >= b.top) {
    throw Error("The schedule overlaps the date number");
  }
  for (const row of document.querySelectorAll(".calendar-table tbody tr")) {
    const report = row.querySelector(".period-dew").getBoundingClientRect();
    const date = row.querySelector(".calendar-date").getBoundingClientRect();
    if (
      Math.abs(report.top - date.top) > 1 ||
      Math.abs(report.bottom - date.bottom) > 1
    ) {
      throw Error("The weekly report and date buttons are not aligned");
    }
  }
  const x = (b.left + b.right) / 2;
  const target = (y) => document.elementFromPoint(x, y)?.closest("button");
  if (
    b.left < d.left - 1 ||
    b.right > d.right + 1 ||
    b.bottom > d.bottom + 1 ||
    b.top <= d.top
  ) {
    throw Error("The schedule lies outside its date button");
  }
  if (
    target((b.top + b.bottom) / 2) !== bar ||
    target((d.top + b.top) / 2) !== day
  ) {
    throw Error(
      "The schedule or the exposed date area cannot receive pointer input",
    );
  }
}

testInEdge(
  "schedule and exposed date button both receive pointer hits in Edge",
  checkHitTargets,
);
