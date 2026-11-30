import assert from "node:assert/strict";
import test from "node:test";
import {
  availableBubbleSlot,
  bindTaskBubble,
  bubbleFrame,
  bubbleHeightAt,
} from "../src/bubbleMotion.ts";

test("concurrent bubbles use the first unoccupied slot, including gaps", () => {
  assert.equal(availableBubbleSlot(["calendar", "journal-1"]), 0);
  assert.equal(availableBubbleSlot(["main", "bubble-2-b", "bubble-0-a"]), 1);
});

test("the flight stays within the primary work area at the display's scale", () => {
  const area = {
    position: { x: -1920, y: 45 },
    size: { width: 1920, height: 1000 },
  };
  const frames = Array.from({ length: 7 }, (_, i) => bubbleFrame(area, 1.5, i));
  for (const { x, start, top, width, height } of frames) {
    assert.equal(width, 378);
    assert.equal(top, 45);
    assert.ok(x >= -1920 && x + width <= 0);
    assert.ok(start > top && start + height <= 1045);
    assert.equal(bubbleHeightAt(start, top, 0), start);
    assert.ok(bubbleHeightAt(start, top, 4500) < start);
    assert.equal(bubbleHeightAt(start, top, 9000), top);
    assert.equal(bubbleHeightAt(start, top, 15000), top);
  }
  assert.equal(new Set(frames.map(({ x, start }) => `${x},${start}`)).size, 7);
});

test("task completion and page departure each dismiss only their own bubble once", () => {
  const pageA = new EventTarget();
  const pageB = new EventTarget();
  const task = new AbortController();
  const dismissed = [];
  bindTaskBubble(task.signal, pageA, () => dismissed.push("A"));
  bindTaskBubble(task.signal, pageB, () => dismissed.push("B"));
  pageA.dispatchEvent(new Event("pagehide"));
  assert.deepEqual(dismissed, ["A"]);
  task.abort();
  pageB.dispatchEvent(new Event("pagehide"));
  assert.deepEqual(dismissed, ["A", "B"]);
  bindTaskBubble(task.signal, pageB, () => dismissed.push("late"));
  assert.deepEqual(dismissed, ["A", "B", "late"]);
});
