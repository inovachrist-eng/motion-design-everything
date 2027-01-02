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

test('when the program trusts a key, a missing or foreign secret stops the release', () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'signe-'));
  const f = path.join(d, 'MotionStudio-linux-x64.json');
  const pub = path.join(d, 'cle-publique.txt');
  const script = path.join(ici, 'signe-manifeste.mjs');
  const cle = nouvelleCle();
  fs.writeFileSync(pub, `# remarque\n${cle.publique}\n`);
  const lance = (secret) => {
    fs.writeFileSync(f, liste);
    return execFileSync(process.execPath, [script, '--version', '0.8.0', '--cle-publique', pub, f], { env: { ...process.env, MDE_CLE_MISE_A_JOUR: secret }, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });
  };
  assert.throws(() => lance(''));
  assert.throws(() => lance(nouvelleCle().privee));
  assert.ok(!fs.existsSync(`${f}.sig`));
  assert.equal(lance(cle.privee).trim(), 'signe');
  assert.ok(verifie(fs.readFileSync(f), fs.readFileSync(`${f}.sig`, 'utf8'), cle.publique));
  // A file with only remarks is no key: the release goes on unsigned, as before the key existed.
  fs.writeFileSync(pub, '# pas encore de clé\n');
  fs.rmSync(`${f}.sig`);
  assert.equal(lance('').trim(), 'sans-signature');
  fs.rmSync(d, { recursive: true });
});

test('--cle-publique fails closed when its path is missing, empty, or does not exist', () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'signe-'));
  const f = path.join(d, 'MotionStudio-linux-x64.json');
  const script = path.join(ici, 'signe-manifeste.mjs');
  const env = { ...process.env, MDE_CLE_MISE_A_JOUR: '' };
  const runBad = (extraArgs) => {
    fs.writeFileSync(f, liste);
    return assert.throws(() => execFileSync(process.execPath, [script, '--version', '0.8.0', ...extraArgs], { env, stdio: 'pipe' }), (err) => {
      assert.ok(typeof err.status === 'number' && err.status !== 0);
      assert.ok(String(err.stderr).trim().length > 0);
      return true;
    });
  };
  // Missing value at end of argv
  runBad([f, '--cle-publique']);
  // Empty path
  runBad(['--cle-publique', '', f]);
  // Flag where path was expected
  runBad(['--cle-publique', '--exige', f]);
  // Non-existent file on disk
  runBad(['--cle-publique', path.join(d, 'introuvable.txt'), f]);
  // Directory instead of a file
  runBad(['--cle-publique', d, f]);
  assert.ok(!fs.existsSync(`${f}.sig`));
  fs.rmSync(d, { recursive: true });
});
