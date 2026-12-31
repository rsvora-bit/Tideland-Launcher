import test from 'node:test';
import assert from 'node:assert/strict';
import { hasPlayableSelection, launchTargetLabel } from './gameSelection.ts';

const ready = { valid: true, distReady: true };
const dev = { activeSource: 'dev', friendMode: false, developerMode: true };

test('a fresh player has no playable selection', () => {
  assert.equal(hasPlayableSelection(null, ready, []), false);
  assert.equal(hasPlayableSelection({ ...dev, friendMode: true }, ready, []), false);
  assert.equal(hasPlayableSelection({ ...dev, activeSource: 'version:missing' }, ready, []), false);
});
test('the local folder needs developer mode, a valid repository and a finished build', () => {
  assert.equal(hasPlayableSelection(dev, ready, []), true);
  assert.equal(hasPlayableSelection({ ...dev, developerMode: false }, ready, []), false);
  assert.equal(hasPlayableSelection(dev, { valid: false, distReady: true }, []), false);
  assert.equal(hasPlayableSelection(dev, { valid: true, distReady: false }, []), false);
  assert.equal(hasPlayableSelection(dev, null, [{ id: 'stable' }]), false);
});
test('a missing version is not replaced by another one', () => {
  const chosen = { activeSource: 'version:old', friendMode: false, developerMode: true };
  assert.equal(hasPlayableSelection(chosen, ready, [{ id: 'old' }]), true);
  assert.equal(hasPlayableSelection(chosen, ready, [{ id: 'new' }]), false);
});
test('the label names what will be started', () => {
  assert.equal(launchTargetLabel(dev, { gitBranch: 'main', distModifiedAt: '1. 1.' }, []), 'Lokální složka · main · build 1. 1.');
  assert.equal(launchTargetLabel({ activeSource: 'version:a' }, {}, [{ id: 'a', name: 'Main', customLabel: null }]), 'Main');
  assert.equal(launchTargetLabel({ activeSource: 'version:b' }, {}, [{ id: 'a', name: 'Main', customLabel: null }]), null);
});
test('a folder outside of the library is playable only while it exists', () => {
  const external = { activeSource: 'external', friendMode: true, developerMode: false, externalGamePath: 'C:\\Hry\\dist' };
  assert.equal(hasPlayableSelection(external, null, [{ id: 'a' }], true), true);
  assert.equal(hasPlayableSelection(external, null, [{ id: 'a' }]), false);
  assert.match(launchTargetLabel(external, {}, []), /Hry/);
});
