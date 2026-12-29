import test from 'node:test';
import assert from 'node:assert/strict';
import { isNewerLauncherVersion, readCachedLauncherUpdate, shouldCheckLauncherUpdate } from './launcherUpdateCache.ts';

test('launcher release check is due on first run and after twelve hours', () => {
  const now = 1_800_000_000_000;
  assert.equal(shouldCheckLauncherUpdate(null, now), true);
  assert.equal(shouldCheckLauncherUpdate(String(now - 12 * 60 * 60 * 1000), now), true);
  assert.equal(shouldCheckLauncherUpdate(String(now - 60_000), now), false);
});

test('launcher release check retries invalid or future timestamps', () => {
  assert.equal(shouldCheckLauncherUpdate('bad', 1_800_000_000_000), true);
  assert.equal(shouldCheckLauncherUpdate('1900000000000', 1_800_000_000_000), true);
});

test('cached launcher notice survives restart and only accepts the official installer path', () => {
  const update = {
    latestTag: 'v0.7.0',
    htmlUrl: 'https://github.com/rsvora-bit/Tideland-Launcher/releases/tag/v0.7.0',
    updateAvailable: true,
    releaseNotes: 'Notes',
    installerUrl: 'https://github.com/rsvora-bit/Tideland-Launcher/releases/download/v0.7.0/Tideland-Launcher.exe',
  };
  assert.deepEqual(readCachedLauncherUpdate(JSON.stringify(update)), update);
  assert.equal(readCachedLauncherUpdate(JSON.stringify({ ...update, installerUrl: 'https://evil.example/x.exe' })), null);
  assert.equal(readCachedLauncherUpdate('{'), null);
});

test('stored launcher notice disappears once that version is installed', () => {
  assert.equal(isNewerLauncherVersion('v0.7.0', '0.6.0'), true);
  assert.equal(isNewerLauncherVersion('v0.10.0', '0.9.1'), true);
  assert.equal(isNewerLauncherVersion('v0.7.0', '0.7.0'), false);
  assert.equal(isNewerLauncherVersion('v0.7', '0.7.1'), false);
  assert.equal(isNewerLauncherVersion('v0.7.0', undefined), false);
});
