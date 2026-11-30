import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { existsSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { promisify } from "node:util";
import { createServer } from "vite";

const edge = ["ProgramFiles(x86)", "ProgramFiles"]
  .filter((key) => process.env[key])
  .map((key) => join(process.env[key], "Microsoft/Edge/Application/msedge.exe"))
  .find(existsSync);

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
  document.body.dataset.result = "passed";
}

test(
  "schedule and exposed date button both receive pointer hits in Edge",
  {
    skip: !edge && "Microsoft Edge is unavailable",
  },
  async (t) => {
    const profile = await mkdtemp(join(tmpdir(), "wisenote-calendar-hit-"));
    t.after(() =>
      rm(profile, {
        recursive: true,
        force: true,
        maxRetries: 5,
        retryDelay: 200,
      }),
    );
    const server = await createServer({
      logLevel: "error",
      server: { host: "127.0.0.1", port: 0, hmr: false },
      plugins: [
        {
          name: "calendar-hit-fixture",
          transformIndexHtml(html) {
            return html.replace(
              'src="/src/main.tsx"></script>',
              `> (${checkHitTargets.toString()})().catch(error => { document.body.dataset.result = error.message; });</script>`,
            );
          },
        },
      ],
    });
    t.after(() => server.close());
    await server.listen();
    const url = server.resolvedUrls.local[0] + "?zone=UTC";
    const { stdout } = await promisify(execFile)(
      edge,
      [
        "--headless",
        "--disable-gpu",
        "--no-first-run",
        "--window-size=1000,800",
        "--virtual-time-budget=6000",
        "--dump-dom",
        "--user-data-dir=" + profile,
        url,
      ],
      { timeout: 45_000, windowsHide: true },
    );
    assert.equal(
      stdout.match(/<body[^>]*data-result="([^"]*)"/)?.[1],
      "passed",
    );
  },
);
