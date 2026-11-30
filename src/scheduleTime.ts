const dayMs = 86_400_000;
const formatters = new Map<string, Intl.DateTimeFormat>();

function formatter(zone: string) {
  let value = formatters.get(zone);
  if (!value) {
    value = new Intl.DateTimeFormat("en-CA", {
      timeZone: zone,
      calendar: "iso8601",
      numberingSystem: "latn",
      era: "short",
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
      hourCycle: "h23",
    });
    formatters.set(zone, value);
  }
  return value;
}

// Represent the local clock fields on a UTC axis to compare civil times
// without using the host's time zone (including years below 100).
function wallClock(instant: number, zone: string): Date {
  const parts = Object.fromEntries(
    formatter(zone)
      .formatToParts(instant)
      .map((p) => [p.type, p.value]),
  );
  const year = Number(parts.year);
  const wall = new Date(0);
  wall.setUTCFullYear(
    parts.era === "BC" ? 1 - year : year,
    Number(parts.month) - 1,
    Number(parts.day),
  );
  wall.setUTCHours(
    Number(parts.hour),
    Number(parts.minute),
    Number(parts.second),
    0,
  );
  return wall;
}

export function localMinute(instant: number, zone: string): string {
  return wallClock(instant, zone)
    .toISOString()
    .split(":")
    .slice(0, 2)
    .join(":");
}

export function toInstant(
  local: string,
  zone: string,
  original?: number,
): number | undefined {
  if (!/^(?!0000)\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(local)) return;
  const civil = Date.parse(local + ":00Z");
  if (
    !Number.isFinite(civil) ||
    new Date(civil).toISOString().slice(0, 16) !== local
  )
    return;
  if (original !== undefined && localMinute(original, zone) === local)
    return original;
  // A fold has two possible offsets. Testing both sides also detects gaps.
  const matches = [];
  for (const probe of [civil - dayMs, civil + dayMs]) {
    const offset = wallClock(probe, zone).getTime() - probe;
    const candidate = civil - offset;
    if (wallClock(candidate, zone).getTime() === civil) matches.push(candidate);
  }
  return matches.length ? Math.min(...matches) : undefined;
}

function dayStart(civilMidnight: number, zone: string) {
  // Midnight itself can be skipped. Find the first instant of this local
  // date (or the next date, for a date-line skip).
  let lo = civilMidnight - 2 * dayMs;
  let hi = civilMidnight + 2 * dayMs;
  while (hi - lo > 1) {
    const mid = Math.floor((lo + hi) / 2);
    if (wallClock(mid, zone).getTime() < civilMidnight) lo = mid;
    else hi = mid;
  }
  return hi;
}

export function dayBounds(first: string, last: string, zone: string) {
  return {
    from: dayStart(Date.parse(first + "T00:00:00Z"), zone),
    until: dayStart(Date.parse(last + "T00:00:00Z") + dayMs, zone),
  };
}

export function scheduleStatus(
  entry: { isCancelled: boolean; endsAt: number },
  now: number,
) {
  if (entry.isCancelled) return "已取消";
  return entry.endsAt <= now ? "已结束" : "正常";
}
