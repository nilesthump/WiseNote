import { t } from "./i18n";
import { Fragment } from "react";
import { localInput, minuteFields, type MinuteFields } from "./scheduleRange";

const parts = [
  ["year", "年", "yyyy", ""],
  ["month", "月", "MM", "-"],
  ["day", "日", "dd", "-"],
  ["hour", "时", "HH", " "],
  ["minute", "分", "mm", ":"],
] as const;

export function ScheduleMinuteInput({
  title,
  fields,
  valid,
  onChange,
}: {
  title: string;
  fields: MinuteFields;
  valid: boolean;
  onChange: (value: MinuteFields) => void;
}) {
  return (
    <div className="schedule-minute" role="group" aria-label={title}>
      {parts.map(([key, label, placeholder, separator]) => (
        <Fragment key={key}>
          <span aria-hidden="true">{separator}</span>
          <input
            aria-label={t("{title}{field}", { title, field: t(label) })}
            aria-describedby="schedule-range-help"
            aria-invalid={!valid && !!fields[key]}
            className={key === "year" ? "year" : undefined}
            inputMode="numeric"
            maxLength={placeholder.length}
            placeholder={placeholder}
            value={fields[key]}
            onFocus={(event) => event.currentTarget.select()}
            onChange={(event) => {
              const digits = event.target.value;
              if (/^\d*$/.test(digits)) onChange({ ...fields, [key]: digits });
            }}
            onBlur={() => {
              if (key !== "year" && fields[key].length === 1)
                onChange({ ...fields, [key]: fields[key].padStart(2, "0") });
            }}
          />
        </Fragment>
      ))}
      <span className="schedule-picker">
        <span aria-hidden="true">▦</span>
        <input
          type="datetime-local"
          aria-label={t("{title}选择器", { title })}
          value={valid ? localInput(fields) : ""}
          onChange={(event) => onChange(minuteFields(event.target.value))}
          onClick={(event) => event.currentTarget.showPicker()}
        />
      </span>
    </div>
  );
}
