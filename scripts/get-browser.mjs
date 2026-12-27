#!/usr/bin/env node
/**
 * Fetches the browser that draws the films: one version, checked before it is used.
 *   node scripts/get-browser.mjs --to <folder>
 * Writes <folder>/chemin.txt with the path of the browser, from that folder.
 */
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { unzipSync } from 'fflate';

const VERSION = '159.0.8154.112';
const BUILDS = {
  win32: { name: 'win64', exe: 'chrome-headless-shell.exe', sha256: '7ad3b156ffc0c19e6cb6ecb2767c00b4d97496425d1792688e1a98bed58e8ccd' },
  linux: { name: 'linux64', exe: 'chrome-headless-shell', sha256: '698e182d4e1144476a76e1453057a7cd8b4a5532270ff8813942df620b02a802' },
};

const to = process.argv[process.argv.indexOf('--to') + 1];
const build = BUILDS[process.platform];
if (!process.argv.includes('--to') || !to) { console.error('Usage : get-browser.mjs --to <dossier>'); process.exit(2); }
if (!build || process.arch !== 'x64') { console.error('Pas de navigateur de rendu pour ce système : installe Google Chrome.'); process.exit(1); }

const url = `https://storage.googleapis.com/chrome-for-testing-public/${VERSION}/${build.name}/chrome-headless-shell-${build.name}.zip`;
try {
  const res = await fetch(url, { signal: AbortSignal.timeout(25 * 60_000) });
  if (!res.ok) throw new Error(`réponse ${res.status}`);
  const zip = new Uint8Array(await res.arrayBuffer());
  const found = crypto.createHash('sha256').update(zip).digest('hex');
  if (found !== build.sha256) throw new Error(`empreinte inattendue (${found}) : fichier refusé`);
  // Unpacked beside, then shown whole: a stopped download never looks finished.
  const part = path.join(to, `${VERSION}.part`);
  fs.rmSync(part, { recursive: true, force: true });
  for (const [name, bytes] of Object.entries(unzipSync(zip))) {
    const file = path.resolve(part, name);
    if (!file.startsWith(path.resolve(part) + path.sep)) throw new Error(`chemin refusé : ${name}`);
    if (name.endsWith('/')) { fs.mkdirSync(file, { recursive: true }); continue; }
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, bytes, { mode: 0o755 });
  }
  const dir = path.join(to, VERSION);
  fs.rmSync(dir, { recursive: true, force: true });
  fs.renameSync(part, dir);
  fs.writeFileSync(path.join(to, 'chemin.txt'), `${VERSION}/chrome-headless-shell-${build.name}/${build.exe}`);
  console.log(`Navigateur ${VERSION} prêt.`);
} catch (e) {
  console.error(`Le navigateur de rendu n'a pas pu être téléchargé : ${e.cause?.message ?? e.message}. Vérifie la connexion, puis réessaie depuis les Réglages.`);
  process.exit(1);
}
