import assert from "node:assert/strict";
import { test } from "node:test";
import {
  dayBounds,
  localMinute,
  scheduleStatus,
  toInstant,
} from "../src/scheduleTime.ts";

test("regional wall times identify the same instant on different calendar dates", () => {
  const instant = Date.parse("2026-07-01T16:30:00Z");
  for (const [zone, local] of [
    ["Asia/Shanghai", "2026-07-02T00:30"],
    ["Asia/Tokyo", "2026-07-02T01:30"],
    ["America/Los_Angeles", "2026-07-01T09:30"],
    ["America/New_York", "2026-07-01T12:30"],
  ]) {
    assert.equal(localMinute(instant, zone), local);
    assert.equal(toInstant(local, zone), instant);
  }
});

test("inclusive local date filters use adjacent midnights across DST", () => {
  const ny = "America/New_York";
  assert.deepEqual(dayBounds("2026-03-08", "2026-03-08", ny), {
    from: Date.parse("2026-03-08T05:00Z"),
    until: Date.parse("2026-03-09T04:00Z"),
  });
  assert.deepEqual(dayBounds("2026-11-01", "2026-11-01", ny), {
    from: Date.parse("2026-11-01T04:00Z"),
    until: Date.parse("2026-11-02T05:00Z"),
  });
  assert.equal(
    dayBounds("2026-11-01", "2026-11-02", ny).until,
    Date.parse("2026-11-03T05:00Z"),
  );
});

test("invalid clock fields, spring gaps and ambiguous autumn minutes", () => {
  const ny = "America/New_York";
  for (const input of [
    "2026-02-29T10:00",
    "2026-03-08T02:30",
    "2026-07-01T24:00",
    "0000-01-01T00:00",
  ]) {
    assert.equal(toInstant(input, ny), undefined);
  }
  const repeated = "2026-11-01T01:30";
  const later = Date.parse("2026-11-01T06:30Z");
  assert.equal(toInstant(repeated, ny), Date.parse("2026-11-01T05:30Z"));
  assert.equal(toInstant(repeated, ny, later), later);
});

test("end time is exclusive and cancellation takes precedence", () => {
  const entry = { endsAt: 60_000, isCancelled: false };
  assert.equal(scheduleStatus(entry, 59_999), "正常");
  assert.equal(scheduleStatus(entry, 60_000), "已结束");
  assert.equal(
    scheduleStatus({ ...entry, isCancelled: true }, 60_000),
    "已取消",
  );
});
