// Country defaults apply until a user selects a specific regional time zone.
const countryZones: Record<string, string> = {
  CN: "Asia/Shanghai",
  US: "America/New_York",
  JP: "Asia/Tokyo",
};

export function businessDate(instant = new Date(), region?: string): string {
  const date = new Intl.DateTimeFormat("en-CA", {
    timeZone: region ? (countryZones[region] ?? region) : undefined,
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  });
  return date.format(instant);
}
