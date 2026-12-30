import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { aUneCle, nouvelleCle } from './cle-mise-a-jour.mjs';
import { avecVersion, signe, verifie } from './signe-manifeste.mjs';

const ici = path.dirname(fileURLToPath(import.meta.url));
const liste = JSON.stringify({ format: 1, version: '', plateforme: 'linux-x64', paquet: 'MotionStudio-linux-x64.pack', taille_paquet: 3, fichiers: [] });

test('a list gets its version, then a signature that its key checks and another key refuses', () => {
  const cle = nouvelleCle();
  const octets = avecVersion(liste, '0.8.0');
  assert.equal(JSON.parse(octets).version, '0.8.0');
  const s = signe(octets, cle.privee);
  assert.equal(Buffer.from(s, 'base64').length, 64);
  assert.ok(verifie(octets, s, cle.publique));
  assert.ok(!verifie(Buffer.from(octets.toString().replace('0.8.0', '0.8.1')), s, cle.publique));
  assert.ok(!verifie(octets, s, nouvelleCle().publique));
});

test('only a version and a list of Motion Studio are accepted', () => {
  assert.throws(() => avecVersion(liste, 'essai-12'));
  assert.throws(() => avecVersion('{"a":1}', '0.8.0'));
  assert.ok(aUneCle('# remarque\nAAAA\n'));
  assert.ok(!aUneCle('# remarque\n\n'));
});

test('without the key the lists get their version and no signature; --exige refuses', () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'signe-'));
  const f = path.join(d, 'MotionStudio-linux-x64.json');
  fs.writeFileSync(f, liste);
  const env = { ...process.env, MDE_CLE_MISE_A_JOUR: '' };
  const dit = execFileSync(process.execPath, [path.join(ici, 'signe-manifeste.mjs'), '--version', '0.8.0', f], { env, encoding: 'utf8' });
  assert.equal(dit.trim(), 'sans-signature');
  assert.ok(!fs.existsSync(`${f}.sig`));
  assert.throws(() => execFileSync(process.execPath, [path.join(ici, 'signe-manifeste.mjs'), '--version', '0.8.0', '--exige', f], { env, stdio: 'ignore' }));
  const cle = nouvelleCle();
  execFileSync(process.execPath, [path.join(ici, 'signe-manifeste.mjs'), '--version', '0.8.0', f], { env: { ...env, MDE_CLE_MISE_A_JOUR: cle.privee } });
  assert.ok(verifie(fs.readFileSync(f), fs.readFileSync(`${f}.sig`, 'utf8'), cle.publique));
  fs.rmSync(d, { recursive: true });
});
