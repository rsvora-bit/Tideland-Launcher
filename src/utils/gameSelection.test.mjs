import test from 'node:test';
import assert from 'node:assert/strict';
import { hasPlayableSelection } from './gameSelection.ts';

test('a fresh player has no playable selection', () => {
  assert.equal(hasPlayableSelection('dev', true, true, []), false);
  assert.equal(hasPlayableSelection('version:missing', false, false, []), false);
});
test('existing selection is preserved and missing installations are rejected', () => {
  assert.equal(hasPlayableSelection('version:stable', true, false, ['stable']), true);
  assert.equal(hasPlayableSelection('version:old', false, true, ['new']), false);
  assert.equal(hasPlayableSelection('dev', false, true, []), true);
  assert.equal(hasPlayableSelection('dev', false, false, []), false);
});
