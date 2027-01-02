#!/usr/bin/env node
/**
 * Writes the version in the lists of files made by the pipeline, then signs them with the owner's key.
 *   node scripts/signe-manifeste.mjs --version <x.y.z> [--exige] [--cle-publique <fichier>] <MotionStudio-*.json>…
 * The key comes from MDE_CLE_MISE_A_JOUR (crates/ms-maj and scripts/cle-mise-a-jour.mjs). Without it the lists
 * get their version and no signature: the program will show the page of the release instead of installing.
 * --exige: no key is an error. Prints "signe" or "sans-signature".
 * --cle-publique: the public key the program trusts (crates/ms-maj/cle-publique.txt). When it holds a key, signing is
 *   required, and each signature is checked against it: a secret that is missing or is not the pair of that key stops
 *   the release instead of publishing lists the program would refuse.
 */
import crypto from 'node:crypto';
import fs from 'node:fs';
import { pathToFileURL } from 'node:url';
import { aUneCle } from './cle-mise-a-jour.mjs';

/** The list with its version, as the bytes that are signed and published. */
export function avecVersion(texte, version) {
  if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version)) throw new Error(`version refusée : « ${version} »`);
  const m = JSON.parse(texte);
  if (m.format !== 1 || !Array.isArray(m.fichiers)) throw new Error('ce fichier n’est pas une liste de Motion Studio');
  m.version = version;
  return Buffer.from(`${JSON.stringify(m, null, 2)}\n`);
}

/** 64 bytes in base64, over the exact bytes. `cle`: PKCS#8 in base64, as cle-mise-a-jour.mjs writes it. */
export function signe(octets, cle) {
  const privee = crypto.createPrivateKey({ key: Buffer.from(cle.trim(), 'base64'), format: 'der', type: 'pkcs8' });
  return crypto.sign(null, octets, privee).toString('base64');
}

export function verifie(octets, signature, publique) {
  const der = Buffer.concat([Buffer.from('302a300506032b6570032100', 'hex'), Buffer.from(publique.trim(), 'base64')]);
  const cle = crypto.createPublicKey({ key: der, format: 'der', type: 'spki' });
  return crypto.verify(null, octets, cle, Buffer.from(signature.trim(), 'base64'));
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const args = process.argv.slice(2);
  const i = args.indexOf('--version');
  const version = i >= 0 ? args[i + 1] : undefined;
  const k = args.indexOf('--cle-publique');
  const fichierPublic = k >= 0 ? args[k + 1] : undefined;
  const fichiers = args.filter((a, j) => a.endsWith('.json') && j !== i + 1 && (k < 0 || j !== k + 1));
  if (!version || !fichiers.length) {
    console.error('Usage : signe-manifeste.mjs --version <x.y.z> [--exige] [--cle-publique <fichier>] <MotionStudio-*.json>…');
    process.exit(2);
  }
  if (k >= 0) {
    if (!fichierPublic || !fichierPublic.trim() || fichierPublic.startsWith('-')) {
      console.error('--cle-publique attend un chemin de fichier de clé publique.');
      process.exit(2);
    }
    if (!fs.existsSync(fichierPublic) || !fs.statSync(fichierPublic).isFile()) {
      console.error(`Fichier --cle-publique introuvable : ${fichierPublic}`);
      process.exit(1);
    }
  }
  const cle = process.env.MDE_CLE_MISE_A_JOUR?.trim();
  const texte = fichierPublic ? fs.readFileSync(fichierPublic, 'utf8') : '';
  const publique = aUneCle(texte) ? texte.split(/\r?\n/).map((l) => l.trim()).find((l) => l && !l.startsWith('#')) : undefined;
  if (!cle && (args.includes('--exige') || publique)) {
    console.error(publique
      ? `MDE_CLE_MISE_A_JOUR manque alors que ${fichierPublic} contient une clé : le programme refuserait ces listes.`
      : 'MDE_CLE_MISE_A_JOUR manque : les listes ne sont pas signées.');
    process.exit(1);
  }
  for (const f of fichiers) {
    const octets = avecVersion(fs.readFileSync(f, 'utf8'), version);
    fs.writeFileSync(f, octets);
    if (!cle) continue;
    const s = signe(octets, cle);
    if (publique && !verifie(octets, s, publique)) {
      console.error(`MDE_CLE_MISE_A_JOUR n’est pas la clé de ${fichierPublic} : le programme refuserait ${f}.`);
      process.exit(1);
    }
    fs.writeFileSync(`${f}.sig`, `${s}\n`);
  }
  console.log(cle ? 'signe' : 'sans-signature');
}
