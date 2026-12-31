import { useEffect, useState } from 'react';

/** Whole seconds since `startedAtMs`, zero while nothing runs. The one clock for every place that shows it. */
export function useElapsedSeconds(active: boolean, startedAtMs: number | undefined): number {
  const [now, setNow] = useState(() => Date.now());
  const running = active && startedAtMs !== undefined;
  useEffect(() => {
    if (!running) return;
    setNow(Date.now());
    const timer = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, [running, startedAtMs]);
  return running ? Math.max(0, Math.floor((now - startedAtMs) / 1000)) : 0;
}
