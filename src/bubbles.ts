import { t } from "./i18n";
import {
  getAllWindows,
  getCurrentWindow,
  primaryMonitor,
} from "@tauri-apps/api/window";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import {
  availableBubbleSlot,
  bindTaskBubble,
  bubbleFrame,
} from "./bubbleMotion";

type BubbleOptions = { rising?: boolean; signal?: AbortSignal };

async function createBubbleWindow(text: string, options: BubbleOptions) {
  const [windows, monitor] = await Promise.all([
    getAllWindows(),
    primaryMonitor(),
  ]);
  if (!monitor) throw new Error(t("无法定位桌面主屏幕"));
  const slot = availableBubbleSlot(windows.map((win) => win.label));
  const scale = monitor.scaleFactor;
  const frame = bubbleFrame(monitor.workArea, scale, slot);
  const params = new URLSearchParams({
    view: "bubble",
    text,
    dismiss: t("点击关闭提示"),
    language: document.documentElement.lang,
    rising: String(options.rising ?? true),
    x: String(frame.x),
    start: String(frame.start),
    top: String(frame.top),
  });
  const win = new WebviewWindow(`bubble-${slot}-${crypto.randomUUID()}`, {
    title: t("智记提示"),
    url: `index.html?${params}`,
    x: frame.x / scale,
    y: frame.start / scale,
    width: frame.width / scale,
    height: frame.height / scale,
    visible: false,
    transparent: true,
    shadow: false,
    noRedirectionBitmap: true,
    decorations: false,
    focus: false,
    focusable: false,
    resizable: false,
    alwaysOnTop: true,
    skipTaskbar: true,
    parent: options.signal ? getCurrentWindow().label : undefined,
  });
  await new Promise<void>((resolve, reject) => {
    win.once("tauri://created", () => resolve()).catch(reject);
    win.once("tauri://error", (event) => reject(event.payload)).catch(reject);
  });
  return win;
}

export async function showBubble(text: string, options: BubbleOptions = {}) {
  let win: WebviewWindow | undefined;
  let dismissed = false;
  const dismiss = () => {
    dismissed = true;
    // Click or expiry can already have destroyed this particular window.
    void win?.close().catch(() => {});
  };
  // Bind before waiting for another window to release the shared placement lock.
  if (options.signal) bindTaskBubble(options.signal, window, dismiss);
  await navigator.locks.request("wisenote-desktop-bubbles", async () => {
    if (dismissed) return;
    win = await createBubbleWindow(text, options);
    if (dismissed) dismiss();
  });
}
