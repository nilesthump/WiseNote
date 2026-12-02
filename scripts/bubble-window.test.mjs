import { testInEdge } from "./edge-fixture.mjs";

async function checkPuncture(reducedMotion) {
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("bubble-test");
  let shows = 0;
  let closes = 0;
  mockIPC((command) => {
    if (command === "plugin:window|show") shows++;
    if (command === "plugin:window|close") closes++;
  });
  const name = crypto.randomUUID();
  const task = new BroadcastChannel(name);
  let dismissals = 0;
  task.onmessage = ({ data }) => {
    if (data === "dismiss") dismissals++;
  };
  const taskParam = reducedMotion ? "&taskChannel=" + name : "";
  history.replaceState(
    null,
    "",
    "?view=bubble&rising=true&top=0&start=300&x=-560&width=252&height=76&text=日报生成中" +
      taskParam,
  );
  await import("/src/main.tsx");
  const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  for (let i = 0; i < 100 && !shows; i++) await delay(20);
  if (shows !== 1) throw Error("The bubble did not appear exactly once");
  const button = document.querySelector(".desktop-bubble");
  const rect = button.getBoundingClientRect();
  const x = reducedMotion ? rect.width - 45 : 35;
  const click = (offset) =>
    button.dispatchEvent(
      new MouseEvent("click", {
        detail: 1,
        clientX: rect.left + offset,
        clientY: rect.top + 22,
        bubbles: true,
      }),
    );
  click(x);
  click(50);
  await delay(10);
  const style = getComputedStyle(button);
  if (
    style.getPropertyValue("--touch-x").trim() !== x + "px" ||
    style.getPropertyValue("--touch-y").trim() !== "22px" ||
    style.getPropertyValue("--retract-edge").trim() !==
      (reducedMotion ? "0%" : "100%")
  )
    throw Error("The tear moved away from the first point of contact");
  if (reducedMotion) {
    if (style.animationName !== "none") throw Error("Reduced motion animated");
  } else {
    if (style.animationName !== "membrane-retract")
      throw Error("Missing membrane animation");
    if (Math.round(parseFloat(style.animationDuration) * 1000) !== 492)
      throw Error("Expected a 320ms rupture at 0.65 playback speed");
  }
  await delay(550);
  task.close();
  if (closes !== Number(!reducedMotion) || dismissals !== Number(reducedMotion))
    throw Error("Expected exactly one dismissal through the window's owner");
}

testInEdge(
  "rising membrane retracts away from its first contact",
  checkPuncture,
  {
    realTime: true,
  },
);
testInEdge(
  "task membrane honors reduced motion and dismisses once",
  checkPuncture,
  {
    reducedMotion: true,
    realTime: true,
  },
);

async function checkExpiry(reducedMotion) {
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  const { createElement } = (await import("/@id/react")).default;
  const { createRoot } = (await import("/@id/react-dom/client")).default;
  const { BubbleWindow } = await import("/src/BubbleWindow.tsx");
  const flightMs = Math.round(9000 / 0.65);
  mockWindows("bubble-flight");
  const calls = [];
  mockIPC((cmd, { value }) => {
    calls.push([cmd.split("|")[1], value?.toJSON().Physical]);
  });

  // Step the two flight timers while letting React and IPC promises settle.
  let now = 0;
  let flightTimer;
  const schedule = window.setTimeout.bind(window);
  window.setTimeout = (fn, ms, ...args) => {
    if (ms !== 32 && ms !== flightMs) return schedule(fn, ms, ...args);
    flightTimer = { due: now + ms, fn };
  };
  Object.defineProperty(performance, "now", { value: () => now });
  async function advance(ms) {
    now += ms;
    if (flightTimer && flightTimer.due <= now) {
      const { fn } = flightTimer;
      flightTimer = undefined;
      fn();
    }
    await new Promise((resolve) => schedule(resolve, 10));
  }
  for (const start of [40, -60]) {
    const top = -60;
    now = 0;
    calls.length = 0;
    const params = new URLSearchParams({
      rising: "true",
      x: "-1530",
      start: String(start),
      top: String(top),
      width: "378",
      height: "114",
    });
    history.replaceState(null, "", "?" + params);
    const root = createRoot(document.getElementById("root"));
    root.render(createElement(BubbleWindow));
    for (let i = 0; i < 100 && !flightTimer; i++) await advance(0);
    const expected = [
      ["set_position", { x: -1530, y: start }],
      ["set_size", { width: 378, height: 114 }],
      ["show", undefined],
    ];
    if (JSON.stringify(calls.slice(0, 3)) !== JSON.stringify(expected))
      throw Error(
        "Position and size must be applied in physical pixels before show",
      );
    await advance(flightMs / 2);
    if (!reducedMotion && start !== top) {
      if (calls.at(-1)?.[1]?.y !== (top + start) / 2)
        throw Error("The window did not move halfway through its flight");
    } else if (calls.length !== 3) throw Error("The stationary bubble moved");
    await advance(flightMs / 2 - 1);
    if (calls.some(([cmd]) => cmd === "close"))
      throw Error("The notification disappeared before the reading interval");
    await advance(33);
    await advance(1000);
    if (calls.filter(([cmd]) => cmd === "close").length !== 1)
      throw Error("The bubble did not close exactly once at expiry");
    root.unmount();
  }
}
testInEdge(
  "bubble applies physical frame before show and closes once at the top",
  checkExpiry,
);
testInEdge(
  "stationary reduced-motion bubble keeps its full reading interval",
  checkExpiry,
  { reducedMotion: true },
);
