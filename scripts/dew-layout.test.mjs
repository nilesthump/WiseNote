import assert from "node:assert/strict";
import { test } from "node:test";
import { expandDew } from "../src/DewLayout.ts";

const item = (start, movable = true) => ({ start, size: 40, movable });

test("an expanding button displaces touching neighbours along either layout axis", () => {
  const items = [item(8), item(49), item(90), item(130)];
  const { offsets, scale } = expandDew(items, 1, 180, 1.2);
  assert.equal(scale, 1.2);
  assert.deepEqual(offsets, [-3, 0, 3, 3]);
});

test("resize and fixed siblings limit expansion without crossing a boundary", () => {
  const items = [item(4, false), item(45), item(86)];
  const blocked = expandDew(items, 1, 130, 1.2);
  assert.equal(blocked.scale, 1.05);
  assert.deepEqual(blocked.offsets, [0, 0, 0]);
  const smaller = expandDew([item(0), item(40)], 0, 80, 1.2);
  assert.equal(smaller.scale, 1);
  assert.deepEqual(smaller.offsets, [0, 0]);
});

test("leaving the controls restores all buttons to their layout positions", () => {
  assert.deepEqual(expandDew([item(8), item(49)], -1, 97, 1.2), {
    offsets: [0, 0],
    scale: 1,
  });
});
