import assert from "node:assert/strict";
import { test } from "node:test";
import {
  adjacentMonth,
  calendarWeeks,
  isCalendarMonth,
} from "../src/calendarDates.ts";

test("two adjacent pages use the same Sunday key and actual dates for the shared week", () => {
  const november = calendarWeeks("2026-11").at(-1);
  const december = calendarWeeks("2026-12")[0];
  assert.deepEqual(
    november.map((day) => day.date),
    december.map((day) => day.date),
  );
  assert.equal(december[0].date, "2026-11-29");
  assert.equal(december[6].date, "2026-12-05");
  assert.deepEqual(
    december.map((day) => day.inMonth),
    [false, false, true, true, true, true, true],
  );
});

test("civil month layout covers four, five and six weeks, including leap days", () => {
  assert.equal(calendarWeeks("2015-02").length, 4);
  const leap = calendarWeeks("2024-02");
  assert.equal(leap.length, 5);
  assert.equal(leap.at(-1)[4].date, "2024-02-29");
  const may = calendarWeeks("2021-05");
  assert.equal(may.length, 6);
  assert.equal(may[0][0].date, "2021-04-25");
  assert.equal(may.at(-1)[6].date, "2021-06-05");
});

test("month navigation crosses years and stays inside the supported journal date range", () => {
  assert.equal(adjacentMonth("2026-12", 1), "2027-01");
  assert.equal(adjacentMonth("0100-01", -1), "0099-12");
  assert.equal(adjacentMonth("0001-01", -1), null);
  assert.equal(adjacentMonth("9999-12", 1), null);
  assert.equal(calendarWeeks("0001-01")[0][0].supported, false);
  assert.equal(calendarWeeks("9999-12").at(-1)[6].supported, false);
});

test("month selections accept only valid four-digit calendar years and months", () => {
  for (const value of ["2026-12", "0001-01", "9999-12"])
    assert.ok(isCalendarMonth(value));
  for (const value of ["0000-11", "2026-00", "2026-13", null, "2026-3", {}])
    assert.ok(!isCalendarMonth(value));
});
