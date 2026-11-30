import type { CalendarDate } from "./calendarDates";
import type { ScheduleEntry } from "./models";

type LocalSchedule = {
  entry: ScheduleEntry;
  first: string;
  last: string;
  startTime: string;
  endTime: string;
};

export type ScheduleSegment = {
  id: number;
  name: string;
  column: number;
  span: number;
  lane: number;
  startTime: string;
  endTime: string;
  singleDay: boolean;
};

export function scheduleCapacity(availableHeight: number, rowHeight: number) {
  return Math.min(4, Math.max(1, Math.floor(availableHeight / rowHeight)));
}

function localSchedule(
  entry: ScheduleEntry,
  format: (instant: number) => string,
): LocalSchedule {
  const start = format(entry.startsAt);
  const end = format(entry.endsAt);
  // The last occupied instant is just before the exclusive endpoint, even
  // when the clock jumps across midnight in this time zone.
  const last = format(entry.endsAt - 1).slice(0, 10);
  return {
    entry,
    first: start.slice(0, 10),
    last,
    startTime: start.slice(11),
    endTime: last === end.slice(0, 10) ? end.slice(11) : "24:00",
  };
}

function placeInLanes(segments: ScheduleSegment[]) {
  // Sweep left to right after reserving capacity. This lets one bar keep its
  // lane across free days even if earlier-priority entries start midweek.
  const ends: number[] = [];
  for (const segment of segments.sort((a, b) => a.column - b.column)) {
    const available = ends.findIndex((end) => end <= segment.column);
    segment.lane = available < 0 ? ends.length : available;
    ends[segment.lane] = segment.column + segment.span;
  }
  return segments;
}

export function layoutSchedules(
  weeks: CalendarDate[][],
  entries: ScheduleEntry[],
  capacity: number,
  format: (instant: number) => string,
): ScheduleSegment[][] {
  const ordered = entries
    .filter((entry) => !entry.isCancelled)
    .map((entry) => localSchedule(entry, format))
    .sort(
      (a, b) =>
        Number(b.first === b.last) - Number(a.first === a.last) ||
        a.entry.startsAt - b.entry.startsAt ||
        a.entry.id - b.entry.id,
    );
  const days = weeks.flat();
  const indexByDate = new Map(days.map((day, index) => [day.date, index]));
  const counts = days.map(() => 0);
  const segments: ScheduleSegment[][] = weeks.map(() => []);
  for (const { entry, first, last, startTime, endTime } of ordered) {
    const firstIndex = indexByDate.get(first);
    const lastIndex = indexByDate.get(last);
    if (
      (firstIndex !== undefined && counts[firstIndex] >= capacity) ||
      (lastIndex !== undefined && counts[lastIndex] >= capacity)
    )
      continue;
    let segment: ScheduleSegment | undefined;
    for (
      let index = firstIndex ?? 0;
      index <= (lastIndex ?? days.length - 1);
      index++
    ) {
      const day = days[index];
      if (
        !day.supported ||
        day.date < first ||
        day.date > last ||
        counts[index] >= capacity
      ) {
        segment = undefined;
        continue;
      }
      counts[index]++;
      const column = index % 7;
      if (!segment || column === 0) {
        segment = {
          id: entry.id,
          name: entry.name,
          column,
          span: 0,
          lane: 0,
          startTime: day.date === first ? startTime : "",
          endTime: "",
          singleDay: first === last,
        };
        segments[Math.floor(index / 7)].push(segment);
      }
      segment.span++;
      if (day.date === last) segment.endTime = endTime;
    }
  }
  return segments.map(placeInLanes);
}
