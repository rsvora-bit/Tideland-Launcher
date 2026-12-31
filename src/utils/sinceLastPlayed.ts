import type { GithubReleaseInfo, InstalledVersion } from '../types';
import { compareVersions } from './semver.ts';

/** Releases between the one played last and the selected one, the newest first. */
export function releasesSincePlayed(
  selected: Pick<InstalledVersion, 'releaseTag'> | null,
  versions: readonly Pick<InstalledVersion, 'releaseTag' | 'lastPlayedAt'>[],
  releases: readonly GithubReleaseInfo[]
): GithubReleaseInfo[] {
  const tag = selected?.releaseTag;
  const played = versions
    .filter((version) => version.releaseTag && version.lastPlayedAt)
    .sort((a, b) => b.lastPlayedAt!.localeCompare(a.lastPlayedAt!))[0]?.releaseTag;
  if (!tag || !played) return [];
  return releases
    .filter((release) => compareVersions(release.tagName, played) > 0 && compareVersions(release.tagName, tag) <= 0)
    .sort((a, b) => compareVersions(b.tagName, a.tagName));
}
