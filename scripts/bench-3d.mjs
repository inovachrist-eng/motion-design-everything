#!/usr/bin/env node
/**
 * A against B on the same 3D and 2.5D scenes: how long, how heavy, and how alike the pictures are.
 *
 *   node --experimental-strip-types scripts/bench-3d.mjs [--a reference] [--b allege] [--scenes temple,mer | --tout]
 *        [--images 4] [--passes 2] [--out tmp/banc-3d] [--strict]
 *
 * A side is a file of `benchmarks/moteur-3d/variantes/`, that file as it was (`allege@origin/main`),
 * or drawn through another driver of the graphics card (`allege:gl`, `allege:vulkan`).
 * `moteur` is the program of `crates/ms-scene` (cargo build --release -p ms-scene): a picture is then drawn, turned into
 * video colours and handed over, which is what a film asks of it.
 * The sides take turns (A B B A), each in its own browser: what else the computer does weighs on both.
 * Writes rapport.json, rapport.md, rapport.html and the pictures. Exit code 1 when a picture is empty or a side fails;
 * with --strict, also when B is slower or looks different.
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { performance } from 'node:perf_hooks';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';
import { chromium } from 'playwright-core';
import { Engine3d } from '../packages/artistique/src/moteur-3d.ts';
import { drawingFlags, findChrome } from '../packages/mde-stage/src/node/chrome.ts';
import { ssim } from '../packages/mde-stage/src/node/compare.ts';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const HOME = 'benchmarks/moteur-3d';
/** What a side is made of: taken together from an older commit. */
const PARTS = [HOME, 'packages/atelier-depart/composants/world-3d'];
const arg = (name, fallback) => { const i = process.argv.indexOf(`--${name}`); return i >= 0 && process.argv[i + 1] ? process.argv[i + 1] : fallback; };
const IMAGES = Math.max(1, Number(arg('images', '4')));
const PASSES = Math.max(1, Number(arg('passes', '2')));
const OUT = path.resolve(arg('out', path.join(ROOT, 'tmp/banc-3d')));
export const RULES = { gainPct: 5, ssim: 0.97, noisePct: 15 };

export const median = (xs) => { const s = [...xs].sort((a, b) => a - b); const m = s.length >> 1; return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2; };
/** The side that is not a page. */
const ENGINE = 'moteur';
const p95 = (xs) => [...xs].sort((a, b) => a - b)[Math.min(xs.length - 1, Math.floor(xs.length * 0.95))];
const round = (n, d = 1) => Number(n.toFixed(d));

/** What the numbers of a scene say. A different technique never gives the same points: that one is for the eyes. */
export function verdict({ a, b, alike, empty }) {
  if (empty) return 'refusé';
  const gain = (1 - b / a) * 100;
  if (gain < -RULES.gainPct) return 'refusé';
  if (alike < RULES.ssim) return 'à regarder';
  return gain >= RULES.gainPct ? 'gagné' : 'égal';
}

function sceneList() {
  const dir = path.join(ROOT, HOME, 'scenes');
  const all = fs.readdirSync(dir).filter((f) => f.endsWith('.json')).map((f) => ({ id: f.slice(0, -5), ...JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8')) }));
  const named = arg('scenes', '').split(',').filter(Boolean);
  const unknown = named.filter((n) => !all.some((s) => s.id === n));
  if (unknown.length) throw new Error(`Scène inconnue : ${unknown.join(', ')}. Choix : ${all.map((s) => s.id).join(', ')}`);
  if (named.length) return all.filter((s) => named.includes(s.id));
  return process.argv.includes('--tout') ? all : all.filter((s) => s.rapide);
}

/** The code of a side as one script, from the working folder or from a commit. */
async function sideCode(side, tmp) {
  if (side === ENGINE) return ENGINE;
  const [name, ref] = side.split(':')[0].split('@');
  if (!/^[\w-]+$/.test(name)) throw new Error(`Variante illisible : ${side}`);
  let home = ROOT;
  if (ref) {
    home = path.join(tmp, `ref-${Buffer.from(side).toString('hex').slice(0, 24)}`);
    const list = spawnSync('git', ['ls-tree', '-r', '--name-only', ref, '--', ...PARTS], { cwd: ROOT, encoding: 'utf8' });
    if (list.status !== 0) throw new Error(`${ref} : ${list.stderr.trim()}`);
    for (const file of list.stdout.split('\n').filter((f) => f.endsWith('.ts'))) {
      const to = path.join(home, file);
      fs.mkdirSync(path.dirname(to), { recursive: true });
      fs.writeFileSync(to, spawnSync('git', ['show', `${ref}:${file}`], { cwd: ROOT, maxBuffer: 20e6 }).stdout);
    }
  }
  const entry = path.join(home, HOME, 'variantes', `${name}.ts`);
  if (!fs.existsSync(entry)) throw new Error(ref ? `« ${name} » n'existe pas dans ${ref}` : `Variante inconnue : ${name}`);
  const made = await build({ entryPoints: [entry], bundle: true, write: false, format: 'iife', globalName: 'banc', target: 'chrome120', logLevel: 'silent' });
  return made.outputFiles[0].text;
}

/** Peak memory of a browser and all it started, in MB. Read once, at the end of a turn. */
function browserMemory(profile) {
  const mark = path.basename(profile);
  let all = [];
  if (process.platform === 'win32') {
    const said = spawnSync('powershell', ['-NoProfile', '-Command', `Get-CimInstance Win32_Process -Filter "Name LIKE 'chrom%'" -Property ProcessId,ParentProcessId,PeakPageFileUsage,CommandLine | ForEach-Object { "$($_.ProcessId) $($_.ParentProcessId) $($_.PeakPageFileUsage) $($_.CommandLine -like '*${mark}*')" }`], { encoding: 'utf8', timeout: 20_000 });
    all = (said.stdout ?? '').trim().split(/\r?\n/).map((l) => { const [pid, parent, kb, own] = l.split(' '); return { pid, parent, kb: Number(kb) || 0, own: own === 'True' }; });
  } else {
    for (const pid of fs.readdirSync('/proc').filter((d) => /^\d+$/.test(d))) {
      try {
        const status = fs.readFileSync(`/proc/${pid}/status`, 'utf8');
        all.push({ pid, parent: /PPid:\s+(\d+)/.exec(status)?.[1], kb: Number(/VmHWM:\s+(\d+)/.exec(status)?.[1] ?? 0), own: fs.readFileSync(`/proc/${pid}/cmdline`, 'utf8').includes(mark) });
      } catch { /* ended meanwhile */ }
    }
  }
  const mine = new Set(all.filter((p) => p.own).map((p) => p.pid));
  for (let before = -1; before !== mine.size;) { before = mine.size; for (const p of all) if (mine.has(p.parent)) mine.add(p.pid); }
  return Math.round(all.filter((p) => mine.has(p.pid)).reduce((n, p) => n + p.kb, 0) / 1024);
}

/** The same, by the 3D engine: a run of pictures as in a film, then those that are compared. */
async function turnEngine(scenes) {
  const engine = await Engine3d.start();
  const out = {};
  try {
    for (const scene of scenes) {
      const at = performance.now();
      await engine.ask({ ouvre: { scene: scene.monde, dossier: ROOT, largeur: 1920, hauteur: 1080, duree: scene.duree } });
      await engine.ask({ image: 0 });
      const first = performance.now() - at;
      const run = Math.max(24, IMAGES * 6);
      const start = performance.now();
      const under = [];
      for (let i = 0; i < run; i++) { under.push(engine.ask({ image: (scene.duree * i) / run })); if (under.length > 2) await under.shift(); }
      await Promise.all(under);
      const each = (performance.now() - start) / run;
      const shots = [];
      for (const [i, t] of scene.instants.entries()) {
        const file = path.join(OUT, `${scene.id}-${i + 1}-moteur.jpg`);
        await engine.ask({ photo: { t, fichier: file } });
        shots.push(fs.readFileSync(file));
      }
      await engine.ask('ferme');
      out[scene.id] = { first, draw: [each], capture: [0], bytes: Math.max(...shots.map((x) => x.length)), shots };
    }
    return { scenes: out, memory: engine.memory() };
  } finally {
    engine.stop();
  }
}

/** One side draws every scene in a browser of its own. */
async function turn(code, scenes, keep, driver) {
  if (code === ENGINE) {
    const made = await turnEngine(scenes);
    if (keep) for (const s of scenes) s.instants.forEach((_, i) => fs.renameSync(path.join(OUT, `${s.id}-${i + 1}-moteur.jpg`), path.join(OUT, `${s.id}-${i + 1}-${keep}.jpg`)));
    return made;
  }
  const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-banc-'));
  const chrome = findChrome();
  const flags = driver ? ['--enable-gpu', `--use-angle=${driver}`] : process.env.CI ? ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] : drawingFlags(chrome);
  const context = await chromium.launchPersistentContext(profile, { executablePath: chrome, headless: true, viewport: { width: 1920, height: 1080 }, args: ['--hide-scrollbars', '--force-color-profile=srgb', '--disable-frame-rate-limit', '--disable-gpu-vsync', ...flags] });
  const out = {};
  try {
    for (const scene of scenes) {
      const page = await context.newPage();
      const broken = [];
      page.on('pageerror', (e) => broken.push(e.message));
      await page.setContent('<!doctype html><style>*{margin:0}#place{position:fixed;inset:0;background:#000}</style><div id="place"></div>');
      await page.addScriptTag({ content: code });
      const cdp = await context.newCDPSession(page);
      const first = await page.evaluate((s) => { const at = performance.now(); window.dessin = window.banc.ouvre(document.getElementById('place'), s); window.dessin.dessine(0); return performance.now() - at; }, scene);
      const draw = [], capture = [], shots = [];
      let bytes = 0;
      const shoot = async (t) => {
        draw.push(await page.evaluate((x) => { const at = performance.now(); window.dessin.dessine(x); return performance.now() - at; }, t));
        const at = performance.now();
        const { data } = await cdp.send('Page.captureScreenshot', { format: 'jpeg', quality: 96 });
        capture.push(performance.now() - at);
        const picture = Buffer.from(data, 'base64');
        bytes = Math.max(bytes, picture.length);
        return picture;
      };
      for (const t of scene.instants) shots.push(await shoot(t));
      for (let i = 0; i < Math.max(0, IMAGES - scene.instants.length); i++) await shoot((scene.duree * (i + 0.5)) / IMAGES);
      if (broken.length) throw new Error(`${scene.id} : ${broken[0]}`);
      if (keep) scene.instants.forEach((t, i) => fs.writeFileSync(path.join(OUT, `${scene.id}-${i + 1}-${keep}.jpg`), shots[i]));
      out[scene.id] = { first, draw, capture, bytes, shots };
      await page.evaluate(() => window.dessin.ferme());
      await page.close();
    }
    return { scenes: out, memory: browserMemory(profile) };
  } finally {
    await context.close();
    fs.rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
}

/** A picture with nothing in it weighs almost nothing. */
const isEmpty = (jpeg) => jpeg.length < 12_000;

function report(rows, info) {
  const pct = (a, b) => `${b <= a ? '−' : '+'}${Math.abs(round((b / a - 1) * 100, 0))} %`;
  const line = (r) => `| ${r.id} | ${r.a.image} ms | ${r.b.image} ms | **${pct(r.a.image, r.b.image)}** | ${r.a.premiere} → ${r.b.premiere} ms | ${r.ssim.toFixed(3)} | ${r.verdict} |`;
  const total = (k) => rows.reduce((s, r) => s + r[k].image, 0);
  return `## Banc 3D : ${info.a} contre ${info.b}

Toutes scènes ensemble : **${pct(total('a'), total('b'))}** par image. Mémoire : ${info.memory.a} → ${info.memory.b} Mo.

| Scène | A | B | Écart | Première image | Ressemblance | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
${rows.map(line).join('\n')}

${info.noisy.length ? `Mesure instable sur : ${info.noisy.join(', ')}. Relance quand le PC est calme.\n\n` : ''}Une image = dessin et capture${[info.a, info.b].includes(ENGINE) ? ' ; pour le moteur, dessin et image prête à encoder' : ''}. ${info.gpu ? `Carte : ${info.gpu}.` : ''} ${process.env.CI ? 'Sans carte graphique : seuls les écarts comptent.' : ''}
`;
}

function html(rows, info) {
  const e = (s) => String(s).replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
  return `<!doctype html><html lang="fr"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>Banc 3D</title>
<style>body{margin:0;padding:32px;background:#0e0f13;color:#eceaf0;font:16px/1.5 system-ui}h1{margin:0 0 4px}section{margin:56px 0}.duo{position:relative;aspect-ratio:16/9;max-width:1400px;border-radius:12px;overflow:hidden;margin-top:12px;--x:50%}.duo img{position:absolute;inset:0;width:100%;height:100%}.duo img+img{clip-path:inset(0 0 0 var(--x))}.duo input{position:absolute;inset:0;width:100%;height:100%;opacity:0;cursor:ew-resize}.duo::after{content:"";position:absolute;top:0;bottom:0;left:var(--x);width:2px;background:#fff;pointer-events:none}.duo b{position:absolute;top:14px;padding:2px 12px;border-radius:99px;background:#000a}.duo b:nth-of-type(1){left:14px}.duo b:nth-of-type(2){right:14px}p{color:#b9b5c4;margin:.3em 0}</style>
<h1>${e(info.a)} contre ${e(info.b)}</h1><p>Glisse sur une image : à gauche A, à droite B.</p>
${rows.map((r) => `<section><h2>${e(r.id)} : ${e(r.verdict)}</h2><p>${e(r.mesure)}</p><p>${r.a.image} ms → ${r.b.image} ms par image, ressemblance ${r.ssim.toFixed(3)}</p>${r.instants.map((_, i) => `<div class="duo"><img src="${r.id}-${i + 1}-a.jpg" alt="A"><img src="${r.id}-${i + 1}-b.jpg" alt="B"><b>A</b><b>B</b><input type="range" value="50" aria-label="Comparer" oninput="this.parentNode.style.setProperty('--x',this.value+'%')"></div>`).join('')}</section>`).join('')}</html>`;
}

async function main() {
  const [sideA, sideB] = [arg('a', 'reference'), arg('b', 'allege')];
  // A scene of flat plans belongs to the page: the engine has none.
  const scenes = sceneList().filter((s) => s.monde || ![sideA, sideB].includes(ENGINE));
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-banc-code-'));
  fs.rmSync(OUT, { recursive: true, force: true });
  fs.mkdirSync(OUT, { recursive: true });
  try {
    const code = { a: await sideCode(sideA, tmp), b: await sideCode(sideB, tmp) };
    const order = Array.from({ length: PASSES }, (_, i) => (i % 2 ? ['b', 'a'] : ['a', 'b'])).flat();
    const seen = { a: [], b: [] };
    for (const [i, side] of order.entries()) {
      process.stderr.write(`passage ${i + 1}/${order.length} ${side === 'a' ? sideA : sideB}\n`);
      seen[side].push(await turn(code[side], scenes, seen[side].length ? '' : side, (side === 'a' ? sideA : sideB).split(':')[1]));
    }
    const noisy = [];
    const rows = scenes.map((s) => {
      const of = (side) => {
        const runs = seen[side].map((x) => x.scenes[s.id]);
        const whole = runs.map((r) => median(r.draw) + median(r.capture));
        if (whole.length > 1 && ((Math.max(...whole) - Math.min(...whole)) / Math.min(...whole)) * 100 > RULES.noisePct) noisy.push(`${s.id} (${side.toUpperCase()})`);
        const all = (k) => runs.flatMap((r) => r[k]);
        return { image: round(Math.min(...whole)), dessin: round(median(all('draw'))), dessin_p95: round(p95(all('draw'))), capture: round(median(all('capture'))), premiere: Math.round(Math.min(...runs.map((r) => r.first))), octets: Math.max(...runs.map((r) => r.bytes)), passages: whole.map((x) => round(x)) };
      };
      const [a, b] = [of('a'), of('b')];
      const [pa, pb] = [seen.a[0].scenes[s.id].shots, seen.b[0].scenes[s.id].shots];
      const alike = Math.min(...pa.map((x, i) => ssim(x, pb[i])));
      const empty = pb.some(isEmpty);
      return { id: s.id, mesure: s.mesure, instants: s.instants, a, b, ssim: alike, vide: empty, verdict: verdict({ a: a.image, b: b.image, alike, empty }) };
    });
    const memory = { a: Math.max(...seen.a.map((x) => x.memory)), b: Math.max(...seen.b.map((x) => x.memory)) };
    const info = { a: sideA, b: sideB, memory, noisy, processeur: os.cpus()[0]?.model.trim(), fils: os.cpus().length, regles: RULES };
    const text = report(rows, info);
    fs.writeFileSync(path.join(OUT, 'rapport.json'), JSON.stringify({ ...info, scenes: rows }, null, 2));
    fs.writeFileSync(path.join(OUT, 'rapport.md'), text);
    fs.writeFileSync(path.join(OUT, 'rapport.html'), html(rows, info));
    process.stdout.write(`${text}\n${path.relative(process.cwd(), path.join(OUT, 'rapport.html'))}\n`);
    const bad = rows.some((r) => r.vide) || (process.argv.includes('--strict') && rows.some((r) => ['refusé', 'à regarder'].includes(r.verdict)));
    process.exitCode = bad ? 1 : 0;
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((e) => { console.error(`Banc 3D : ${e.message}`); process.exitCode = 1; });
}
