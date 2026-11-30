import assert from "node:assert/strict";
import { test } from "node:test";
import {
  compareScheduleTimes,
  minuteFields,
  localInput,
} from "../src/scheduleRange.ts";

test("a partially entered field can be completed without losing its other digits", () => {
  const fields = minuteFields("2026-2-3T8:5");
  assert.equal(localInput(fields), "2026-02-03T08:05");
  assert.equal(localInput({ ...fields, month: "" }), "");
  assert.equal(localInput({ ...fields, year: "20" }), "");
  assert.equal(fields.month, "2");
});

test("only a complete, real and increasing local range can be submitted", () => {
  const end = minuteFields("2026-03-01T00:00");
  for (const value of [
    "",
    "2026-02-29T13:00",
    "2026-02-28T24:00",
    "2026-03-01T00:00",
    "2026-03-01T00:01",
  ]) {
    const result = compareScheduleTimes(
      minuteFields(value),
      end,
      "Asia/Shanghai",
    );
    assert.equal(result.range, undefined, value);
    assert.ok(result.message, value);
  }
  assert.deepEqual(
    compareScheduleTimes(minuteFields("2026-2-28T23:5"), end, "Asia/Shanghai")
      .range,
    {
      startsAt: Date.parse("2026-02-28T15:05:00Z"),
      endsAt: Date.parse("2026-02-28T16:00:00Z"),
    },
  );
});

test("editing the name of a schedule across repeated local minutes preserves both instants", () => {
  const time = minuteFields("2026-11-01T01:30");
  const original = {
    startsAt: Date.parse("2026-11-01T05:30:00Z"),
    endsAt: Date.parse("2026-11-01T06:30:00Z"),
  };
  assert.deepEqual(
    compareScheduleTimes(time, time, "America/New_York", original).range,
    original,
  );
  const gap = compareScheduleTimes(
    minuteFields("2026-03-08T02:10"),
    minuteFields("2026-03-08T03:10"),
    "America/New_York",
  );
  assert.equal(gap.range, undefined);
  assert.ok(gap.message.includes("开始时间"));
});
