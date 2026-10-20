import { useEffect, useState } from "react";

/** Keep a closing panel in the layout until its shared CSS exit finishes. */
export function useExitPresence<T>(value: T | null): T | null {
  const [shown, setShown] = useState(value);
  if (value !== null && shown !== value) setShown(value);
  useEffect(() => {
    if (value !== null) return;
    const duration = Number.parseFloat(
      getComputedStyle(document.documentElement).getPropertyValue("--motion-exit"),
    );
    const timer = window.setTimeout(() => setShown(null), duration || 0);
    return () => window.clearTimeout(timer);
  }, [value]);
  return value ?? shown;
}
