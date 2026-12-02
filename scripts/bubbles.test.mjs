import assert from "node:assert/strict";
import test from "node:test";
import { bubbleFrame, bubbleHeightAt } from "../src/bubbleMotion.ts";
import { testInEdge } from "./edge-fixture.mjs";

test("physical frames sample both axes including work area edges at 150% DPI", () => {
  const monitor = {
    scaleFactor: 1.5,
    workArea: {
      position: { x: -1920, y: -250 },
      size: { width: 1920, height: 1000 },
    },
  };
  for (const [rx, ry, x, y] of [
    [0, 0.99999, -1920, 636],
    [0.99999, 0, -378, -250],
    [0.25, 0.75, -1535, 415],
  ]) {
    const samples = [rx, ry];
    const frame = bubbleFrame(monitor, () => samples.shift());
    assert.deepEqual(frame, {
      x,
      start: y,
      top: -250,
      width: 378,
      height: 114,
    });
    assert.equal(bubbleHeightAt(y, frame.top, 0), y);
    assert.equal(
      bubbleHeightAt(y, frame.top, 6923),
      Math.round((y + frame.top) / 2),
    );
    assert.equal(bubbleHeightAt(y, frame.top, 13846), frame.top);
    assert.equal(bubbleHeightAt(y, frame.top, 15000), frame.top);
  }
});

test("a work area smaller than the bubble clamps both physical dimensions", () => {
  const frame = bubbleFrame({
    scaleFactor: 1.75,
    workArea: {
      position: { x: 3200, y: 60 },
      size: { width: 280, height: 92 },
    },
  });
  assert.deepEqual(frame, {
    x: 3200,
    start: 60,
    top: 60,
    width: 280,
    height: 92,
  });
});

async function checkBubbleCreation() {
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("page-origin", "main");
  const { showBubble } = await import("/src/bubbles.ts");
  const left = {
    scaleFactor: 1.5,
    workArea: {
      position: { x: -1920, y: -250 },
      size: { width: 1920, height: 1000 },
    },
  };
  const right = {
    scaleFactor: 1,
    workArea: {
      position: { x: 0, y: 40 },
      size: { width: 1920, height: 1040 },
    },
  };
  let mainMonitor = left;
  const created = [],
    closed = [];
  let monitorRequests = 0;
  let onCreate;
  mockIPC(async (cmd, args) => {
    if (cmd === "plugin:window|current_monitor") {
      monitorRequests++;
      if (args.label !== "main")
        throw Error("Used the originating child's monitor");
      return mainMonitor;
    }
    if (cmd === "plugin:webview|create_webview_window") {
      created.push(args.options);
      onCreate?.();
      return;
    }
    if (cmd === "plugin:window|close") {
      closed.push(args.label);
      return;
    }
    throw Error("Unexpected command: " + cmd);
  });
  const task = new AbortController();
  const other = new AbortController();
  await showBubble("left", { signal: task.signal, rising: false });
  mainMonitor = right;
  await showBubble("right", { signal: other.signal, rising: false });
  await showBubble("saved");
  if (
    monitorRequests !== 3 ||
    new Set(created.map((w) => w.label)).size !== 3
  ) {
    throw Error("Each bubble should query main and receive its own window");
  }
  for (const [i, monitor] of [left, right, right].entries()) {
    const w = created[i],
      query = new URL(w.url, location.href).searchParams;
    const { position, size } = monitor.workArea;
    const x = Number(query.get("x")),
      y = Number(query.get("start"));
    const width = Number(query.get("width")),
      height = Number(query.get("height"));
    if (
      width !== 252 * monitor.scaleFactor ||
      height !== 76 * monitor.scaleFactor ||
      x < position.x ||
      y < position.y ||
      x + width > position.x + size.width ||
      y + height > position.y + size.height ||
      Number(query.get("top")) !== position.y ||
      w.visible ||
      (i < 2
        ? w.parent !== "page-origin" || query.get("taskChannel") !== w.label
        : w.parent !== undefined || query.has("taskChannel"))
    ) {
      throw Error("Window geometry or task ownership mismatch: " + w.url);
    }
  }
  const click = new BroadcastChannel(created[0].label);
  click.postMessage("dismiss");
  click.close();
  for (let i = 0; i < 50 && !closed.length; i++)
    await new Promise((r) => setTimeout(r, 20));
  if (closed.join() !== created[0].label)
    throw Error("Click did not dismiss just the first window");
  task.abort();
  window.dispatchEvent(new Event("pagehide"));
  other.abort();
  if (
    closed.join() !==
    created
      .slice(0, 2)
      .map((w) => w.label)
      .join()
  )
    throw Error("Duplicate or unrelated closure");
  // Task termination while native window creation is in flight.
  const short = new AbortController();
  onCreate = () => short.abort();
  await showBubble("short", { signal: short.signal });
  await showBubble("already ended", { signal: short.signal });
  if (
    closed.length !== 3 ||
    closed[2] !== created[3].label ||
    created.length !== 4
  ) {
    throw Error("A canceled task created an orphan window");
  }
}

testInEdge(
  "showBubble follows main across screens and cleans up each task once",
  checkBubbleCreation,
  { realTime: true },
);
