#!/usr/bin/env node
/**
 * Makes the key that signs the updates of Motion Studio. To run once, on the owner's computer.
 *   node scripts/cle-mise-a-jour.mjs [--remplace] [--publique <fichier>] [--privee <fichier>]
 * The public half goes in crates/ms-maj/cle-publique.txt: it is committed, and built into the program.
 * The private half goes in a file of the person's own folder, outside the repository, and then in the secret
 * MDE_CLE_MISE_A_JOUR of the repository. Whoever has it can make the program of every user install anything.
 */
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const repo = fileURLToPath(new URL('..', import.meta.url));

/** The public key as the program reads it: 32 bytes in base64. The private one: PKCS#8 in base64. */
export function nouvelleCle() {
  const { publicKey, privateKey } = crypto.generateKeyPairSync('ed25519');
  const publique = Buffer.from(publicKey.export({ format: 'jwk' }).x, 'base64url').toString('base64');
  const privee = privateKey.export({ format: 'der', type: 'pkcs8' }).toString('base64');
  return { publique, privee };
}

/** True when the file already holds a key: a line that is not a remark. */
export function aUneCle(texte) {
  return texte.split(/\r?\n/).some((l) => l.trim() && !l.trim().startsWith('#'));
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const value = (n) => { const i = process.argv.indexOf(`--${n}`); return i > 0 ? process.argv[i + 1] : undefined; };
  const publique = value('publique') ?? path.join(repo, 'crates/ms-maj/cle-publique.txt');
  const privee = value('privee') ?? path.join(os.homedir(), '.motion-studio', 'cle-mise-a-jour.txt');
  const avant = fs.existsSync(publique) ? fs.readFileSync(publique, 'utf8') : '';
  if (aUneCle(avant) && !process.argv.includes('--remplace')) {
    console.error(`${publique} contient déjà une clé. Une nouvelle clé rend les mises à jour signées avec l'ancienne refusées par les programmes qui ont la nouvelle : ajoute --remplace si c'est voulu.`);
    process.exit(1);
  }
  if (fs.existsSync(privee) && !process.argv.includes('--remplace')) {
    console.error(`${privee} existe déjà : rien n'a été écrit. Ajoute --remplace si c'est voulu.`);
    process.exit(1);
  }
  const cle = nouvelleCle();
  fs.mkdirSync(path.dirname(privee), { recursive: true });
  fs.writeFileSync(privee, `${cle.privee}\n`, { mode: 0o600 });
  const remarques = avant.split(/\r?\n/).filter((l) => l.trim().startsWith('#')).join('\n');
  fs.writeFileSync(publique, `${remarques ? `${remarques}\n` : ''}${cle.publique}\n`);
  console.log(`Clé publique écrite dans ${publique} : à committer.
Clé privée écrite dans ${privee}. Garde une copie de ce fichier en lieu sûr, hors du dépôt.

Mets-la ensuite dans le secret du dépôt, au choix :
  gh secret set MDE_CLE_MISE_A_JOUR --repo inovachrist-eng/motion-design-everything < "${privee}"
  ou GitHub > Settings > Secrets and variables > Actions > New repository secret, nom MDE_CLE_MISE_A_JOUR, avec le contenu du fichier.`);
}
