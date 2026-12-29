import { readdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

// Collect signatures from Windows x64 and a universal macOS build.
export async function makeManifest(dir, tag, repository, notes = '', pubDate = new Date().toISOString()) {
  if (!/^v\d+\.\d+\.\d+$/.test(tag)) throw new Error('Expected stable vX.Y.Z tag');
  if (repository !== 'rsvora-bit/Tideland-Launcher') throw new Error('Unexpected repository');
  const files = await readdir(dir);
  const version = tag.slice(1);
  const windows = files.filter(f => f === `Tideland.Launcher_${version}_x64-setup.exe.sig`);
  const mac = files.filter(f => f === 'Tideland.Launcher.app.tar.gz.sig');
  if (windows.length !== 1 || mac.length !== 1) throw new Error('Expected one Windows x64 and one universal macOS signature');
  const platform = async sig => {
    const file = sig.slice(0, -4);
    if (!files.includes(file)) throw new Error('Missing update bundle: ' + file);
    const signature = (await readFile(join(dir, sig), 'utf8')).trim();
    const decoded = Buffer.from(signature, 'base64').toString('utf8');
    const minisignText = signature.startsWith('untrusted comment:') ? signature : decoded;
    const lines = minisignText.split(/\r?\n/);
    if (lines.length < 4 || !lines[0].startsWith('untrusted comment:') || !/^[A-Za-z0-9+/]+={0,2}$/.test(lines[1] ?? '') || !lines[2].startsWith('trusted comment:') || !/^[A-Za-z0-9+/]+={0,2}$/.test(lines[3] ?? '')) {
      throw new Error('Malformed minisign signature: ' + sig);
    }
    return { signature, url: 'https://github.com/' + repository + '/releases/download/' + tag + '/' + encodeURIComponent(file) };
  };
  const win = await platform(windows[0]);
  const apple = await platform(mac[0]);
  if (!Number.isFinite(Date.parse(pubDate))) throw new Error('Invalid publication date');
  return { version, notes, pub_date: new Date(pubDate).toISOString(), platforms: {
    'windows-x86_64': win, 'darwin-aarch64': apple, 'darwin-x86_64': apple
  } };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [dir, tag, repository, output, notesFile] = process.argv.slice(2);
  if (!dir || !tag || !repository || !output) throw new Error('Usage: make-updater-manifest.mjs DIR TAG OWNER/REPO OUTPUT [NOTES_FILE]');
  const notes = notesFile ? await readFile(notesFile, 'utf8') : '';
  await writeFile(output, JSON.stringify(await makeManifest(dir, tag, repository, notes), null, 2) + '\n');
}
