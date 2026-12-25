#!/usr/bin/env node
/**
 * Migrate an MDE v4/v5 `.mde.json` project into unified MDE v6 format (`scene.content`).
 * Usage:
 *   node --experimental-strip-types scripts/mde-migrate.mjs --in <v5.mde.json> --out <v6.mde.json>
 */
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { migrateV5ToV6 } from '../packages/artistique/src/mde-v6.ts';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const inPath = arg('in');
  const outPath = arg('out', inPath);
  if (!inPath) {
    console.error('Usage: node --experimental-strip-types scripts/mde-migrate.mjs --in <v5.mde.json> --out <v6.mde.json>');
    process.exit(2);
  }
  const raw = JSON.parse(fs.readFileSync(path.resolve(inPath), 'utf8'));
  const migrated = migrateV5ToV6(raw);
  const resolvedOut = path.resolve(outPath);
  fs.mkdirSync(path.dirname(resolvedOut), { recursive: true });
  fs.writeFileSync(resolvedOut, JSON.stringify(migrated, null, 2), 'utf8');
  console.log(
    JSON.stringify({
      ok: true,
      inPath: path.resolve(inPath),
      outPath: resolvedOut,
      schema: migrated.$schema,
      sceneCount: migrated.scenes.length,
    }),
  );
}
