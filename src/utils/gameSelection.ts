import type { DevRepoStatus, InstalledVersion, LauncherConfig } from '../types';

/**
 * Whether exactly the selected source can be launched. It never looks for a replacement.
 * The snapshot lists only versions whose `dist/index.html` exists; `distReady` says the same about the local folder.
 */
export function hasPlayableSelection(
  config: Pick<LauncherConfig, 'activeSource' | 'friendMode' | 'developerMode'> | null | undefined,
  devStatus: Pick<DevRepoStatus, 'valid' | 'distReady'> | null | undefined,
  versions: readonly Pick<InstalledVersion, 'id'>[],
  externalReady = false
): boolean {
  if (!config) return false;
  if (config.activeSource === 'external') return externalReady;
  if (config.activeSource === 'dev') {
    return Boolean(config.developerMode && !config.friendMode && devStatus?.valid && devStatus.distReady);
  }
  return versions.some((version) => config.activeSource === `version:${version.id}`);
}

/** Says next to the play button what it will start. */
export function launchTargetLabel(
  config: Pick<LauncherConfig, 'activeSource' | 'externalGamePath'>,
  devStatus: Pick<DevRepoStatus, 'gitBranch' | 'distModifiedAt'>,
  versions: readonly Pick<InstalledVersion, 'id' | 'name' | 'customLabel'>[]
): string | null {
  if (config.activeSource === 'dev') {
    return ['Lokální složka', devStatus.gitBranch, devStatus.distModifiedAt && `build ${devStatus.distModifiedAt}`].filter(Boolean).join(' · ');
  }
  if (config.activeSource === 'external') return config.externalGamePath ? `Složka · ${config.externalGamePath}` : null;
  const version = versions.find((item) => config.activeSource === `version:${item.id}`);
  return version ? version.customLabel || version.name : null;
}
