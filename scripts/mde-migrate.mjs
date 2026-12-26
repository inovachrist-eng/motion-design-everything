#!/usr/bin/env node
/**
 * Migrate an MDE v2..v6 `.mde.json` project into unified MDE v7 (`7.0.0`) or MDE v6 format.
 * Usage:
 *   node --experimental-strip-types scripts/mde-migrate.mjs --in <old.mde.json> --out <new.mde.json> [--to v7|v6] [--vision <vision.mde.json>] [--vision-out <vision-v7.mde.json>]
 */
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { migrateV5ToV6 } from '../packages/artistique/src/mde-v6.ts';
import { migrateToV7 } from '../packages/artistique/src/migrator.ts';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const inPath = arg('in');
  const outPath = arg('out', inPath);
  const target = arg('to', 'v7');
  const visionPath = arg('vision');
  const visionOutPath = arg('vision-out', visionPath);

  if (!inPath) {
    console.error('Usage: node --experimental-strip-types scripts/mde-migrate.mjs --in <old.mde.json> --out <new.mde.json> [--to v7|v6]');
    process.exit(2);
  }

  const raw = JSON.parse(fs.readFileSync(path.resolve(inPath), 'utf8'));
  const resolvedOut = path.resolve(outPath);
  fs.mkdirSync(path.dirname(resolvedOut), { recursive: true });

  if (target === 'v6') {
    const migrated = migrateV5ToV6(raw);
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
  } else {
    const vision =
      visionPath && fs.existsSync(path.resolve(visionPath))
        ? JSON.parse(fs.readFileSync(path.resolve(visionPath), 'utf8'))
        : undefined;
    const res = migrateToV7(raw, { vision });
    fs.writeFileSync(resolvedOut, JSON.stringify(res.spec, null, 2), 'utf8');
    if (res.vision && visionOutPath) {
      fs.writeFileSync(path.resolve(visionOutPath), JSON.stringify(res.vision, null, 2), 'utf8');
    }
    console.log(
      JSON.stringify({
        ok: true,
        inPath: path.resolve(inPath),
        outPath: resolvedOut,
        schema: res.spec.$schema,
        schemaVersion: res.spec.schemaVersion,
        migratedCount: Object.keys(res.idToKey).length,
        changes: res.changes,
      }),
    );
  }
}
