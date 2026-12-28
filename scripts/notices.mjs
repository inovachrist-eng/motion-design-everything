#!/usr/bin/env node
/**
 * Gathers the licence of every library inside the program: Rust crates, portal libraries and fonts.
 * The engine's libraries keep their own files in moteur/node_modules.
 *   node scripts/notices.mjs --out <file>
 * Fails when a library gives neither a text nor a licence we know: nothing goes out unnamed.
 */
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const repo = fileURLToPath(new URL('..', import.meta.url));
const FILE = /^(licen[cs]e|copying|copyright|notice|unlicense)([-._].*)?$/i;
const MIT = 'Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.\n\nTHE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.';

/** The texts a library ships, or the standard one when it only names its licence. */
export function textsOf(lib) {
  const texts = fs.readdirSync(lib.dir, { withFileTypes: true }).filter((e) => e.isFile() && FILE.test(e.name)).map((e) => fs.readFileSync(path.join(lib.dir, e.name), 'utf8').replace(/\r\n/g, '\n').trim()).filter(Boolean);
  if (texts.length) return texts;
  if (/\bMIT\b/.test(lib.license ?? '')) return [`Copyright (c) ${lib.authors || `the ${lib.name} authors`}\n\n${MIT}`];
  if (/\bApache-2\.0\b/.test(lib.license ?? '')) return [`Copyright ${lib.authors || `the ${lib.name} authors`}\n\nLicensed under the Apache License, Version 2.0: see LICENSE.txt beside the program.`];
  // GSAP ships no licence file: the head of its code names the owner and the terms, free of charge, commercial use included.
  if (lib.name === 'gsap') return [/\/\*![\s\S]*?\*\//.exec(fs.readFileSync(path.join(lib.dir, 'gsap-core.js'), 'utf8'))[0].replace(/^\/\*!\s*|\s*\*\/$|^ ?\* ?/gm, '').trim()];
  throw new Error(`${lib.name} ${lib.version} : aucun texte de licence (${lib.license ?? 'licence inconnue'})`);
}

function crates() {
  const host = /host: (\S+)/.exec(execFileSync('rustc', ['-vV'], { encoding: 'utf8' }))[1];
  const meta = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--filter-platform', host], { cwd: repo, encoding: 'utf8', maxBuffer: 1e9 }));
  const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
  const packages = new Map(meta.packages.map((p) => [p.id, p]));
  const seen = new Set();
  const visit = (id) => {
    if (seen.has(id)) return;
    seen.add(id);
    // Tests and build tools do not go into the program.
    for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) visit(d.pkg);
  };
  for (const own of ['ms-runtime', 'ms-scene']) visit(meta.packages.find((p) => p.name === own).id);
  return [...seen].map((id) => packages.get(id)).filter((p) => p.source).map((p) => ({ name: p.name, version: p.version, license: p.license, authors: p.authors.join(', '), url: p.repository, dir: path.dirname(p.manifest_path) }));
}

function portal() {
  const lock = JSON.parse(fs.readFileSync(path.join(repo, 'package-lock.json'), 'utf8')).packages;
  const found = new Map();
  const visit = (name, from) => {
    // The nearest copy, as Node looks for it.
    for (let at = from; ; at = at.includes('/node_modules/') ? at.slice(0, at.lastIndexOf('/node_modules/')) : '') {
      const key = `${at ? `${at}/` : ''}node_modules/${name}`;
      if (lock[key]) {
        if (found.has(key) || lock[key].link) return;
        const dir = path.join(repo, key);
        if (!fs.existsSync(dir)) return; // for another system
        const own = JSON.parse(fs.readFileSync(path.join(dir, 'package.json'), 'utf8'));
        found.set(key, { name, version: own.version, license: own.license, authors: typeof own.author === 'string' ? own.author : own.author?.name, url: own.homepage, dir });
        for (const d of Object.keys(lock[key].dependencies ?? {})) visit(d, key);
        return;
      }
      if (!at) return;
    }
  };
  for (const name of Object.keys(lock.portail.dependencies)) visit(name, 'portail');
  return [...found.values()];
}

export function notices() {
  const groups = new Map();
  const libs = [...crates(), ...portal()].sort((a, b) => a.name.localeCompare(b.name));
  for (const lib of libs) for (const text of textsOf(lib)) groups.set(text, [...(groups.get(text) ?? []), lib]);
  const line = '='.repeat(78);
  const list = [...groups].map(([text, of]) => `${line}\n${of.map((l) => `${l.name} ${l.version}${l.license ? ` (${l.license})` : ''}${l.url ? ` ${l.url}` : ''}`).join('\n')}\n${line}\n\n${text}\n`);
  return { count: libs.length, text: `Motion Studio contient ces bibliothèques et ces polices. Chacune garde sa licence.\n\n${list.join('\n')}` };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const out = process.argv[process.argv.indexOf('--out') + 1];
  if (!process.argv.includes('--out') || !out) { console.error('Usage : notices.mjs --out <fichier>'); process.exit(2); }
  const { count, text } = notices();
  fs.writeFileSync(out, text);
  console.log(`${count} bibliothèques nommées, ${Math.round(text.length / 1000)} ko.`);
}
