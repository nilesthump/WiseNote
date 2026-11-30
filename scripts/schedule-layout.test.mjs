import assert from "node:assert/strict";
import { test } from "node:test";
import { calendarWeeks } from "../src/calendarDates.ts";
import { layoutSchedules, scheduleCapacity } from "../src/scheduleLayout.ts";

const weeks = calendarWeeks("2026-12");
const utc = (instant) => new Date(instant).toISOString().slice(0, 16);

function entry(id, start, end, isCancelled = false) {
  return {
    id,
    name: `日程 ${id}`,
    startsAt: Date.parse(start + "Z"),
    endsAt: Date.parse(end + "Z"),
    isCancelled,
    countsAsOutput: false,
    description: "",
  };
}

test("end at local midnight occupies only the previous day and reads 24:00", () => {
  const result = layoutSchedules(
    weeks,
    [
      entry(1, "2026-12-01T23:30", "2026-12-02T00:00"),
      entry(2, "2026-12-02T00:00", "2026-12-02T10:00", true),
    ],
    1,
    utc,
  ).flat();
  assert.deepEqual(result, [
    {
      id: 1,
      name: "日程 1",
      column: 2,
      span: 1,
      lane: 0,
      startTime: "23:30",
      endTime: "24:00",
      singleDay: true,
    },
  ]);
});

test("single-day competitors take priority; ties use start time then ID", () => {
  const events = [
    entry(5, "2026-12-02T05:00", "2026-12-02T10:00"),
    entry(3, "2026-12-02T05:00", "2026-12-02T11:00"),
    entry(1, "2026-12-02T06:00", "2026-12-02T18:00"),
    entry(6, "2026-12-01T06:00", "2026-12-02T18:00"),
    entry(7, "2026-12-02T06:00", "2026-12-03T18:00"),
  ];
  assert.deepEqual(
    layoutSchedules(weeks, events, 2, utc)
      .flat()
      .map((s) => s.id),
    [3, 5],
  );
});

test("a full middle day and Saturday boundary split a long schedule into same-ID pieces", () => {
  const events = [
    entry(1, "2026-11-30T10:00", "2026-12-07T16:30"),
    entry(2, "2026-12-02T01:30", "2026-12-02T02:30"),
  ];
  const result = layoutSchedules(weeks, events, 1, utc);
  assert.deepEqual(
    result.flatMap((week, i) =>
      week
        .filter((s) => s.id === 1)
        .map((s) => [i, s.column, s.span, s.startTime, s.endTime]),
    ),
    [
      [0, 1, 2, "10:00", ""],
      [0, 4, 3, "", ""],
      [1, 0, 2, "", "16:30"],
    ],
  );
});

test("clip to actual visible days including grey dates; compact bars keep a free lane", () => {
  const events = [
    entry(1, "2026-11-01T00:00", "2027-02-01T00:00"),
    entry(2, "2026-12-01T05:00", "2026-12-01T15:00"),
    entry(3, "2026-12-02T05:00", "2026-12-03T15:00"),
  ];
  const result = layoutSchedules(weeks, events, 2, utc);
  assert.equal(result.length, weeks.length);
  for (const segments of result) {
    const long = segments.find((s) => s.id === 1);
    assert.deepEqual(
      [long.column, long.span, long.startTime, long.endTime],
      [0, 7, "", ""],
    );
    assert.ok(segments.every((s) => s.lane < 2));
    for (const s of segments.filter((s) => s.id !== 1))
      assert.notEqual(s.lane, long.lane);
  }
});

test("available height divided by the row height gives one to four lanes", () => {
  assert.deepEqual(
    [10, 43, 44, 65, 66, 120].map((height) => scheduleCapacity(height, 22)),
    [1, 1, 2, 2, 3, 4],
  );
});
