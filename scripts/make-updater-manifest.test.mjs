import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, writeFile, copyFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { makeManifest } from './make-updater-manifest.mjs';

test('manifest maps signed Windows and universal macOS bundles to stable updater platforms', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'tideland-updater-'));
  try {
    const fixtures = fileURLToPath(new URL('./fixtures/', import.meta.url));
    for (const file of ['Tideland.Launcher_0.6.0_x64-setup.exe', 'Tideland.Launcher_0.6.0_x64-setup.exe.sig', 'Tideland.Launcher.app.tar.gz', 'Tideland.Launcher.app.tar.gz.sig']) {
      await copyFile(join(fixtures, file.endsWith('.sig') ? 'tauri-cli-bundle.sig' : 'tauri-cli-bundle.txt'), join(dir, file));
    }
    const manifest = await makeManifest(dir, 'v0.6.0', 'rsvora-bit/Tideland-Launcher', 'Release notes', '2026-01-02T03:04:05Z');
    assert.equal(manifest.version, '0.6.0');
    assert.equal(manifest.notes, 'Release notes');
    assert.equal(manifest.pub_date, '2026-01-02T03:04:05.000Z');
    assert.match(Buffer.from(manifest.platforms['windows-x86_64'].signature, 'base64').toString(), /^untrusted comment: signature from tauri secret key/);
    assert.equal(manifest.platforms['darwin-aarch64'].url, manifest.platforms['darwin-x86_64'].url);
    assert.match(manifest.platforms['windows-x86_64'].url, /^https:\/\/github\.com\/rsvora-bit\/Tideland-Launcher\/releases\/download\/v0\.6\.0\/Tideland\.Launcher_0\.6\.0_x64-setup\.exe$/);
  } finally { await rm(dir, { recursive: true, force: true }); }
});

test('manifest rejects prereleases, unexpected repositories, and missing signed bundle files', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'tideland-updater-'));
  try {
    await assert.rejects(makeManifest(dir, 'v0.6.0-rc.1', 'rsvora-bit/Tideland-Launcher'));
    await assert.rejects(makeManifest(dir, 'v0.6.0', 'other/repo'));
    await assert.rejects(makeManifest(dir, 'v0.6.0', 'rsvora-bit/Tideland-Launcher'));
  } finally { await rm(dir, { recursive: true, force: true }); }
});

test('manifest rejects malformed signature content instead of treating arbitrary text as signed', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'tideland-updater-'));
  try {
    await writeFile(join(dir, 'Tideland.Launcher_0.6.0_x64-setup.exe'), 'bundle');
    await writeFile(join(dir, 'Tideland.Launcher_0.6.0_x64-setup.exe.sig'), 'garbage');
    await writeFile(join(dir, 'Tideland.Launcher.app.tar.gz'), 'bundle');
    await writeFile(join(dir, 'Tideland.Launcher.app.tar.gz.sig'), 'garbage');
    await assert.rejects(makeManifest(dir, 'v0.6.0', 'rsvora-bit/Tideland-Launcher'), /Malformed minisign/);
  } finally { await rm(dir, { recursive: true, force: true }); }
});
