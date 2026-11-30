import { t } from "./i18n";

const regions: Record<string, string> = {
  "Asia/Shanghai": "中国 · 北京",
  "Asia/Tokyo": "日本 · 东京",
  "America/New_York": "美国 · 纽约",
  "America/Chicago": "美国 · 芝加哥",
  "America/Denver": "美国 · 丹佛",
  "America/Phoenix": "美国 · 凤凰城",
  "America/Los_Angeles": "美国 · 洛杉矶",
  "America/Anchorage": "美国 · 安克雷奇",
  "Pacific/Honolulu": "美国 · 檀香山",
};

export function ScheduleZone({
  zone,
  onChange,
  settings = false,
}: {
  zone: string;
  onChange: (zone: string) => void;
  settings?: boolean;
}) {
  return (
    <label className="schedule-zone">
      {t(settings ? "工作国家／地区" : "日程时区")}
      <select value={zone} onChange={(event) => onChange(event.target.value)}>
        {!Object.hasOwn(regions, zone) && <option>{zone}</option>}
        {Object.entries(regions).map(([value, label]) => (
          <option key={value} value={value}>
            {t(label)}
          </option>
        ))}
      </select>
    </label>
  );
}
