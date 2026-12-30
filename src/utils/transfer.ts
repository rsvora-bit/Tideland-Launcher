/** Bytes really received over the last few seconds. Without fresh data the speed falls to zero instead of keeping its last value. */
export class SpeedMeter {
  private readonly samples: { at: number; bytes: number }[] = [];
  private readonly windowMs: number;

  constructor(windowMs = 3000) {
    this.windowMs = windowMs;
  }

  /** `bytes` is everything received so far. */
  add(bytes: number, at: number): void {
    const last = this.samples.at(-1);
    if (last && bytes < last.bytes) this.samples.length = 0;
    this.samples.push({ at, bytes });
    while (this.samples.length > 2 && at - this.samples[1]!.at >= this.windowMs) this.samples.shift();
  }

  /** Bytes per second, or null until there is something to measure. */
  speed(now: number): number | null {
    const last = this.samples.at(-1);
    if (!last) return null;
    if (now - last.at > this.windowMs) return 0;
    const first = this.samples[0]!;
    const time = last.at - first.at;
    return time < 200 ? null : ((last.bytes - first.bytes) * 1000) / time;
  }
}

const MB = 1024 * 1024;
const megabytes = (bytes: number) => (bytes / MB).toFixed(1).replace('.', ',');

export function formatDuration(seconds: number): string {
  const s = Math.max(1, Math.round(seconds));
  if (s < 60) return `${s} s`;
  const minutes = Math.floor(s / 60);
  if (minutes < 60) return `${minutes} min ${s % 60} s`;
  return `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
}

/** "45 % · 12,3 / 27,0 MB · 4,1 MB/s · zbývá 4 s". What is not known is left out; nothing is guessed. */
export function formatTransfer(downloaded: number, total: number | null, speed: number | null): string {
  const parts: string[] = [];
  if (total && total > 0) {
    parts.push(`${Math.min(100, Math.floor((downloaded / total) * 100))} %`);
    parts.push(`${megabytes(downloaded)} / ${megabytes(total)} MB`);
  } else {
    parts.push(`${megabytes(downloaded)} MB`);
  }
  if (speed !== null) {
    if (speed <= 0) {
      parts.push('čekám na data');
    } else {
      parts.push(speed < 0.1 * MB ? `${Math.max(1, Math.round(speed / 1024))} kB/s` : `${megabytes(speed)} MB/s`);
      if (total && total > downloaded) parts.push(`zbývá ${formatDuration((total - downloaded) / speed)}`);
    }
  }
  return parts.join(' · ');
}
