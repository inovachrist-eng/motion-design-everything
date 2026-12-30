#!/usr/bin/env node
/**
 * One way of rendering a film against another: how long, how much memory, and whether the pictures are the same.
 *
 *   node --experimental-strip-types scripts/bench-rendu.mjs --film <film.mdsl> --cas <cas.json> [--scenes a,b] [--images 45] [--passes 3] [--out tmp/banc-rendu]
 *
 * `cas.json`: [{ "nom": "avant", "args": ["--concurrency", "1"] }, { "nom": "grain", "args": [], "sans": { "calque": "finition", "moteur": true } }]
 * The first case is the reference. `sans` takes a layer away, only from the scenes of the 3D engine when `moteur` is true.
 * The cases take turns, forwards then backwards, each time with an empty cache: what else the computer does weighs on all.
 * Refuses to start while another render runs: its numbers would be false.
 */
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadFilmSpec } from '../packages/mde-native/src/index.ts';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const arg = (name, fallback) => { const i = process.argv.indexOf(`--${name}`); return i >= 0 && process.argv[i + 1] ? process.argv[i + 1] : fallback; };
export const median = (xs) => { const s = [...xs].sort((a, b) => a - b); const m = s.length >> 1; return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2; };
/** Forwards, backwards, forwards: a computer that warms up does not favour the last one. */
export const turns = (count, passes) => Array.from({ length: passes }, (_, p) => { const o = [...Array(count).keys()]; return p % 2 ? o.reverse() : o; }).flat();

/** Another film without a layer. The scenes of the 3D engine are those whose first layer is one. */
export function without(film, { calque, moteur }) {
  return { ...film, scenes: film.scenes.map((s) => (moteur && !/^scene-(3d|hdr)$/.test(s.layers?.[0]?.use ?? '') ? s : { ...s, layers: s.layers.filter((l) => l.use !== calque) })) };
}

function otherRender() {
  if (process.platform !== 'win32') return false;
  return /\d/.test(spawnSync('powershell', ['-NoProfile', '-Command', "(Get-CimInstance Win32_Process | Where-Object { $_.Name -eq 'node.exe' -and $_.CommandLine -match 'render-artistique' }).ProcessId"], { encoding: 'utf8' }).stdout);
}

/** Pictures compared one by one. 1 is the same picture; `worst` is the least alike. */
function alike(a, b) {
  const said = spawnSync('ffmpeg', ['-hide_banner', '-i', a, '-i', b, '-lavfi', 'ssim=stats_file=-', '-f', 'null', '-'], { encoding: 'utf8', maxBuffer: 32e6 });
  const all = [...said.stdout.matchAll(/All:([\d.]+)/g)].map((m) => Number(m[1]));
  return { mean: all.reduce((n, x) => n + x, 0) / all.length, worst: Math.min(...all), pictures: all.length };
}

async function render(film, args, cache) {
  fs.rmSync(cache, { recursive: true, force: true });
  let least = os.freemem();
  const free = least;
  const child = spawn(process.execPath, ['--experimental-strip-types', '--no-warnings', path.join(ROOT, 'scripts/render-artistique.mjs'), '--spec', film, '--out', path.join(cache, 'film.mp4'), '--cache-dir', cache, '--profile', 'production', ...args], { cwd: ROOT, stdio: ['ignore', 'pipe', 'pipe'] });
  let out = '', err = '';
  child.stdout.on('data', (d) => { out += d; });
  child.stderr.on('data', (d) => { err = (err + d).slice(-1500); });
  const look = setInterval(() => { least = Math.min(least, os.freemem()); }, 500);
  const code = await new Promise((r) => child.on('close', r));
  clearInterval(look);
  if (code !== 0) throw new Error(`Le rendu a échoué : ${err}`);
  return { ...JSON.parse(out.trim().split('\n').at(-1)), memoryMb: Math.round((free - least) / 1048576), freeMb: Math.round(free / 1048576) };
}

async function main() {
  const film = path.resolve(arg('film'));
  const cases = JSON.parse(fs.readFileSync(arg('cas'), 'utf8'));
  const passes = Number(arg('passes', '3'));
  const out = path.resolve(arg('out', path.join(ROOT, 'tmp/banc-rendu')));
  const common = ['--bench-pictures', arg('images', '45'), ...(arg('scenes') ? ['--only-scenes', arg('scenes')] : [])];
  if (otherRender()) throw new Error('Un autre rendu tourne : les chiffres seraient faux.');
  fs.mkdirSync(out, { recursive: true });
  const films = cases.map((c, i) => {
    if (!c.sans) return film;
    const own = path.join(path.dirname(film), `banc-${i}.json`);
    fs.writeFileSync(own, JSON.stringify(without(loadFilmSpec(film, ROOT), c.sans)));
    return own;
  });
  const runs = cases.map(() => []);
  for (const i of turns(cases.length, passes)) {
    const said = await render(films[i], [...common, ...(cases[i].args ?? [])], path.join(out, `cache-${i}`));
    runs[i].push(said);
    console.error(`${cases[i].nom} : ${said.captureSec} s, ${said.workers} plan(s) à la fois, ${said.memoryMb} Mo`);
  }
  const report = cases.map((c, i) => {
    const s = runs[i].map((r) => r.captureSec);
    const clock = runs[i][0].clock.map(({ scene, engine, pictures }) => {
      const of = (k) => Math.round(median(runs[i].map((r) => r.clock.find((x) => x.scene === scene)[k])) / pictures);
      return { scene, engine, image: of('totalMs'), bouge: of('moveMs'), photo: of('photoMs'), encodeur: of('encoderMs'), photos: runs[i][0].clock.find((x) => x.scene === scene).photos };
    });
    return { nom: c.nom, secondes: median(s), min: Math.min(...s), max: Math.max(...s), plansALaFois: runs[i][0].workers, memoireMo: median(runs[i].map((r) => r.memoryMb)), encodeur: runs[i][0].videoEncoder, clock,
      images: i ? runs[i].at(-1).files.map(({ scene, file }) => ({ scene, ...alike(runs[0].at(-1).files.find((x) => x.scene === scene).file, file) })) : [] };
  });
  fs.writeFileSync(path.join(out, 'rapport.json'), JSON.stringify(report, null, 2));
  for (const c of report) {
    console.log(`\n${c.nom} : ${c.secondes.toFixed(1)} s (${c.min} à ${c.max}), ${(100 * (1 - c.secondes / report[0].secondes)).toFixed(0)} % de temps en moins, ${c.plansALaFois} plan(s) à la fois, ${c.memoireMo} Mo`);
    console.table(c.clock);
    if (c.images.length) console.table(c.images.map((x) => ({ scene: x.scene, ressemblance: x.mean.toFixed(5), pire: x.worst.toFixed(5), images: x.pictures })));
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main().catch((e) => { console.error(e.message); process.exit(1); });
