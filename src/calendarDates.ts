export function isCalendarMonth(value: unknown): value is string {
  return (
    typeof value === "string" && /^(?!0000)\d{4}-(?:0[1-9]|1[0-2])$/.test(value)
  );
}

function monthStart(month: string) {
  return new Date(`${month}-01T00:00:00Z`);
}

export function adjacentMonth(month: string, offset: number): string | null {
  const start = monthStart(month);
  start.setUTCMonth(start.getUTCMonth() + offset);
  const year = start.getUTCFullYear();
  return year < 1 || year > 9999 ? null : start.toISOString().slice(0, 7);
}

export type CalendarDate = {
  date: string;
  day: number;
  inMonth: boolean;
  supported: boolean;
};

export function calendarWeeks(month: string): CalendarDate[][] {
  // UTC arithmetic on civil dates keeps week boundaries independent of DST.
  const cursor = monthStart(month);
  const targetMonth = cursor.getUTCMonth();
  cursor.setUTCDate(1 - cursor.getUTCDay());
  const weeks: CalendarDate[][] = [];
  do {
    const days: CalendarDate[] = [];
    for (let index = 0; index < 7; index++) {
      const year = cursor.getUTCFullYear();
      days.push({
        date: cursor.toISOString().split("T")[0],
        day: cursor.getUTCDate(),
        inMonth: cursor.getUTCMonth() === targetMonth,
        supported: year >= 1 && year <= 9999,
      });
      cursor.setUTCDate(cursor.getUTCDate() + 1);
    }
    weeks.push(days);
  } while (cursor.getUTCMonth() === targetMonth);
  return weeks;
}
