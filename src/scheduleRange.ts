import { toInstant } from "./scheduleTime.ts";

export type MinuteFields = {
  year: string;
  month: string;
  day: string;
  hour: string;
  minute: string;
};

export function minuteFields(value = ""): MinuteFields {
  const [year = "", month = "", day = "", hour = "", minute = ""] =
    value.split(/[-T:]/);
  return { year, month, day, hour, minute };
}

export function localInput(fields: MinuteFields): string {
  if (fields.year.length !== 4 || Object.values(fields).some((v) => !v))
    return "";
  const pad = (value: string) => value.padStart(2, "0");
  const date = [fields.year, pad(fields.month), pad(fields.day)].join("-");
  return date + "T" + pad(fields.hour) + ":" + pad(fields.minute);
}

export function compareScheduleTimes(
  start: MinuteFields,
  end: MinuteFields,
  zone: string,
  original?: { startsAt: number; endsAt: number },
) {
  const startText = localInput(start);
  const endText = localInput(end);
  const startsAt = startText
    ? toInstant(startText, zone, original?.startsAt)
    : undefined;
  const endsAt = endText
    ? toInstant(endText, zone, original?.endsAt)
    : undefined;
  let message = "";
  if (!startText || !endText) message = "请填写完整的开始和结束时间。";
  else if (startsAt === undefined)
    message = "开始时间无效，请检查日期和当地时间。";
  else if (endsAt === undefined)
    message = "结束时间无效，请检查日期和当地时间。";
  else if (startsAt >= endsAt) message = "开始时间须早于结束时间。";
  const range =
    startsAt !== undefined && endsAt !== undefined && !message
      ? { startsAt, endsAt }
      : undefined;
  return { range, message, startsAt, endsAt };
}
