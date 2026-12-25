#!/usr/bin/env node
/**
 * Merges modular chapter JSON files (`ch01.json`, `ch02.json`, ...) into a single `.mde.json`
 * and runs the strict blocking validator automatically.
 */
import fs from 'node:fs';
import path from 'node:path';
import { validateMdeStrict } from '../packages/artistique/src/validate.ts';

function arg(name) {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 ? process.argv[idx + 1] : undefined;
}

const dir = arg('dir');
const out = arg('out');
const title = arg('title') || 'Motion Studio Production';
const theme = arg('theme') || 'light-editorial';
const syncMode = arg('sync-mode') || 'fixed';
const importsFrom = arg('imports-from');
const fontDisplay = arg('font-display') || (theme === 'mapper-editorial' ? 'Bricolage Grotesque' : 'Plus Jakarta Sans');
const fontBody = arg('font-body') || (theme === 'mapper-editorial' ? 'Plus Jakarta Sans' : 'Inter');
const fontMono = arg('font-mono') || 'JetBrains Mono';
if (!dir || !out || !fs.existsSync(dir)) {
  console.error('Usage: node --experimental-strip-types scripts/merge-chapters.mjs --dir <chapters-dir> --out <spec.mde.json> [--title "..."] [--theme mapper-editorial] [--sync-mode voice] [--imports-from file.json]');
  process.exit(2);
}

const files = fs
  .readdirSync(dir)
  .filter((f) => f.endsWith('.json'))
  .sort((a, b) => a.localeCompare(b));

const scenes = [];
for (const f of files) {
  const data = JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'));
  const list = Array.isArray(data) ? data : data.scenes || [];
  for (const s of list) scenes.push(s);
}

const imports = importsFrom && fs.existsSync(importsFrom)
  ? JSON.parse(fs.readFileSync(importsFrom, 'utf8'))
  : undefined;

const merged = {
  $schema: 'mde/v5',
  schemaVersion: '5.0.0',
  title,
  ...(imports ? { imports } : {}),
  direction: {
    format: '16:9',
    theme,
    fps: 30,
    filmGrain: 0,
    syncMode,
    captions: false,
    hideFooter: true,
    sfx: true,
    fonts: {
      display: fontDisplay,
      body: fontBody,
      mono: fontMono,
      source: 'google',
    },
  },
  scenes,
};

const report = validateMdeStrict(merged);
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, JSON.stringify(merged, null, 2), 'utf8');
console.log(JSON.stringify({ out, files, ...report }, null, 2));
if (!report.ok) {
  process.exit(1);
}
