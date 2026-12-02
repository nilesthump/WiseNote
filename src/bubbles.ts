import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import {
  bindTaskBubble,
  bubbleFrame,
  type BubbleMonitor,
} from "./bubbleMotion";
import { t } from "./i18n";

type BubbleOptions = { rising?: boolean; signal?: AbortSignal };

async function createBubbleWindow(
  label: string,
  monitor: BubbleMonitor,
  text: string,
  options: BubbleOptions,
) {
  const frame = bubbleFrame(monitor);
  const params = new URLSearchParams({
    view: "bubble",
    text,
    dismiss: t("点击关闭提示"),
    language: document.documentElement.lang,
    rising: String(options.rising ?? true),
    x: String(frame.x),
    start: String(frame.start),
    top: String(frame.top),
    width: String(frame.width),
    height: String(frame.height),
  });
  if (options.signal) params.set("taskChannel", label);
  const scale = monitor.scaleFactor;
  const win = new WebviewWindow(label, {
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
  const label = `bubble-${crypto.randomUUID()}`;
  let win: WebviewWindow | undefined;
  let dismissed = false;
  const unbind =
    options.signal &&
    bindTaskBubble(options.signal, window, new BroadcastChannel(label), () => {
      dismissed = true;
      void win?.close().catch(() => {});
    });
  try {
    if (dismissed) return;
    // currentMonitor() in the JS API omits the native command's window label.
    const monitor = await invoke<BubbleMonitor | null>(
      "plugin:window|current_monitor",
      {
        label: "main",
      },
    );
    if (dismissed) return;
    if (!monitor) throw new Error(t("无法定位主窗口所在的显示器"));
    win = await createBubbleWindow(label, monitor, text, options);
    // The task may have ended while Tauri was creating the hidden window.
    if (dismissed) await win.close();
  } catch (cause) {
    unbind?.();
    throw cause;
  }
}
