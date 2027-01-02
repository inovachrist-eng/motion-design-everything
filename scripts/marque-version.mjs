#!/usr/bin/env node
/**
 * Writes the version in an installer that has already been made and tried: nothing is built again.
 *   node scripts/marque-version.mjs <MotionStudio-Installer.exe> <version>
 * The place is the one of crates/ms-colis/src/colis.rs: the 96 bytes that end with the mark start with the version, in 32 bytes.
 */
import fs from 'node:fs';
import { pathToFileURL } from 'node:url';

export function mark(file, version) {
  const text = Buffer.from(version, 'utf8');
  if (!text.length || text.length > 32) throw new Error(`version refusée : « ${version} »`);
  const f = fs.openSync(file, 'r+');
  try {
    const size = fs.fstatSync(f).size;
    const end = Buffer.alloc(Math.min(size, 65536));
    fs.readSync(f, end, 0, end.length, size - end.length);
    const at = end.lastIndexOf('MDEcolis');
    if (at < 88) throw new Error(`${file} ne contient pas de colis`);
    const place = Buffer.alloc(32);
    text.copy(place);
    fs.writeSync(f, place, 0, 32, size - end.length + at - 88);
  } finally {
    fs.closeSync(f);
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const [file, version] = process.argv.slice(2);
  if (!version) { console.error('Usage : marque-version.mjs <installeur.exe> <version>'); process.exit(2); }
  mark(file, version);
  console.log(`${file} : version ${version}`);
}
