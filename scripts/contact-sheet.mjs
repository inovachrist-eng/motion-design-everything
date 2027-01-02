#!/usr/bin/env node
/**
 * Build a visual contact sheet PNG from scene preview PNGs using pure FFmpeg (zero Python deps).
 * Usage:
 *   node scripts/contact-sheet.mjs --dir <preview-dir> --out <contact-sheet.png> [--cols 4]
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

export function buildContactSheet({ dir, out, cols = 4, tileWidth = 480, tileHeight = 270 }) {
  const resolvedDir = path.resolve(dir);
  const resolvedOut = path.resolve(out);
  if (!fs.existsSync(resolvedDir)) {
    throw new Error(`Preview directory not found: ${resolvedDir}`);
  }
  const files = fs
    .readdirSync(resolvedDir)
    .filter((f) => /\.png$/i.test(f) && !f.toLowerCase().includes('contact-sheet'))
    .sort()
    .map((f) => path.join(resolvedDir, f));

  if (files.length === 0) {
    throw new Error(`No PNG previews found in: ${resolvedDir}`);
  }

  const safeCols = Math.max(1, Math.min(files.length, Math.floor(cols)));
  const rows = Math.ceil(files.length / safeCols);
  fs.mkdirSync(path.dirname(resolvedOut), { recursive: true });

  const inputs = [];
  const scaleLabels = [];
  files.forEach((file, i) => {
    inputs.push('-i', file);
    scaleLabels.push(`[${i}:v]scale=${tileWidth}:${tileHeight}:force_original_aspect_ratio=decrease,pad=${tileWidth}:${tileHeight}:(ow-iw)/2:(oh-ih)/2:color=#111113,setsar=1[t${i}]`);
  });

  const gridCount = rows * safeCols;
  const xstackInputs = [];
  const layoutParts = [];
  for (let i = 0; i < gridCount; i++) {
    const r = Math.floor(i / safeCols);
    const c = i % safeCols;
    const x = c === 0 ? '0' : `${c * tileWidth}`;
    const y = r === 0 ? '0' : `${r * tileHeight}`;
    if (i < files.length) {
      xstackInputs.push(`[t${i}]`);
      layoutParts.push(`${x}_${y}`);
    } else {
      // Pad empty trailing slots cleanly with dark tile
      const padLabel = `pad${i}`;
      scaleLabels.push(`color=c=#111113:s=${tileWidth}x${tileHeight}:d=1[${padLabel}]`);
      xstackInputs.push(`[${padLabel}]`);
      layoutParts.push(`${x}_${y}`);
    }
  }

  const filter =
    files.length === 1
      ? `[0:v]scale=${tileWidth}:${tileHeight}:force_original_aspect_ratio=decrease,pad=${tileWidth}:${tileHeight}:(ow-iw)/2:(oh-ih)/2:color=#111113[out]`
      : `${scaleLabels.join(';')};${xstackInputs.join('')}xstack=inputs=${gridCount}:layout=${layoutParts.join('|')}[out]`;

  const res = spawnSync(
    'ffmpeg',
    ['-y', ...inputs, '-filter_complex', filter, '-map', '[out]', '-frames:v', '1', resolvedOut],
    { encoding: 'utf8' },
  );
  if (res.status !== 0 || !fs.existsSync(resolvedOut)) {
    throw new Error(`FFmpeg contact-sheet failed: ${(res.stderr || res.stdout).slice(-600)}`);
  }

  return {
    ok: true,
    outPath: resolvedOut,
    sceneCount: files.length,
    cols: safeCols,
    rows,
    width: safeCols * tileWidth,
    height: rows * tileHeight,
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const dir = arg('dir');
  const out = arg('out');
  const cols = Number(arg('cols', '4'));
  if (!dir || !out) {
    console.error('Usage: node scripts/contact-sheet.mjs --dir <preview-dir> --out <contact-sheet.png> [--cols 4]');
    process.exit(2);
  }
  const result = buildContactSheet({ dir, out, cols });
  console.log(JSON.stringify(result));
}
