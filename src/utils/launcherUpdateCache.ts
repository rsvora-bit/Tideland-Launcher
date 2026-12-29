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
