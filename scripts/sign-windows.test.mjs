import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { kindOf, redact, signArguments, signFile } from './sign-windows.mjs';

const pe = flags => { const b = Buffer.alloc(256); b.write('MZ'); b.writeUInt32LE(128, 0x3c); b.write('PE\0\0', 128, 'latin1'); b.writeUInt16LE(flags, 150); return b; };
const secrets = { ES_USERNAME: 'user-a', ES_PASSWORD: 'pass-b', ES_CREDENTIAL_ID: 'cred-c', ES_TOTP_SECRET: 'totp-d' };
const inTool = async body => {
  const dir = await mkdtemp(join(tmpdir(), 'sign-test-'));
  try {
    await mkdir(join(dir, 'jar')); await writeFile(join(dir, 'jar', 'code_sign_tool-9.jar'), '');
    await body(dir, { ...secrets, CODE_SIGN_TOOL_PATH: dir });
  } finally { await rm(dir, { recursive: true, force: true }); }
};
const value = (args, name) => args.find(a => a.startsWith(`-${name}=`)).slice(name.length + 2);
const signer = async args => {
  const input = value(args, 'input_file_path');
  await writeFile(join(value(args, 'output_dir_path'), input.split(/[\\/]/).pop()), Buffer.concat([await readFile(input), Buffer.from('SIGNATURE')]));
  return { code: 0, text: 'Code signed successfully' };
};

test('a file is told by its content, not by its name', () => {
  assert.equal(kindOf(pe(0x22)), 'exe');
  assert.equal(kindOf(pe(0x2022)), 'dll');
  assert.equal(kindOf(Buffer.from('d0cf11e0a1b11ae100', 'hex')), 'msi');
  assert.equal(kindOf(Buffer.from('MZ')), 'other');
  assert.equal(kindOf(Buffer.from('hello')), 'other');
});

test('every missing setting is named, and none is put into the message', () => {
  assert.throws(() => signArguments('j', 'f', 'o', { ES_USERNAME: 'user-a' }), error =>
    /ES_PASSWORD, ES_CREDENTIAL_ID, ES_TOTP_SECRET/.test(error.message) && !error.message.includes('user-a'));
  assert.equal(redact('user-a pass-b cred-c totp-d', secrets), '*** *** *** ***');
});

test('signs a program under a temporary name and leaves libraries alone', () => inTool(async (dir, env) => {
  const program = join(dir, 'nst1.tmp'), library = join(dir, 'plugin.dll');
  await writeFile(program, pe(0x22)); await writeFile(library, pe(0x2022));
  assert.equal(await signFile(program, env, signer), true);
  assert.ok((await readFile(program)).toString().endsWith('SIGNATURE'));
  assert.equal(await signFile(library, env, () => assert.fail('a library was sent')), false);
}));

test('a tool that ends well without a signed file is a failure and the file stays as it was', () => inTool(async (dir, env) => {
  const program = join(dir, 'a.exe'); await writeFile(program, pe(0x22));
  let calls = 0;
  await assert.rejects(signFile(program, env, async () => { calls++; return { code: 0, text: 'Error: no such credential' }; }), /Signing failed/);
  assert.equal(calls, 1);
  assert.deepEqual(await readFile(program), pe(0x22));
}));

test('a used one-time code is tried again, three times at most', () => inTool(async (dir, env) => {
  const program = join(dir, 'a.exe'); await writeFile(program, pe(0x22));
  let calls = 0;
  assert.equal(await signFile(program, env, args => (++calls < 3 ? { code: 0, text: 'Error: invalid otp' } : signer(args)), 1), true);
  assert.equal(calls, 3);
  calls = 0;
  await assert.rejects(signFile(program, env, async () => { calls++; return { code: 1, text: 'invalid otp' }; }, 1), /Signing failed/);
  assert.equal(calls, 3);
}));
