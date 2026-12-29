import type { LauncherUpdateInfo } from '../types';

export const LAST_LAUNCHER_CHECK_KEY = 'tideland-launcher:last-launcher-release-check';
export const CACHED_LAUNCHER_UPDATE_KEY = 'tideland-launcher:cached-launcher-update';
export const LAUNCHER_CHECK_INTERVAL_MS = 12 * 60 * 60 * 1000;

export function shouldCheckLauncherUpdate(lastCheckedAt: string | null, now = Date.now()): boolean {
  if (!lastCheckedAt) return true;
  const timestamp = Number(lastCheckedAt);
  if (!Number.isFinite(timestamp) || timestamp <= 0 || timestamp > now + LAUNCHER_CHECK_INTERVAL_MS) return true;
  return now - timestamp >= LAUNCHER_CHECK_INTERVAL_MS;
}

export function readCachedLauncherUpdate(raw: string | null): LauncherUpdateInfo | null {
  if (!raw) return null;
  try {
    const value = JSON.parse(raw) as Partial<LauncherUpdateInfo>;
    if (
      typeof value.latestTag !== 'string' ||
      typeof value.htmlUrl !== 'string' ||
      value.updateAvailable !== true ||
      typeof value.releaseNotes !== 'string' ||
      typeof value.installerUrl !== 'string'
    ) return null;
    const installer = new URL(value.installerUrl);
    if (
      installer.protocol !== 'https:' ||
      installer.hostname !== 'github.com' ||
      !installer.pathname.startsWith('/rsvora-bit/Tideland-Launcher/releases/download/')
    ) return null;
    return value as LauncherUpdateInfo;
  } catch {
    return null;
  }
}

/** A stored notice is stale once that version, or a newer one, is installed. */
export function isNewerLauncherVersion(tag: string, installed: string | null | undefined): boolean {
  if (!installed) return false;
  const parts = (value: string) =>
    (value.trim().replace(/^v/i, '').split('-')[0] ?? '').split('.').map((part) => Number(part) || 0);
  const next = parts(tag);
  const current = parts(installed);
  for (let i = 0; i < 3; i += 1) {
    const diff = (next[i] ?? 0) - (current[i] ?? 0);
    if (diff !== 0) return diff > 0;
  }
  return false;
}
