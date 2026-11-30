import assert from "node:assert/strict";
import { test } from "node:test";
import { businessDate } from "../src/businessDate.ts";

test("country defaults and US regional zones use their own calendar day", () => {
  const instant = new Date("2026-12-01T15:30:00Z");
  assert.equal(businessDate(instant, "CN"), "2026-12-01");
  assert.equal(businessDate(instant, "JP"), "2026-12-02");
  const midnight = new Date("2026-12-01T05:30:00Z");
  assert.equal(businessDate(midnight, "US"), "2026-12-01");
  assert.equal(businessDate(midnight, "America/Los_Angeles"), "2026-11-30");
});

test("Pacific midnight follows the time zone's summer and winter offset", () => {
  assert.equal(
    businessDate(new Date("2026-07-01T07:30:00Z"), "America/Los_Angeles"),
    "2026-07-01",
  );
  assert.equal(
    businessDate(new Date("2026-12-01T07:30:00Z"), "America/Los_Angeles"),
    "2026-11-30",
  );
});
