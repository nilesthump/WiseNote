import {
  useLayoutEffect,
  useRef,
  useState,
  type ButtonHTMLAttributes,
  type CSSProperties,
  type ReactNode,
} from "react";
import { expandDew } from "./DewLayout";
import "./window-shell.css";

type DewProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  width?: CSSProperties["width"];
  height?: CSSProperties["height"];
  textColor?: string;
  backgroundColor?: string;
  collision?: boolean;
  burst?: boolean;
};

export function DewButton({
  width,
  height,
  textColor,
  backgroundColor,
  collision = false,
  burst = false,
  className = "",
  type = "button",
  style,
  onClick,
  onPointerEnter,
  ...props
}: DewProps) {
  const [resting, setResting] = useState(false);
  return (
    <button
      {...props}
      type={type}
      className={`dew-button ${className}`}
      style={{ width, height, color: textColor, backgroundColor, ...style }}
      data-collision={collision || undefined}
      data-resting={resting || undefined}
      onPointerEnter={(e) => {
        setResting(false);
        onPointerEnter?.(e);
      }}
      onClick={(e) => {
        if (burst) {
          setResting(true);
          if (!window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
            e.currentTarget.animate(
              [
                { scale: "1.06", opacity: 1 },
                { scale: "1.14", opacity: 0, offset: 0.32 },
                { scale: "0.83", opacity: 0, offset: 0.33 },
                { scale: "1", opacity: 1 },
              ],
              { duration: 410, easing: "ease-out" },
            );
          }
        }
        onClick?.(e);
      }}
    />
  );
}

type ContainerProps = {
  direction?: "horizontal" | "vertical";
  motion?: boolean;
  children: ReactNode;
  className?: string;
};

export function DewContainer({
  direction = "vertical",
  motion = false,
  children,
  className = "",
}: ContainerProps) {
  const group = useRef<HTMLDivElement>(null);
  const [active, setActive] = useState<HTMLElement | null>(null);
  useLayoutEffect(() => {
    const container = group.current;
    if (!motion || !active || !container || active.parentElement !== container)
      return;
    const items = Array.from(container.children).filter(
      (el): el is HTMLElement => el instanceof HTMLElement,
    );
    const vertical = direction === "vertical";
    const layout = () => {
      const crossStart = vertical ? active.offsetLeft : active.offsetTop;
      const crossSize = vertical ? active.offsetWidth : active.offsetHeight;
      const crossEnd = vertical
        ? container.clientWidth
        : container.clientHeight;
      const crossRoom = Math.min(crossStart, crossEnd - crossStart - crossSize);
      const maxScale = Math.min(1.12, 1 + (2 * crossRoom) / (crossSize || 1));
      const { scale, offsets } = expandDew(
        items.map((item) => ({
          start: vertical ? item.offsetTop : item.offsetLeft,
          size: vertical ? item.offsetHeight : item.offsetWidth,
          movable:
            item.dataset.collision === "true" && !item.matches(":disabled"),
        })),
        items.indexOf(active),
        vertical ? container.clientHeight : container.clientWidth,
        maxScale,
      );
      active.style.setProperty("--dew-scale", String(scale));
      items.forEach((item, i) => {
        const shift = offsets[i] + "px";
        item.style.setProperty(
          "--dew-shift",
          vertical ? "0 " + shift : shift + " 0",
        );
      });
    };
    layout();
    const observer = new ResizeObserver(layout);
    observer.observe(container);
    items.forEach((item) => observer.observe(item));
    return () => {
      observer.disconnect();
      active.style.removeProperty("--dew-scale");
      items.forEach((item) => item.style.removeProperty("--dew-shift"));
    };
  }, [active, direction, motion, children]);

  return (
    <div
      className={`dew-container ${className}`}
      data-direction={direction}
      ref={group}
      data-motion={motion || undefined}
      onPointerOver={(e) => {
        if (!motion || !(e.target instanceof Element)) return;
        setActive(
          e.target.closest<HTMLElement>(".dew-button[data-collision]:enabled"),
        );
      }}
      onPointerOut={(e) => {
        if (
          !(e.relatedTarget instanceof Node) ||
          !active?.contains(e.relatedTarget)
        )
          setActive(null);
      }}
      onClick={() => setActive(null)}
    >
      {children}
    </div>
  );
}
