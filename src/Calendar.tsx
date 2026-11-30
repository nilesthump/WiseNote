import {
  useEffect,
  useId,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { businessDate } from "./businessDate";
import { adjacentMonth, calendarWeeks, isCalendarMonth } from "./calendarDates";
import { DewButton } from "./DewButton";
import { errorMessage, openJournalWindow } from "./journal";
import { openPageWindow } from "./pageWindow";
import { ScheduleZone } from "./ScheduleZone";
import {
  layoutSchedules,
  scheduleCapacity,
  type ScheduleSegment,
} from "./scheduleLayout";
import { dayBounds, localMinute } from "./scheduleTime";
import { schedules, onScheduleChange, openSchedule } from "./schedules";
import type { ScheduleEntry } from "./models";
import "./calendar.css";

type PickerMode = "calendar" | "reports";
const selectionChannel = "wisenote-calendar-month";
const weekdays = ["日", "一", "二", "三", "四", "五", "六"];

export function openMonthPicker(
  mode: PickerMode,
  month = businessDate().slice(0, 7),
) {
  return openPageWindow(
    "calendar",
    mode === "calendar" ? "年历" : "查看月报",
    new URLSearchParams({ view: "months", mode, month }),
  );
}

function PeriodHeading({
  label,
  unit,
  previous,
  next,
  onTitle,
  children,
}: {
  label: string;
  unit: "月" | "年";
  previous?: () => void;
  next?: () => void;
  onTitle: () => void;
  children?: ReactNode;
}) {
  return (
    <header className="period-heading">
      <button
        type="button"
        aria-label={`上一${unit}`}
        disabled={!previous}
        onClick={previous}
      >
        ‹
      </button>
      <h1>
        <button
          type="button"
          title={unit === "月" ? "选择月份" : "选择年份"}
          onClick={onTitle}
        >
          {label}
        </button>
      </h1>
      <button
        type="button"
        aria-label={`下一${unit}`}
        disabled={!next}
        onClick={next}
      >
        ›
      </button>
      {children}
    </header>
  );
}

function ReportAction({
  kind,
  start,
  children,
}: {
  kind: "周报" | "月报";
  start: string;
  children: ReactNode;
}) {
  const [expanded, setExpanded] = useState(false);
  const id = useId();
  return (
    <div
      className="report-action"
      data-period-start={start}
      onPointerEnter={() => setExpanded(true)}
      onPointerLeave={(event) => {
        if (!event.currentTarget.contains(document.activeElement))
          setExpanded(false);
      }}
      onFocus={() => setExpanded(true)}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget))
          setExpanded(false);
      }}
      onKeyDown={(event) => {
        if (event.key === "Escape") setExpanded(false);
      }}
    >
      <DewButton
        className="period-dew"
        aria-label={`${start} ${kind}`}
        aria-expanded={expanded}
        aria-controls={expanded ? id : undefined}
        onClick={() => setExpanded(true)}
      >
        {children}
      </DewButton>
      {expanded && (
        <div id={id} className="report-options">
          <DewButton disabled title="报告生成功能待开放">
            生成{kind}
          </DewButton>
        </div>
      )}
    </div>
  );
}

function useCalendarSchedules(first: string, last: string, zone: string) {
  const [entries, setEntries] = useState<ScheduleEntry[]>([]);
  const [error, setError] = useState("");
  useEffect(() => {
    if (!isTauri()) return;
    let revision = 0;
    async function load() {
      const request = ++revision;
      try {
        const result = await schedules.calendar(dayBounds(first, last, zone));
        if (revision === request) {
          setEntries(result);
          setError("");
        }
      } catch (cause) {
        if (revision === request) setError(errorMessage(cause));
      }
    }
    setEntries([]);
    setError("");
    const unsubscribe = onScheduleChange(load);
    void load();
    return () => {
      revision++;
      unsubscribe();
    };
  }, [first, last, zone]);
  return { entries, error };
}

function ScheduleBar({
  segment,
  onOpen,
}: {
  segment: ScheduleSegment;
  onOpen: () => void;
}) {
  const { span, lane, startTime, endTime, name, id } = segment;
  return (
    <DewButton
      className="schedule-bar"
      title={[startTime, endTime, name].filter(Boolean).join(" ")}
      aria-label={`日程详情 · ${name}`}
      backgroundColor={`hsl(${(id * 67) % 360} 75% 84%)`}
      // Anchor the strip in its first date cell and include the gaps it crosses.
      width={`calc(${span * 100}% + ${span - 1} * var(--day-gap) - 2 * var(--bar-inset))`}
      style={{ gridRow: lane + 1 }}
      onClick={onOpen}
    >
      {segment.singleDay ? (
        <span className="bar-label">
          {startTime}-{endTime} {name}
        </span>
      ) : (
        <>
          {startTime && <time>{startTime}</time>}
          <span className="bar-label">{name}</span>
          {endTime && <time>{endTime}</time>}
        </>
      )}
    </DewButton>
  );
}

export function Calendar({
  zone,
  onZoneChange,
}: {
  zone: string;
  onZoneChange: (zone: string) => void;
}) {
  const today = businessDate(new Date(), zone);
  const [month, setMonth] = useState(() => today.slice(0, 7));
  const [error, setError] = useState("");
  const tracks = useRef<HTMLDivElement>(null);
  const [capacity, setCapacity] = useState(1);
  const weeks = useMemo(() => calendarWeeks(month), [month]);
  const days = weeks.flat().filter((day) => day.supported);
  const calendar = useCalendarSchedules(
    days[0].date,
    days[days.length - 1].date,
    zone,
  );
  const segments = useMemo(
    () =>
      layoutSchedules(weeks, calendar.entries, capacity, (instant) =>
        localMinute(instant, zone),
      ),
    [weeks, calendar.entries, capacity, zone],
  );
  useLayoutEffect(() => {
    const container = tracks.current;
    if (!container) return;
    const measure = () =>
      setCapacity(
        scheduleCapacity(
          container.clientHeight,
          parseFloat(getComputedStyle(container).gridAutoRows),
        ),
      );
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(container);
    return () => observer.disconnect();
  }, [month]);
  useEffect(() => {
    const channel = new BroadcastChannel(selectionChannel);
    channel.onmessage = ({ data }) => {
      if (isCalendarMonth(data)) setMonth(data);
    };
    return () => channel.close();
  }, []);
  const previous = adjacentMonth(month, -1);
  const next = adjacentMonth(month, 1);

  async function openPage(request: Promise<void>) {
    setError("");
    try {
      await request;
    } catch (cause) {
      setError(errorMessage(cause));
    }
  }

  return (
    <section className="calendar-page main-calendar" aria-label="日历">
      <PeriodHeading
        label={month}
        unit="月"
        previous={previous ? () => setMonth(previous) : undefined}
        next={next ? () => setMonth(next) : undefined}
        onTitle={() => void openPage(openMonthPicker("calendar", month))}
      />
      <ScheduleZone zone={zone} onChange={onZoneChange} />
      {(error || calendar.error) && (
        <p role="alert" className="feedback error">
          {error || calendar.error}
        </p>
      )}
      <table className="calendar-table" aria-label={`${month} 日历`}>
        <colgroup>
          <col className="report-column" />
          <col span={7} />
        </colgroup>
        <thead>
          <tr>
            <td />
            {weekdays.map((day) => (
              <th scope="col" key={day}>
                <span className="weekday-prefix">星期</span>
                {day}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {weeks.map((week, weekIndex) => (
            <tr key={week[0].date}>
              <th scope="row">
                {week[0].supported && (
                  <ReportAction kind="周报" start={week[0].date}>
                    周报
                  </ReportAction>
                )}
              </th>
              {week.map((day, column) => (
                <td key={day.date} className="date-cell">
                  <DewButton
                    className={`calendar-date${day.inMonth ? "" : " outside-month"}`}
                    disabled={!day.supported}
                    aria-label={day.date}
                    aria-current={day.date === today ? "date" : undefined}
                    onClick={() =>
                      void openPage(openJournalWindow("day", day.date))
                    }
                  >
                    {day.day}
                  </DewButton>
                  <div
                    className="schedule-tracks"
                    ref={weekIndex === 0 && column === 0 ? tracks : undefined}
                  >
                    {segments[weekIndex]
                      .filter((segment) => segment.column === column)
                      .map((segment) => (
                        <ScheduleBar
                          key={segment.id}
                          segment={segment}
                          onOpen={() =>
                            void openPage(openSchedule(segment.id, zone))
                          }
                        />
                      ))}
                  </div>
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}

function YearSelector({
  year,
  onSelect,
  onCancel,
}: {
  year: number;
  onSelect: (year: number) => void;
  onCancel: () => void;
}) {
  const [value, setValue] = useState(String(year));
  return (
    <form
      className="year-selector"
      onSubmit={(event) => {
        event.preventDefault();
        onSelect(Number(value));
      }}
      onKeyDown={(event) => {
        if (event.key === "Escape") onCancel();
      }}
    >
      <label>
        年份
        <input
          type="number"
          min="1"
          max="9999"
          required
          autoFocus
          value={value}
          onChange={(event) => setValue(event.target.value)}
        />
      </label>
      <button type="submit" className="action">
        确定
      </button>
      <button type="button" className="action" onClick={onCancel}>
        取消
      </button>
    </form>
  );
}

export function MonthPicker() {
  const params = new URLSearchParams(window.location.search);
  const reports = params.get("mode") === "reports";
  const initialMonth = params.get("month");
  const [year, setYear] = useState(() =>
    Number(
      (isCalendarMonth(initialMonth) ? initialMonth : businessDate()).slice(
        0,
        4,
      ),
    ),
  );
  const [selectingYear, setSelectingYear] = useState(false);
  const [error, setError] = useState("");
  const yearLabel = String(year).padStart(4, "0");

  async function chooseMonth(month: string) {
    try {
      const channel = new BroadcastChannel(selectionChannel);
      channel.postMessage(month);
      channel.close();
      await getCurrentWindow().close();
    } catch (cause) {
      setError(errorMessage(cause));
    }
  }

  return (
    <section
      className="calendar-page month-picker"
      aria-label={reports ? "查看月报" : "年历"}
    >
      <PeriodHeading
        label={yearLabel}
        unit="年"
        previous={year > 1 ? () => setYear(year - 1) : undefined}
        next={year < 9999 ? () => setYear(year + 1) : undefined}
        onTitle={() => setSelectingYear((open) => !open)}
      >
        {selectingYear && (
          <YearSelector
            key={year}
            year={year}
            onSelect={(selected) => {
              setYear(selected);
              setSelectingYear(false);
            }}
            onCancel={() => setSelectingYear(false)}
          />
        )}
      </PeriodHeading>
      {error && (
        <p role="alert" className="feedback error">
          {error}
        </p>
      )}
      <div className="months-grid">
        {Array.from({ length: 12 }, (_, index) => {
          const number = index + 1;
          const month = `${yearLabel}-${String(number).padStart(2, "0")}`;
          return reports ? (
            <ReportAction key={month} kind="月报" start={`${month}-01`}>
              {number} 月
            </ReportAction>
          ) : (
            <DewButton
              key={month}
              className="period-dew"
              aria-label={month}
              onClick={() => void chooseMonth(month)}
            >
              {number} 月
            </DewButton>
          );
        })}
      </div>
    </section>
  );
}
