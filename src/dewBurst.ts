import { desktopMotionRate } from "./desktopMotion";
import "./dew-burst.css";

const duration = 500;

function decorate(parent: HTMLElement, name: string) {
  const piece = parent.ownerDocument.createElement("span");
  piece.className = name;
  parent.append(piece);
  return piece;
}

export async function playDewBurst(
  button: HTMLButtonElement,
  contact: { x: number; y: number } | null,
  signal: AbortSignal,
) {
  const doc = button.ownerDocument;
  const win = doc.defaultView;
  if (!win || !button.isConnected || signal.aborted || !button.animate) return;
  const motion = win.matchMedia("(prefers-reduced-motion: reduce)");
  if (motion.matches || doc.hidden) return;

  const rect = button.getBoundingClientRect();
  const x = contact
    ? Math.min(rect.width, Math.max(0, contact.x - rect.left))
    : rect.width / 2;
  const y = contact
    ? Math.min(rect.height, Math.max(0, contact.y - rect.top))
    : rect.height / 2;
  const overlay = decorate(doc.body, "dew-burst-overlay");
  overlay.setAttribute("aria-hidden", "true");
  const frame = decorate(overlay, "dew-burst-frame");
  Object.assign(frame.style, {
    left: rect.left + "px",
    top: rect.top + "px",
    width: rect.width + "px",
    height: rect.height + "px",
    borderRadius: win.getComputedStyle(button).borderRadius,
  });
  frame.style.setProperty("--contact-x", x + "px");
  frame.style.setProperty("--contact-y", y + "px");

  const animations: Animation[] = [];
  const play = (
    target: HTMLElement,
    frames: Keyframe[],
    options: KeyframeAnimationOptions,
  ) => {
    const animation = target.animate(frames, options);
    animation.playbackRate = desktopMotionRate;
    animations.push(animation);
    return animation;
  };
  let stop!: () => void;
  const stopped = new Promise<void>((resolve) => {
    stop = resolve;
  });
  const deadline = win.setTimeout(stop, duration / desktopMotionRate + 100);
  signal.addEventListener("abort", stop, { once: true });
  doc.addEventListener("visibilitychange", stop, { once: true });
  motion.addEventListener("change", stop, { once: true });
  try {
    const shine = decorate(frame, "dew-burst-shine");
    play(
      shine,
      [
        { transform: "scale(.55, 1)", opacity: 0 },
        {
          transform: "translateY(4px) scale(1.3, .58)",
          opacity: 1,
          offset: 0.55,
        },
        { transform: "translateY(7px) scale(1.45, .3)", opacity: 0 },
      ],
      { duration: 170, easing: "ease-out", fill: "both" },
    );

    // Both pieces share one crooked seam through the contact point.
    const seam = "0 66%, var(--contact-x) var(--contact-y), 100% 34%";
    for (const [shape, recoil] of [
      [
        `polygon(${seam}, 100% 0, 0 0)`,
        "translate(-5px,-4px) rotate(-4deg) scale(.91,.73)",
      ],
      [
        `polygon(${seam}, 100% 100%, 0 100%)`,
        "translate(9px,12px) rotate(7deg) scale(.85,.64)",
      ],
    ]) {
      const film = decorate(frame, "dew-burst-film");
      film.style.clipPath = shape;
      play(
        film,
        [
          { transform: "scale(1)", opacity: 0 },
          { transform: "scale(1.035,.9)", opacity: 1, offset: 0.36 },
          { transform: recoil, opacity: 0 },
        ],
        { duration: 290, easing: "ease-in-out", fill: "both" },
      );
    }

    // Initial lateral recoil gives way to gravity. Larger beads fall farther.
    for (const [drift, fall, size, delay] of [
      [-22, 26, 5, 112],
      [12, 37, 8, 128],
      [26, 22, 4, 145],
      [-7, 42, 7, 152],
      [4, 25, 3, 168],
    ]) {
      const drop = decorate(frame, "dew-burst-drop");
      drop.style.width = size + "px";
      drop.style.height = size + "px";
      play(
        drop,
        [
          { transform: "scale(.38)", opacity: 0 },
          {
            transform: `translate(${drift * 0.55}px,2px) scale(1)`,
            opacity: 1,
            offset: 0.28,
            easing: "ease-in",
          },
          {
            transform: `translate(${drift}px,${fall}px) scale(.7,1.05)`,
            opacity: 0,
          },
        ],
        { delay, duration: 235, fill: "both" },
      );
    }
    const surface = play(
      button,
      [
        { opacity: 1 },
        { opacity: 0.7, offset: 0.21 },
        { opacity: 0, offset: 0.32 },
        { opacity: 0, offset: 0.63 },
        { opacity: 1 },
      ],
      { duration, easing: "ease-in-out" },
    );
    await Promise.race([surface.finished.catch(() => {}), stopped]);
  } finally {
    win.clearTimeout(deadline);
    signal.removeEventListener("abort", stop);
    doc.removeEventListener("visibilitychange", stop);
    motion.removeEventListener("change", stop);
    for (const animation of animations) animation.cancel();
    overlay.remove();
  }
}
