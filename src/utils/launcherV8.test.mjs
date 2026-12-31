import test from 'node:test';
import assert from 'node:assert/strict';
import { activeProfile, withProfile } from './profiles.ts';
import { lastBackupText, playedSinceBackup, switchRisk } from './saveGuard.ts';
import { canRetry, finishRecord, readHistory, startRecord } from './downloadHistory.ts';
import { releasesSincePlayed } from './sinceLastPlayed.ts';
import { diffAreas } from './diffAreas.ts';
import { chartScale } from './benchmarkChart.ts';

const profiles = [
  { id: 'system', name: 'Systémový', mode: 'system' },
  { id: 'isolated', name: 'Izolovaný', mode: 'isolated' },
];
const config = { activeSource: 'version:a', profileMode: 'system', browserProfiles: profiles, defaultProfileId: 'system', versionProfiles: {} };

test('a change of the profile reaches the one the game starts with', () => {
  // `profileMode` alone, as the button did up to v0.7.0, changes nothing.
  assert.equal(activeProfile({ ...config, profileMode: 'isolated' }).id, 'system');
  const next = withProfile(config, profiles[1]);
  assert.equal(activeProfile(next).id, 'isolated');
  assert.equal(next.profileMode, 'isolated');
});
test('a slot with its own profile keeps the default of the others', () => {
  const own = { ...config, versionProfiles: { a: 'isolated' } };
  assert.equal(activeProfile(own).id, 'isolated');
  const next = withProfile(own, profiles[0]);
  assert.equal(activeProfile(next).id, 'system');
  assert.equal(next.defaultProfileId, 'system');
  assert.equal(activeProfile({ ...own, activeSource: 'version:b' }).id, 'system');
});

const slot = (id, version, branch = null) => ({ id, name: id, version, branch, releaseTag: null, customLabel: null });
test('a switch is risky between versions and between channels', () => {
  const versions = [slot('old', 'v0.20.0'), slot('new', 'v0.21.0'), slot('fix', 'v0.21.1'), slot('dev', 'v0.21.0', 'dev/next')];
  assert.match(switchRisk('version:new', 'version:old', versions), /starší/);
  assert.match(switchRisk('version:old', 'version:new', versions), /novější/);
  assert.equal(switchRisk('version:new', 'version:fix', versions), null);
  assert.match(switchRisk('version:new', 'version:dev', versions), /vývojovou/);
  assert.match(switchRisk('version:new', 'external', versions), /není známá/);
  assert.equal(switchRisk('version:gone', 'version:new', versions), null);
});
test('the reminder knows the newest backup', () => {
  const backup = (modifiedAt, seed) => ({ fileName: `${seed}.json`, sizeBytes: 2048, modifiedAt, metadata: { seed } });
  assert.match(lastBackupText([]), /žádnou/);
  assert.match(lastBackupText([backup('2026-01-01 10:00:00', 1), backup('2026-02-01 10:00:00', 2)]), /2\.json.*seed 2, 2 kB/);
  const played = { lastPlayedAt: '2026-01-15 10:00:00' };
  assert.equal(playedSinceBackup(played, [backup('2026-01-01 10:00:00', 1)]), true);
  assert.equal(playedSinceBackup(played, [backup('2026-02-01 10:00:00', 1)]), false);
  assert.equal(playedSinceBackup({}, []), false);
});

test('history offers a new attempt only for the newest failure', () => {
  let list = startRecord([], 'release', 'v0.21.0', 1);
  list = finishRecord(list, 'release', 'failed', 'síť', 2);
  assert.equal(canRetry(list, list[0]), true);
  list = finishRecord(startRecord(list, 'release', 'v0.21.0', 3), 'release', 'done', null, 4);
  assert.deepEqual(list.map((item) => canRetry(list, item)), [false, false]);
  assert.equal(readHistory(JSON.stringify(startRecord([], 'branch', 'main', 1)))[0].state, 'failed');
  assert.deepEqual(readHistory('{broken'), []);
  assert.deepEqual(readHistory('[null,{"id":1}]'), []);
});

test('news start after the release that was played last', () => {
  const releases = ['v0.19.0', 'v0.20.0', 'v0.21.0', 'v0.22.0'].map((tagName) => ({ tagName }));
  const versions = [
    { releaseTag: 'v0.19.0', lastPlayedAt: '2026-01-01' },
    { releaseTag: 'v0.21.0', lastPlayedAt: null },
  ];
  const tags = (tag) => releasesSincePlayed({ releaseTag: tag }, versions, releases).map((item) => item.tagName);
  assert.deepEqual(tags('v0.21.0'), ['v0.21.0', 'v0.20.0']);
  assert.deepEqual(tags('v0.19.0'), []);
  assert.deepEqual(tags(null), []);
});

test('the scale of the chart has round steps and holds every value', () => {
  assert.deepEqual(chartScale([144, 60]), { max: 150, ticks: [0, 50, 100, 150] });
  assert.deepEqual(chartScale([]), { max: 60, ticks: [0, 20, 40, 60] });
  assert.ok(chartScale([601]).max >= 601);
});

test('a comparison without pictures names the changed folders', () => {
  const report = { addedFiles: ['index.html'], changedFiles: ['assets/a/b/c/one.glb', 'assets/a/b/d/two.glb'], removedFiles: ['assets/a/b/three.glb'] };
  assert.deepEqual(diffAreas(report), [['assets/a/b', ['změněno 2', 'odebráno 1']], ['hlavní složka', ['přidáno 1']]]);
});
