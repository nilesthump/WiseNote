import { desktopMotionRate } from "./desktopMotion.ts";

export interface BubbleMonitor {
  scaleFactor: number;
  workArea: {
    position: { x: number; y: number };
    size: { width: number; height: number };
  };
}

/** Sample each axis in physical pixels, including both ends of the usable range. */
export function bubbleFrame(
  { workArea: { position, size }, scaleFactor }: BubbleMonitor,
  random = Math.random,
) {
  const width = Math.min(size.width, Math.round(252 * scaleFactor));
  const height = Math.min(size.height, Math.round(76 * scaleFactor));
  return {
    x: position.x + Math.floor(random() * (size.width - width + 1)),
    start: position.y + Math.floor(random() * (size.height - height + 1)),
    top: position.y,
    width,
    height,
  };
}

export const bubbleFlightMs = Math.round(9000 / desktopMotionRate);

export function bubbleHeightAt(start: number, top: number, elapsedMs: number) {
  const progress = Math.min(1, elapsedMs / bubbleFlightMs);
  return Math.round(start + (top - start) * progress);
}

/** Task completion, departure and a click in the child all close via the owner. */
export function bindTaskBubble(
  task: AbortSignal,
  page: EventTarget,
  channel: BroadcastChannel,
  dismiss: () => void,
) {
  const unbind = () => {
    page.removeEventListener("pagehide", done);
    task.removeEventListener("abort", done);
    channel.removeEventListener("message", done);
    channel.close();
  };
  const done = () => {
    unbind();
    dismiss();
  };
  if (task.aborted) {
    done();
  } else {
    page.addEventListener("pagehide", done);
    task.addEventListener("abort", done);
    channel.addEventListener("message", done);
  }
  return unbind;
}
