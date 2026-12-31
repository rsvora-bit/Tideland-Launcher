export interface DownloadRecord {
  id: string;
  kind: 'release' | 'branch';
  /** Tag of the release or name of the branch; it is all that a new attempt needs. */
  target: string;
  startedAt: number;
  finishedAt: number | null;
  state: 'running' | 'done' | 'failed' | 'cancelled';
  reason: string | null;
}

export const DOWNLOAD_HISTORY_KEY = 'tideland-launcher:downloads';
const LIMIT = 12;

/** Reads the stored list. What was still running when the launcher closed did not finish. */
export function readHistory(raw: string | null): DownloadRecord[] {
  try {
    const list: unknown = JSON.parse(raw ?? '[]');
    if (!Array.isArray(list)) return [];
    return list
      .filter(
        (item): item is DownloadRecord =>
          Boolean(item) &&
          typeof item.id === 'string' &&
          typeof item.target === 'string' &&
          typeof item.startedAt === 'number' &&
          (item.kind === 'release' || item.kind === 'branch') &&
          ['running', 'done', 'failed', 'cancelled'].includes(item.state)
      )
      .slice(0, LIMIT)
      .map((item) => (item.state === 'running' ? { ...item, state: 'failed', reason: 'Launcher se během stahování zavřel.' } : item));
  } catch {
    return [];
  }
}

export function startRecord(list: readonly DownloadRecord[], kind: DownloadRecord['kind'], target: string, now: number): DownloadRecord[] {
  const record: DownloadRecord = { id: `${now}-${target}`, kind, target, startedAt: now, finishedAt: null, state: 'running', reason: null };
  return [record, ...list].slice(0, LIMIT);
}

/** Closes the newest running record of this kind. */
export function finishRecord(
  list: readonly DownloadRecord[],
  kind: DownloadRecord['kind'],
  state: Exclude<DownloadRecord['state'], 'running'>,
  reason: string | null,
  now: number
): DownloadRecord[] {
  const at = list.findIndex((item) => item.kind === kind && item.state === 'running');
  return list.map((item, index) => (index === at ? { ...item, state, reason, finishedAt: now } : item));
}

/** Only the newest attempt at a target can be repeated, and only when it did not succeed. */
export function canRetry(list: readonly DownloadRecord[], record: DownloadRecord): boolean {
  if (record.state !== 'failed' && record.state !== 'cancelled') return false;
  return list.find((item) => item.kind === record.kind && item.target === record.target)?.id === record.id;
}
