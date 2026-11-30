import { isTauri } from "@tauri-apps/api/core";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";

export async function openPageWindow(
  prefix: string,
  title: string,
  params: URLSearchParams,
) {
  if (!isTauri()) throw new Error("请在桌面应用中打开独立窗口。");
  params.set("title", title);
  const win = new WebviewWindow(`${prefix}-${crypto.randomUUID()}`, {
    title,
    url: `index.html?${params}`,
    width: 640,
    height: 560,
    minWidth: 360,
    minHeight: 360,
    decorations: false,
  });
  await new Promise<void>((resolve, reject) => {
    win.once("tauri://created", () => resolve()).catch(reject);
    win.once("tauri://error", (event) => reject(event.payload)).catch(reject);
  });
}
