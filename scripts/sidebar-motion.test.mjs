import { testInEdge } from "./edge-fixture.mjs";

async function checkSidebar(reducedMotion) {
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("main");
  window.isTauri = true;
  // Run the full interaction even on a host configured for reduced motion.
  const motion = "(prefers-reduced-motion: reduce)";
  if (!reducedMotion && matchMedia(motion).matches) {
    const queryMedia = window.matchMedia.bind(window);
    window.matchMedia = (query) =>
      queryMedia(query === motion ? "not all" : query);
  }
  const opened = [];
  let openedDuringBurst = false;
  mockIPC(
    (cmd, args) => {
      if (cmd === "plugin:webview|create_webview_window") {
        opened.push(args.options.url);
        openedDuringBurst ||= !!document.querySelector(".dew-burst-overlay");
      }
      if (cmd === "get_app_info") return { name: "WiseNote", version: "test" };
      if (cmd === "calendar_schedules") return [];
      return false;
    },
    { shouldMockEvents: true },
  );
  const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  await import("/src/main.tsx");
  for (let i = 0; i < 100 && !document.querySelector(".window-sidebar"); i++)
    await delay(20);
  const [first, middle, last, settings] = document.querySelectorAll(
    ".window-sidebar button",
  );
  if (matchMedia(motion).matches !== reducedMotion) {
    throw Error("Requested browser motion preference was not applied");
  }
  if (reducedMotion) {
    settings.click();
    await delay(30);
    if (opened.length !== 1 || !opened[0].includes("view=settings"))
      throw Error("Settings did not open promptly with reduced motion");
    return;
  }

  const positions = () =>
    [first, last, settings].map((b) => {
      // Dump-DOM's virtual clock can elapse without drawing intermediate CSS
      // transition frames. Sample the final, rendered layout for each state.
      for (const transition of b.getAnimations()) transition.finish();
      return b.getBoundingClientRect().top;
    });
  const original = positions();
  middle.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
  await delay(350);
  const hovered = positions();
  const issues = [];
  if (original[0] - hovered[0] < 4 || hovered[1] - original[1] < 4) {
    issues.push(
      "Adjacent controls moved by only " +
        [original[0] - hovered[0], hovered[1] - original[1]].join(", ") +
        "px",
    );
  }
  if (hovered[2] !== original[2])
    issues.push("Settings moved outside its group");
  middle.dispatchEvent(
    new PointerEvent("pointerout", {
      bubbles: true,
      relatedTarget: document.body,
    }),
  );
  await delay(400);
  if (positions().some((top, i) => Math.abs(top - original[i]) > 1))
    issues.push("Neighbour positions did not reset on exit");

  if (document.hidden)
    throw Error("Headless test page is hidden before activation");
  middle.click();
  middle.click();
  if (opened.length)
    issues.push("Navigation started before the burst was visible");
  const burst = document.querySelector(".dew-burst-overlay");
  if (
    !burst ||
    burst.getAttribute("aria-hidden") !== "true" ||
    burst.querySelectorAll(".dew-burst-drop").length < 2 ||
    !burst.querySelector(".dew-burst-film")
  ) {
    issues.push("Missing decorative burst fragments");
  }
  for (let i = 0; i < 80 && !opened.length; i++) await delay(25);
  if (opened.length !== 1 || !opened[0].includes("view=schedules"))
    issues.push("Consecutive activations opened " + opened.length + " windows");
  if (openedDuringBurst || document.querySelector(".dew-burst-overlay"))
    issues.push("Navigation did not wait for the burst to clear");
  if (issues.length) throw Error(issues.join(" / "));
}

testInEdge(
  "sidebar neighbours move, return and burst before opening a single window",
  checkSidebar,
);
testInEdge("sidebar opens promptly with reduced motion", checkSidebar, {
  reducedMotion: true,
});
