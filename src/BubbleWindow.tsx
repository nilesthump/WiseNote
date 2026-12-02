import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
  type MouseEvent,
} from "react";
import {
  getCurrentWindow,
  PhysicalPosition,
  PhysicalSize,
} from "@tauri-apps/api/window";
import { bubbleFlightMs, bubbleHeightAt } from "./bubbleMotion";
import { desktopMotionRate } from "./desktopMotion";
import "./bubble.css";

const ruptureMs = Math.round(320 / desktopMotionRate);

interface Puncture {
  x: number;
  y: number;
  retractRight: boolean;
}

function contactPoint(event: MouseEvent<HTMLButtonElement>): Puncture {
  const rect = event.currentTarget.getBoundingClientRect();
  const x = event.detail === 0 ? rect.width / 2 : event.clientX - rect.left;
  const y = event.detail === 0 ? rect.height / 2 : event.clientY - rect.top;
  return { x, y, retractRight: x < rect.width / 2 };
}

export function BubbleWindow() {
  const [params] = useState(() => new URLSearchParams(location.search));
  const [puncture, setPuncture] = useState<Puncture>();
  const closed = useRef(false);

  useLayoutEffect(() => {
    document.documentElement.lang = params.get("language") ?? "zh-CN";
    document.documentElement.classList.add("bubble-surface");
    return () => document.documentElement.classList.remove("bubble-surface");
  }, [params]);

  useEffect(() => {
    const win = getCurrentWindow();
    const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
    let active = true;
    let timer: ReturnType<typeof setTimeout>;

    function dismiss() {
      if (!active || closed.current) return;
      closed.current = true;
      const name = params.get("taskChannel");
      if (name) {
        const channel = new BroadcastChannel(name);
        channel.postMessage("dismiss");
        channel.close();
      } else {
        void win.close();
      }
    }
    function closeOnError(cause: unknown) {
      if (!active) return;
      console.error("桌面气泡显示失败", cause);
      dismiss();
    }

    async function display() {
      const x = Number(params.get("x"));
      const start = Number(params.get("start"));
      const top = Number(params.get("top"));
      const width = Number(params.get("width"));
      const height = Number(params.get("height"));
      await win.setPosition(new PhysicalPosition(x, start));
      if (!active) return;
      await win.setSize(new PhysicalSize(width, height));
      if (!active) return;
      await win.show();
      if (!active || params.get("rising") !== "true") return;
      if (reducedMotion.matches || start === top) {
        timer = setTimeout(dismiss, bubbleFlightMs);
        return;
      }
      const began = performance.now();
      async function advance() {
        if (!active) return;
        const elapsed = performance.now() - began;
        const y = bubbleHeightAt(start, top, elapsed);
        await win.setPosition(new PhysicalPosition(x, y));
        if (!active) return;
        if (elapsed >= bubbleFlightMs) dismiss();
        else timer = setTimeout(() => void advance().catch(closeOnError), 32);
      }
      await advance();
    }

    if (puncture)
      timer = setTimeout(dismiss, reducedMotion.matches ? 0 : ruptureMs);
    else void display().catch(closeOnError);
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [params, puncture]);

  const style = puncture
    ? ({
        "--touch-x": puncture.x + "px",
        "--touch-y": puncture.y + "px",
        "--retract-edge": puncture.retractRight ? "100%" : "0%",
        "--rupture-duration": ruptureMs + "ms",
      } as CSSProperties)
    : undefined;
  return (
    <button
      type="button"
      className={`desktop-bubble${puncture ? " bursting" : ""}`}
      style={style}
      onClick={(event) => {
        const point = contactPoint(event);
        setPuncture((firstPoint) => firstPoint ?? point);
      }}
      title={params.get("dismiss") ?? "点击关闭提示"}
    >
      <span className="bubble-message">{params.get("text")}</span>
    </button>
  );
}
