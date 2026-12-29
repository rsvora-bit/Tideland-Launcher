import { readdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

// Collect signatures from Windows x64 and a universal macOS build.
export async function makeManifest(dir, tag, repository, notes = '') {
  if (!/^v\d+\.\d+\.\d+$/.test(tag)) throw new Error('Expected stable vX.Y.Z tag');
  if (repository !== 'rsvora-bit/Tideland-Launcher') throw new Error('Unexpected repository');
  const files = await readdir(dir);
  const windows = files.filter(f => /x64.*setup\.exe\.sig$/i.test(f));
  const mac = files.filter(f => /\.app\.tar\.gz\.sig$/i.test(f));
  if (windows.length !== 1 || mac.length !== 1) throw new Error('Expected one Windows x64 and one universal macOS signature');
  const platform = async sig => {
    const file = sig.slice(0, -4);
    if (!files.includes(file)) throw new Error('Missing update bundle: ' + file);
    const signature = (await readFile(join(dir, sig), 'utf8')).trim();
    if (!signature) throw new Error('Empty signature: ' + sig);
    return { signature, url: 'https://github.com/' + repository + '/releases/download/' + tag + '/' + encodeURIComponent(file) };
  };
  const win = await platform(windows[0]);
  const apple = await platform(mac[0]);
  return { version: tag.slice(1), notes, platforms: {
    'windows-x86_64': win, 'darwin-aarch64': apple, 'darwin-x86_64': apple
  } };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [dir, tag, repository, output] = process.argv.slice(2);
  if (!dir || !tag || !repository || !output) throw new Error('Usage: make-updater-manifest.mjs DIR TAG OWNER/REPO OUTPUT');
  await writeFile(output, JSON.stringify(await makeManifest(dir, tag, repository), null, 2) + '\n');
}
