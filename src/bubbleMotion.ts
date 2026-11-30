interface WorkArea {
  position: { x: number; y: number };
  size: { width: number; height: number };
}

export function availableBubbleSlot(labels: string[]) {
  const occupied = new Set(
    labels
      .map((label) => /^bubble-(\d+)-/.exec(label))
      .filter((match) => match !== null)
      .map((match) => Number(match[1])),
  );
  let slot = 0;
  while (occupied.has(slot)) slot++;
  return slot;
}

/** Native positions use physical pixels, including the work area's desktop offset. */
export function bubbleFrame(area: WorkArea, scale: number, slot: number) {
  const width = Math.min(area.size.width, Math.round(252 * scale));
  const height = Math.min(area.size.height, Math.round(76 * scale));
  const gap = Math.round(12 * scale);
  const columns = Math.max(1, Math.floor(area.size.width / (width + gap)));
  const right =
    area.size.width - width - gap - (slot % columns) * (width + gap);
  const bottom =
    area.size.height -
    height -
    gap -
    Math.floor(slot / columns) * (height + gap);
  return {
    x: area.position.x + Math.max(0, right),
    start: area.position.y + Math.max(0, bottom),
    top: area.position.y,
    width,
    height,
  };
}

export function bubbleHeightAt(start: number, top: number, elapsedMs: number) {
  const progress = Math.min(1, elapsedMs / 9000);
  return Math.round(start + (top - start) * progress);
}

/** Either finishing a task or navigating away dismisses its notification once. */
export function bindTaskBubble(
  task: AbortSignal,
  page: EventTarget,
  dismiss: () => void,
) {
  const done = () => {
    page.removeEventListener("pagehide", done);
    task.removeEventListener("abort", done);
    dismiss();
  };
  if (task.aborted) {
    done();
    return;
  }
  task.addEventListener("abort", done);
  page.addEventListener("pagehide", done);
}
