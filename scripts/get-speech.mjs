#!/usr/bin/env node
/**
 * Fetches what hears the words of a voice, on this computer: whisper.cpp and its model, checked before use.
 *   node scripts/get-speech.mjs --to <folder> [--modele petit|moyen]
 * Writes <folder>/chemin.json. Nothing is sent anywhere: the voice stays here.
 */
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { unzipSync } from 'fflate';

const VERSION = 'b5907';
const PROGRAMS = {
  win32: { file: 'whisper-bin-x64.zip', exe: 'whisper-cli.exe', size: 9_168_428, sha256: 'ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b' },
  linux: { file: 'whisper-bin-ubuntu-x64.tar.gz', exe: 'whisper-cli', size: 10_413_708, sha256: 'a6199027fe5b4239c84171d2bca4c0ff44ec86a515494d5a39b237b212d429bd' },
};
export const MODELS = {
  petit: { file: 'ggml-base-q5_1.bin', size: 59_707_625, sha256: '422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898' },
  moyen: { file: 'ggml-small-q5_1.bin', size: 190_085_487, sha256: 'ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb' },
};

const arg = (name) => { const i = process.argv.indexOf(`--${name}`); return i > 0 ? process.argv[i + 1] : undefined; };
const to = arg('to');
const model = MODELS[arg('modele') ?? 'moyen'];
const program = PROGRAMS[process.platform];
if (!to || !model) { console.error('Usage: get-speech.mjs --to <folder> [--modele petit|moyen]'); process.exit(2); }
if (!program || process.arch !== 'x64') { console.error('No listening program is ready for this system.'); process.exit(1); }

async function fetchChecked(url, { sha256 }) {
  const res = await fetch(url, { signal: AbortSignal.timeout(40 * 60_000) });
  if (!res.ok) throw new Error(`answer ${res.status}`);
  const bytes = new Uint8Array(await res.arrayBuffer());
  const found = crypto.createHash('sha256').update(bytes).digest('hex');
  if (found !== sha256) throw new Error(`unexpected fingerprint (${found}): file refused`);
  return bytes;
}
const find = (dir, name) => { for (const e of fs.readdirSync(dir, { withFileTypes: true })) { const p = path.join(dir, e.name); if (e.isDirectory()) { const f = find(p, name); if (f) return f; } else if (e.name === name) return p; } return undefined; };

try {
  const dir = path.join(path.resolve(to), VERSION);
  if (!fs.existsSync(dir)) {
    const bytes = await fetchChecked(`https://github.com/ggml-org/whisper.cpp/releases/download/${VERSION}/${program.file}`, program);
    const part = `${dir}.part`;
    fs.rmSync(part, { recursive: true, force: true });
    fs.mkdirSync(part, { recursive: true });
    if (program.file.endsWith('.zip')) {
      for (const [name, data] of Object.entries(unzipSync(bytes))) {
        const file = path.resolve(part, name);
        if (!file.startsWith(path.resolve(part) + path.sep)) throw new Error(`path refused: ${name}`);
        if (name.endsWith('/')) { fs.mkdirSync(file, { recursive: true }); continue; }
        fs.mkdirSync(path.dirname(file), { recursive: true });
        fs.writeFileSync(file, data, { mode: 0o755 });
      }
    } else {
      const packed = path.join(part, 'programme.tar.gz');
      fs.writeFileSync(packed, bytes);
      execFileSync('tar', ['-xzf', packed, '-C', part]);
      fs.rmSync(packed);
    }
    fs.renameSync(part, dir);
  }
  const exe = find(dir, program.exe);
  if (!exe) throw new Error(`${program.exe} is missing from the package`);
  const kept = path.join(path.resolve(to), model.file);
  if (!fs.existsSync(kept)) { const bytes = await fetchChecked(`https://huggingface.co/ggerganov/whisper.cpp/resolve/main/${model.file}`, model); fs.writeFileSync(`${kept}.part`, bytes); fs.renameSync(`${kept}.part`, kept); }
  fs.writeFileSync(path.join(path.resolve(to), 'chemin.json'), JSON.stringify({ programme: path.relative(path.resolve(to), exe).replaceAll('\\', '/'), modele: model.file }));
  console.log('Listening to words is ready.');
} catch (e) { console.error(`The listening program could not be installed: ${e.cause?.message ?? e.message}.`); process.exit(1); }
