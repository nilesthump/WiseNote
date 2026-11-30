import { useEffect, useState } from "react";

// Refresh when a schedule crosses its next boundary, including after sleep.
export function useScheduleClock(boundary?: number) {
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    let timer: number | undefined;
    const refresh = () => {
      clearTimeout(timer);
      const current = Date.now();
      setNow(current);
      if (boundary !== undefined && boundary > current) {
        timer = window.setTimeout(
          refresh,
          Math.min(boundary - current, 2_147_483_647),
        );
      }
    };
    refresh();
    window.addEventListener("focus", refresh);
    return () => {
      clearTimeout(timer);
      window.removeEventListener("focus", refresh);
    };
  }, [boundary]);
  return now;
}
