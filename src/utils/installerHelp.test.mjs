import test from 'node:test';
import assert from 'node:assert/strict';
import { checksumCommand, explainUpdaterError } from './installerHelp.ts';

test('the checksum command names the installer of the system', () => {
  assert.match(checksumCommand('v0.7.0', false), /Get-FileHash.*Tideland\.Launcher_0\.7\.0_x64-setup\.exe/);
  assert.match(checksumCommand('0.7.0', true), /Tideland\.Launcher_0\.7\.0_universal\.dmg\.sha256" \| shasum/);
});
test('nothing but a plain version enters the command', () => {
  assert.equal(checksumCommand('v1.0.0"; calc; "', false), null);
  assert.equal(checksumCommand('$(calc)', true), null);
});
test('errors of the updater give advice and keep the original text', () => {
  assert.match(explainUpdaterError('Access is denied. (os error 5)', false), /antivirus.*os error 5/);
  assert.match(explainUpdaterError('Permission denied (os error 13)', true), /Aplikace/);
  assert.match(explainUpdaterError(new Error('error sending request for url (https://github.com/rsvora-bit/Tideland-Launcher/releases)'), false), /připojení/);
  assert.match(explainUpdaterError('The signature verification failed', false), /Podpis/);
  assert.equal(explainUpdaterError('Aktualizace už není dostupná.', false), 'Aktualizace už není dostupná.');
});
