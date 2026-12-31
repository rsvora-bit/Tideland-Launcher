// Signs one Windows file with a publicly trusted certificate held by SSL.com eSigner. Tauri runs this for every
// file it would sign; see docs/windows-signing.md. The key never leaves the cloud HSM, only a hash is sent there.
//   node scripts/sign-windows.mjs FILE
import { execFile } from 'node:child_process';
import { copyFile, mkdir, mkdtemp, readFile, readdir, rm, stat } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

export const REQUIRED = ['ES_USERNAME', 'ES_PASSWORD', 'ES_CREDENTIAL_ID', 'ES_TOTP_SECRET'];
const MSI = Buffer.from('d0cf11e0a1b11ae1', 'hex');

/** What a file is by its content: the uninstaller reaches us under a temporary name without .exe. */
export function kindOf(bytes) {
  if (bytes.length >= 8 && bytes.subarray(0, 8).equals(MSI)) return 'msi';
  if (bytes.length < 64 || bytes.toString('latin1', 0, 2) !== 'MZ') return 'other';
  const pe = bytes.readUInt32LE(0x3c);
  if (pe + 24 > bytes.length || bytes.toString('latin1', pe, pe + 4) !== 'PE\0\0') return 'other';
  return bytes.readUInt16LE(pe + 22) & 0x2000 ? 'dll' : 'exe';
}

export function signArguments(jar, file, outDir, env) {
  const missing = REQUIRED.filter(name => !env[name]);
  if (missing.length) throw new Error('Missing signing settings: ' + missing.join(', '));
  return ['-Xmx1024M', '-jar', jar, 'sign', `-username=${env.ES_USERNAME}`, `-password=${env.ES_PASSWORD}`,
    `-credential_id=${env.ES_CREDENTIAL_ID}`, `-totp_secret=${env.ES_TOTP_SECRET}`,
    '-program_name=Tideland Launcher', `-input_file_path=${file}`, `-output_dir_path=${outDir}`];
}

/** Output of the tool without anything secret in it. */
export function redact(text, env) {
  return REQUIRED.reduce((out, name) => (env[name] ? out.replaceAll(env[name], '***') : out), text);
}

const run = (args, env) => new Promise(done => {
  const java = env.JAVA_HOME ? join(env.JAVA_HOME, 'bin', 'java') : 'java';
  const { ES_USERNAME, ES_PASSWORD, ES_CREDENTIAL_ID, ES_TOTP_SECRET, TAURI_SIGNING_PRIVATE_KEY, TAURI_SIGNING_PRIVATE_KEY_PASSWORD, ...rest } = env;
  execFile(java, args, { cwd: env.CODE_SIGN_TOOL_PATH, env: rest, timeout: 300000, maxBuffer: 1 << 24 }, (error, stdout, stderr) =>
    done({ code: error ? error.code ?? 1 : 0, text: redact(`${stdout}\n${stderr}`, env).trim() }));
});

export async function signFile(target, env = process.env, tool = run, pause = 31000) {
  const file = resolve(target), kind = kindOf(await readFile(file));
  // Plug-ins of the installer are libraries that only live while it runs. Every signature is paid for.
  if (kind === 'dll') { console.log(`Not signing the library ${file}`); return false; }
  if (kind === 'other') throw new Error(`Not a Windows program or MSI: ${file}`);
  if (!env.CODE_SIGN_TOOL_PATH) throw new Error('CODE_SIGN_TOOL_PATH is not set');
  const jars = await readdir(join(env.CODE_SIGN_TOOL_PATH, 'jar'));
  const jar = jars.find(name => /^code_sign_tool.*\.jar$/.test(name));
  if (!jar) throw new Error('CodeSignTool was not found in CODE_SIGN_TOOL_PATH');
  const work = await mkdtemp(join(tmpdir(), 'tideland-sign-'));
  try {
    const input = join(work, `file.${kind}`), outDir = join(work, 'out'), output = join(outDir, `file.${kind}`);
    await mkdir(outDir);
    await copyFile(file, input);
    const args = signArguments(join(env.CODE_SIGN_TOOL_PATH, 'jar', jar), input, outDir, env);
    for (let attempt = 1; ; attempt++) {
      const result = await tool(args, env);
      const made = (await stat(output).catch(() => null))?.size ?? 0;
      // The tool may end with 0 after an error, so the signed file is what counts. It is longer by the signature.
      if (result.code === 0 && made > (await stat(input)).size) break;
      console.error(redact(result.text, env));
      // A one-time code is good once; the next one comes within 30 seconds.
      if (attempt < 3 && /otp/i.test(result.text)) { await new Promise(next => setTimeout(next, pause)); continue; }
      throw new Error(`Signing failed: ${file}`);
    }
    await copyFile(output, file);
    console.log(`Signed ${file}`);
    return true;
  } finally {
    await rm(work, { recursive: true, force: true });
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  if (!process.argv[2]) { console.error('Usage: sign-windows.mjs FILE'); process.exit(1); }
  await signFile(process.argv[2]).catch(error => { console.error(redact(error.message, process.env)); process.exit(1); });
}
