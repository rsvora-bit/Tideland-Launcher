import type { DevRepoStatus, InstalledVersion, SaveBackupEntry } from '../types';
import { compareVersions } from './semver.ts';

interface GameKind {
  label: string;
  version: string | null;
  dev: boolean;
}

function gameKind(source: string, versions: readonly InstalledVersion[], dev: Pick<DevRepoStatus, 'packageVersion'> | null | undefined): GameKind | null {
  if (source === 'dev') return { label: 'lokální složka', version: dev?.packageVersion ?? null, dev: true };
  if (source === 'external') return { label: 'složka v počítači', version: null, dev: false };
  const version = versions.find((item) => source === `version:${item.id}`);
  if (!version) return null;
  return {
    label: version.customLabel || version.name,
    version: `${version.releaseTag ?? ''} ${version.version} ${version.name}`.match(/\d+\.\d+\.\d+/)?.[0] ?? null,
    dev: version.branch?.startsWith('dev/') ?? false,
  };
}

const minor = (version: string) => version.split('.').slice(0, 2).join('.');

/** Why the saves deserve a backup before this switch, or null when there is no reason. */
export function switchRisk(
  from: string,
  to: string,
  versions: readonly InstalledVersion[],
  dev?: Pick<DevRepoStatus, 'packageVersion'> | null
): string | null {
  const a = gameKind(from, versions, dev);
  const b = gameKind(to, versions, dev);
  if (!a || !b) return null;
  const way = `${a.label} → ${b.label}`;
  if (a.version && b.version && minor(a.version) !== minor(b.version)) {
    return compareVersions(b.version, a.version) < 0
      ? `Přecházíš na starší hru (${way}). Pozice uložené v novější verzi nemusí jít načíst.`
      : `Přecházíš na novější hru (${way}). Pozice, které v ní uložíš, už starší verze nemusí načíst.`;
  }
  if (a.dev !== b.dev) return `Přecházíš mezi stabilní a vývojovou hrou (${way}). Vývojová hra může savy změnit.`;
  if (!a.version !== !b.version) return `U jedné z her není známá verze (${way}).`;
  return null;
}

/** Tells what the newest backup holds, so that it is clear whether it is worth making another. */
export function lastBackupText(backups: readonly SaveBackupEntry[]): string {
  const last = [...backups].sort((a, b) => b.modifiedAt.localeCompare(a.modifiedAt))[0];
  if (!last) return 'V launcheru zatím žádnou zálohu nemáš.';
  const size = (last.sizeBytes / 1024).toFixed(0);
  const seed = last.metadata.seed !== null ? `, seed ${last.metadata.seed}` : '';
  return `Poslední záloha: ${last.label || last.fileName} (${last.modifiedAt}${seed}, ${size} kB).`;
}

/** An update of the played build needs a reminder only when it was played after the newest backup. */
export function playedSinceBackup(version: InstalledVersion | undefined, backups: readonly SaveBackupEntry[]): boolean {
  const played = version?.lastPlayedAt;
  return Boolean(played) && !backups.some((backup) => backup.modifiedAt >= played!);
}
