import type { VersionDiffReport } from '../types';

/** Folders with changes and what happened in them, the most changed first. */
export function diffAreas(report: Pick<VersionDiffReport, 'addedFiles' | 'changedFiles' | 'removedFiles'>): [string, string[]][] {
  const areas = new Map<string, [number, number, number]>();
  [report.addedFiles, report.changedFiles, report.removedFiles].forEach((files, kind) => {
    for (const file of files) {
      const parts = file.replaceAll('\\', '/').split('/').slice(0, -1);
      const area = parts.slice(0, 3).join('/') || 'hlavní složka';
      const counts = areas.get(area) ?? [0, 0, 0];
      counts[kind]! += 1;
      areas.set(area, counts);
    }
  });
  const names = ['přidáno', 'změněno', 'odebráno'];
  const sum = (counts: number[]) => counts.reduce((a, b) => a + b, 0);
  return [...areas]
    .sort((a, b) => sum(b[1]) - sum(a[1]) || a[0].localeCompare(b[0]))
    .map(([area, counts]) => [area, counts.flatMap((count, kind) => (count ? [`${names[kind]} ${count}`] : []))]);
}
