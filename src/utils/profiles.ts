import type { BrowserProfile, LauncherConfig } from '../types';

type ProfileConfig = Pick<LauncherConfig, 'activeSource' | 'profileMode' | 'browserProfiles' | 'defaultProfileId' | 'versionProfiles'>;

const slotOf = (config: Pick<LauncherConfig, 'activeSource'>) =>
  config.activeSource.startsWith('version:') ? config.activeSource.slice('version:'.length) : null;

/** The profile the game really starts with: that of the slot, otherwise the default one. Same rule as in lib.rs. */
export function activeProfile(config: ProfileConfig): BrowserProfile | null {
  const slot = slotOf(config);
  const id = (slot && config.versionProfiles?.[slot]) || config.defaultProfileId;
  return config.browserProfiles?.find((profile) => profile.id === id) ?? null;
}

/** Changes the profile where it takes effect. `profileMode` alone changes nothing once profiles have names. */
export function withProfile<T extends ProfileConfig>(config: T, profile: BrowserProfile): T {
  const slot = slotOf(config);
  if (slot && config.versionProfiles?.[slot]) {
    return { ...config, versionProfiles: { ...config.versionProfiles, [slot]: profile.id } };
  }
  return { ...config, defaultProfileId: profile.id, profileMode: profile.mode };
}
