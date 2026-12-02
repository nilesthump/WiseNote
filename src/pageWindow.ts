import { t } from "./i18n";
import { isTauri } from "@tauri-apps/api/core";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";

export function translatedWindowTitle(title: string) {
  const [page, date] = title.split(" · ");
  return date && /^\d{4}-\d{2}-\d{2}$/.test(date)
    ? t("{page} · {date}", { page: t(page), date })
    : t(title);
}

export async function openPageWindow(
  prefix: string,
  title: string,
  params: URLSearchParams,
) {
  if (!isTauri()) throw new Error(t("请在桌面应用中打开独立窗口。"));
  params.set("title", title);
  const win = new WebviewWindow(`${prefix}-${crypto.randomUUID()}`, {
    title: translatedWindowTitle(title),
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
