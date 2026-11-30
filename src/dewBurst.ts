import "./dew-burst.css";

const duration = 390;

function decorate(parent: HTMLElement, name: string) {
  const piece = parent.ownerDocument.createElement("span");
  piece.className = name;
  parent.append(piece);
  return piece;
}

export async function playDewBurst(
  button: HTMLButtonElement,
  signal: AbortSignal,
) {
  const doc = button.ownerDocument;
  const win = doc.defaultView;
  if (!win || !button.isConnected || signal.aborted || !button.animate) return;
  const motion = win.matchMedia("(prefers-reduced-motion: reduce)");
  if (motion.matches || doc.hidden) return;

  const rect = button.getBoundingClientRect();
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
  const animations: Animation[] = [];
  const play = (
    target: HTMLElement,
    frames: Keyframe[],
    options: KeyframeAnimationOptions,
  ) => {
    const animation = target.animate(frames, options);
    animations.push(animation);
    return animation;
  };
  let stop!: () => void;
  const stopped = new Promise<void>((resolve) => {
    stop = resolve;
  });
  const deadline = win.setTimeout(stop, duration + 100);
  signal.addEventListener("abort", stop, { once: true });
  doc.addEventListener("visibilitychange", stop, { once: true });
  motion.addEventListener("change", stop, { once: true });
  try {
    // Separate the four corners of the membrane along their diagonals.
    for (const [x, y] of [
      [-1, -1],
      [1, -1],
      [-1, 1],
      [1, 1],
    ]) {
      const film = decorate(frame, "dew-burst-film");
      film.style.clipPath = `inset(${y > 0 ? "50%" : 0} ${x < 0 ? "50%" : 0} ${y < 0 ? "50%" : 0} ${x > 0 ? "50%" : 0})`;
      play(
        film,
        [
          { transform: "scale(1)", opacity: 0 },
          { transform: "scale(1.05)", opacity: 1, offset: 0.18 },
          {
            transform: `translate(${x * 12}px,${y * 9}px) scale(1.04)`,
            opacity: 0.8,
            offset: 0.65,
          },
          {
            transform: `translate(${x * 19}px,${y * 14}px) scale(1.02)`,
            opacity: 0,
          },
        ],
        { duration: 245, easing: "ease-out", fill: "both" },
      );
    }
    for (let i = 0; i < 10; i++) {
      const angle = ((i + 0.5) * Math.PI) / 5;
      const x = Math.cos(angle),
        y = Math.sin(angle);
      const drop = decorate(frame, "dew-burst-drop");
      drop.style.left = 50 + x * 45 + "%";
      drop.style.top = 50 + y * 43 + "%";
      const reach = i % 2 ? 20 : 29;
      play(
        drop,
        [
          { transform: "scale(.35)", opacity: 0 },
          { opacity: 1, offset: 0.18 },
          {
            transform: `translate(${reach * x}px,${reach * y + 5}px) scale(.5)`,
            opacity: 0,
          },
        ],
        { delay: 45, duration: 245, easing: "ease-out", fill: "both" },
      );
    }
    const surface = play(
      button,
      [
        { scale: "1", opacity: 1 },
        { scale: "1.05", opacity: 1, offset: 0.13 },
        { scale: "1.07", opacity: 0, offset: 0.26 },
        { scale: ".88", opacity: 0, offset: 0.47 },
        { scale: "1", opacity: 1 },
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
