import { useState } from "react";
import { t } from "./i18n";
import { errorMessage } from "./journal";
import {
  dayDescription,
  overrideDay,
  useCalendarDays,
} from "./nationalCalendar";

const countries: Record<string, string> = {
  CN: "中国",
  US: "美国",
  JP: "日本",
};
export function DayStatus({ country, day }: { country: string; day: string }) {
  const { days, error } = useCalendarDays(country, day, day);
  const record = days?.get(day);
  const [busy, setBusy] = useState(false);
  const [writeError, setWriteError] = useState("");
  async function change(status: string) {
    setBusy(true);
    setWriteError("");
    try {
      await overrideDay({ country, day, status });
    } catch (cause) {
      setWriteError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }
  return (
    <section className="day-status" aria-label={t("国家日历")}>
      <p>
        {t("国家日历")} · {t(countries[country])}{" "}
        {record && <>· {dayDescription(record)}</>}
      </p>
      {record?.dayKind === "unknown" && record.overrideStatus === "default" && (
        <p role="status">
          {t("{date} · {message}", {
            date: day,
            message: t("日期分类未知，可手工标记。"),
          })}
        </p>
      )}
      {record && (
        <label>
          {t("日期标记")}
          <select
            value={record.overrideStatus}
            disabled={busy}
            onChange={(e) => void change(e.target.value)}
          >
            <option value="default">{t("按国家日历")}</option>
            <option value="workday">{t("设为工作日")}</option>
            <option value="holiday">{t("设为假日")}</option>
          </select>
        </label>
      )}
      {(error || writeError) && (
        <p className="feedback error" role="alert">
          {error || writeError}
        </p>
      )}
    </section>
  );
}
