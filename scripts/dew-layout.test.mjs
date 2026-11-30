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

test("a collision pushes a chain, using the free space on each side independently", () => {
  const items = [item(6), item(47), item(88), item(131)];
  const { offsets } = expandDew(items, 1, 210, 1.3, 0.6);
  assert.deepEqual(offsets, [-6, 0, 29, 26]);
});

test("the extra push needs contact and stops at a fixed neighbour", () => {
  const items = [item(4), item(70), item(111), item(161, false)];
  assert.deepEqual(expandDew(items, 1, 220, 1.3, 0.6).offsets, [0, 0, 10, 0]);
});
