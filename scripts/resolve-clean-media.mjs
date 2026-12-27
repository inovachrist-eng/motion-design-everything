#!/usr/bin/env node
/**
 * Finds and downloads one free picture per need of a film, from a list. Same code and same licence rules as download_media.
 *   node scripts/resolve-clean-media.mjs --out-dir <dir> (--queries-file <q.json> | --queries-json <json>) [--min-width 1000]
 *   list: [{ "id": "rue", "filename": "rue", "queries": ["empty street tokyo"] }]
 * The first landscape result is taken: look at each picture, then complete its .media.json card.
 */
import fs from 'node:fs';
import path from 'node:path';
import { downloadMedia, searchMedia } from '../packages/mde-web/src/media.ts';

const arg = (name) => { const i = process.argv.indexOf(`--${name}`); return i >= 0 ? process.argv[i + 1] : undefined; };
const [outDir, file, json] = [arg('out-dir'), arg('queries-file'), arg('queries-json')];
if (!outDir || !(file || json)) {
  console.error('Usage: node scripts/resolve-clean-media.mjs --out-dir <dir> (--queries-file <q.json> | --queries-json <json>)');
  process.exit(2);
}
const items = [];
const missing = [];
for (const need of JSON.parse(file ? fs.readFileSync(file, 'utf8') : json)) {
  let why = 'no free picture found';
  let got;
  for (const query of need.queries ?? [need.query]) {
    const found = await searchMedia(query, { minWidth: Number(arg('min-width') ?? 1000) });
    if (found.problems.length) why = found.problems.join(' ; ');
    const pick = found.items.find((m) => !m.width || (m.width / m.height >= 1.15 && m.width / m.height <= 2.35));
    if (!pick) continue;
    try { got = await downloadMedia(pick.id, { outDir, name: path.parse(need.filename ?? need.id).name }); break; } catch (e) { why = e.message; }
  }
  if (got) items.push({ id: need.id, ...got }); else missing.push({ id: need.id, why });
}
fs.mkdirSync(outDir, { recursive: true });
fs.writeFileSync(arg('manifest') ?? path.join(outDir, 'assets-manifest.json'), JSON.stringify({ schema: 'mde/assets-manifest/2', items, missing }, null, 2));
console.log(JSON.stringify({ ok: missing.length === 0, count: items.length, items, missing }));
if (missing.length) process.exitCode = 1;
