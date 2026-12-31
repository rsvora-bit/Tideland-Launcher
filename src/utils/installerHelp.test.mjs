import test from 'node:test';
import assert from 'node:assert/strict';
import { explainUpdaterError } from './installerHelp.ts';

test('errors of the updater give advice and keep the original text', () => {
  assert.match(explainUpdaterError('Access is denied. (os error 5)', false), /antivirus.*os error 5/);
  assert.match(explainUpdaterError('Permission denied (os error 13)', true), /Aplikace/);
  assert.match(explainUpdaterError(new Error('error sending request for url (https://github.com/rsvora-bit/Tideland-Launcher/releases)'), false), /připojení/);
  assert.match(explainUpdaterError('The signature verification failed', false), /Podpis/);
  assert.equal(explainUpdaterError('Aktualizace už není dostupná.', false), 'Aktualizace už není dostupná.');
});
