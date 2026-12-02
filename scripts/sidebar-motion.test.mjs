import { testInEdge } from "./edge-fixture.mjs";

async function checkSidebar(reducedMotion) {
  const { mockIPC, mockWindows } =
    await import("/node_modules/@tauri-apps/api/mocks.js");
  mockWindows("main");
  window.isTauri = true;
  const motion = "(prefers-reduced-motion: reduce)";
  const opened = [];
  let openedAt;
  let openedDuringBurst = false;
  mockIPC(
    (cmd, args) => {
      if (cmd === "plugin:webview|create_webview_window") {
        opened.push(args.options.url);
        openedAt = performance.now();
        openedDuringBurst ||= !!document.querySelector(".dew-burst-overlay");
      }
      if (cmd === "get_app_info") return { name: "WiseNote", version: "test" };
      if (cmd === "get_preferences")
        return {
          country: "CN",
          zone: "Asia/Shanghai",
          language: "zh-CN",
          packs: [],
        };
      if (cmd === "get_calendar_days") return [];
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
    if (document.querySelector(".dew-burst-overlay"))
      throw Error("Reduced motion still created a burst");
    await delay(30);
    if (opened.length !== 1 || !opened[0].includes("view=settings"))
      throw Error("Settings did not open promptly with reduced motion");
    return;
  }

  const buttons = [first, middle, last, settings];
  const issues = [];
  const bounds = () =>
    buttons.map((button) => {
      // Measure the final position, independent of the current animation frame.
      for (const transition of button.getAnimations()) transition.finish();
      return button.getBoundingClientRect();
    });
  async function pointer(button, entering) {
    button.dispatchEvent(
      new PointerEvent(entering ? "pointerover" : "pointerout", {
        bubbles: true,
        relatedTarget: document.body,
      }),
    );
    for (let i = 0; i < 80; i++) {
      if (Boolean(button.style.getPropertyValue("--dew-shift")) === entering)
        return;
      await delay(25);
    }
    throw Error("Sidebar did not process the pointer event");
  }
  async function checkPush(index) {
    const original = bounds();
    const group = buttons[index].parentElement;
    const box = group.getBoundingClientRect();
    const top = box.top + group.clientTop;
    const left = box.left + group.clientLeft;
    const bottom = top + group.clientHeight;
    const right = left + group.clientWidth;
    await pointer(buttons[index], true);
    const hovered = bounds();
    for (const neighbour of [index - 1, index + 1].filter(
      (i) => i >= 0 && i < 3,
    )) {
      const above = neighbour < index;
      const room = above ? original[0].top - top : bottom - original[2].bottom;
      const displacement =
        (hovered[neighbour].top - original[neighbour].top) * (above ? -1 : 1);
      // At an edge only the available distance can be used.
      if (displacement < Math.min(30, room) - 1)
        issues.push(
          `Button ${index} displaced neighbour ${neighbour} by only ${displacement.toFixed(1)}px with ${room.toFixed(1)}px free`,
        );
    }
    if (
      hovered
        .slice(0, 3)
        .some(
          (r) =>
            r.top < top - 1 ||
            r.bottom > bottom + 1 ||
            r.left < left - 1 ||
            r.right > right + 1,
        )
    )
      issues.push("A navigation button crossed its container boundary");
    if (hovered[3].top !== original[3].top)
      issues.push("Settings moved outside its group");
    await pointer(buttons[index], false);
    if (bounds().some((r, i) => Math.abs(r.top - original[i].top) > 1))
      issues.push("Neighbour positions did not reset on exit");
  }
  for (let index = 0; index < 3; index++) await checkPush(index);
  // Constrain the actual sidebar to the space available in the minimum window.
  const shell = document.querySelector(".window-shell");
  shell.style.height = "360px";
  document.querySelector(".window-sidebar").style.width = "104px";
  for (let index = 0; index < 3; index++) await checkPush(index);
  if (document.hidden)
    throw Error("Headless test page is hidden before activation");
  const contact = middle.getBoundingClientRect();
  const clientX = Math.round(contact.left + contact.width * 0.22);
  const clientY = Math.round(contact.top + contact.height * 0.34);
  const clickedAt = performance.now();
  middle.dispatchEvent(
    new MouseEvent("click", { bubbles: true, detail: 1, clientX, clientY }),
  );
  middle.click();
  if (opened.length)
    issues.push("Navigation started before the burst was visible");
  const burst = document.querySelector(".dew-burst-overlay");
  if (
    !burst ||
    burst.getAttribute("aria-hidden") !== "true" ||
    burst.querySelectorAll(".dew-burst-drop").length < 2 ||
    !burst.querySelector(".dew-burst-shine") ||
    burst.querySelectorAll(".dew-burst-film").length !== 2
  ) {
    issues.push("Missing decorative burst fragments");
  }
  if (
    burst
      ?.getAnimations({ subtree: true })
      .some((animation) => animation.playbackRate !== 0.65)
  )
    issues.push("A burst fragment is playing at the wrong rate");
  function checkOrigin(x, y) {
    const frame = document.querySelector(".dew-burst-frame");
    if (!frame) throw Error("Missing burst at the activation point");
    const shine = frame.querySelector(".dew-burst-shine");
    const [originX, originY] = getComputedStyle(shine)
      .transformOrigin.split(" ")
      .map(parseFloat);
    if (Math.abs(originX - x) > 1 || Math.abs(originY - y) > 1)
      issues.push("Pressure highlight missed the activation point");
    const drops = [...frame.querySelectorAll(".dew-burst-drop")];
    if (
      drops.some(
        (drop) =>
          Math.abs(drop.offsetLeft - x) > 1 || Math.abs(drop.offsetTop - y) > 1,
      )
    )
      issues.push("Droplets missed the rupture point");
  }
  checkOrigin(clientX - contact.left, clientY - contact.top);
  for (let i = 0; i < 80 && !opened.length; i++) await delay(25);
  if (opened.length !== 1 || !opened[0].includes("view=schedules"))
    issues.push("Consecutive activations opened " + opened.length + " windows");
  if (openedAt - clickedAt < 500 / 0.65 - 35)
    issues.push("Navigation interrupted the slowed restoration");
  if (openedDuringBurst || document.querySelector(".dew-burst-overlay"))
    issues.push("Navigation did not wait for the burst to clear");
  if (getComputedStyle(middle).opacity !== "1")
    issues.push("Button did not regain its resting appearance");
  settings.focus();
  settings.click(); // Native keyboard/assistive activation also produces detail 0.
  const keyboardBounds = settings.getBoundingClientRect();
  checkOrigin(keyboardBounds.width / 2, keyboardBounds.height / 2);
  for (let i = 0; i < 80 && opened.length < 2; i++) await delay(25);
  if (opened.length !== 2 || !opened[1].includes("view=settings"))
    issues.push("Keyboard activation did not open settings once");
  if (issues.length) throw Error(issues.join(" / "));
}

testInEdge(
  "sidebar neighbours move, return and burst before opening a single window",
  checkSidebar,
  { realTime: true },
);
testInEdge("sidebar opens promptly with reduced motion", checkSidebar, {
  reducedMotion: true,
});
