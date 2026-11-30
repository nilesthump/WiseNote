import { useEffect, useLayoutEffect, useState } from "react";
import { getCurrentWindow, PhysicalPosition } from "@tauri-apps/api/window";
import { bubbleHeightAt } from "./bubbleMotion";
import "./bubble.css";

export function BubbleWindow() {
  const [params] = useState(() => new URLSearchParams(location.search));
  const [bursting, setBursting] = useState(false);

  useLayoutEffect(() => {
    document.documentElement.lang = params.get("language") ?? "zh-CN";
    document.documentElement.classList.add("bubble-surface");
    return () => document.documentElement.classList.remove("bubble-surface");
  }, [params]);

  useEffect(() => {
    const win = getCurrentWindow();
    if (bursting) {
      const timer = setTimeout(() => void win.close(), 180);
      return () => clearTimeout(timer);
    }

    const x = Number(params.get("x"));
    const start = Number(params.get("start"));
    const top = Number(params.get("top"));
    let active = true;
    let timer: ReturnType<typeof setTimeout>;

    async function display() {
      await win.setPosition(new PhysicalPosition(x, start));
      if (!active) return;
      await win.show();
      if (params.get("rising") !== "true") return;
      const began = performance.now();
      async function advance() {
        if (!active) return;
        const y = bubbleHeightAt(start, top, performance.now() - began);
        await win.setPosition(new PhysicalPosition(x, y));
        if (!active) return;
        if (y === top) setBursting(true);
        else timer = setTimeout(() => void advance().catch(closeOnError), 32);
      }
      await advance();
    }
    function closeOnError(cause: unknown) {
      if (!active) return;
      console.error("桌面气泡显示失败", cause);
      void win.close();
    }
    void display().catch(closeOnError);
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [params, bursting]);

  return (
    <button
      type="button"
      className={`desktop-bubble${bursting ? " bursting" : ""}`}
      onClick={() => setBursting(true)}
      title={params.get("dismiss") ?? "点击关闭提示"}
    >
      {params.get("text")}
    </button>
  );
}
