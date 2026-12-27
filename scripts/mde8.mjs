#!/usr/bin/env node
/**
 * MDE v8 command line.
 *   node --experimental-strip-types scripts/mde8.mjs check <project.json> [--json]
 *   node --experimental-strip-types scripts/mde8.mjs check --legacy <storyboard.json> [--json]
 *   node --experimental-strip-types scripts/mde8.mjs render <project.json> --audio <narration.wav> --out <film.mp4> [--profile draft|preview|production|final] [--no-sfx] [--replace]
 *   node --experimental-strip-types scripts/mde8.mjs qa <project.json> --out <folder> [--json]
 *   node --experimental-strip-types scripts/mde8.mjs preview <project.json> --out <folder> [--scenes a,b] [--json]
 *   node --experimental-strip-types scripts/mde8.mjs migrate <storyboard.json> --to v8 --out <new folder>
 * Exit codes: 0 accepted, 1 refused, 2 wrong usage or unreadable file.
 */
import fs from 'node:fs';
import path from 'node:path';
import { compileProject, lintInputOf, migrateLegacy, readLegacy, registerShares } from '../packages/mde-core/src/index.ts';
import { loadProject } from '../packages/mde-core/src/node/load-project.ts';

const argv = process.argv.slice(2);
const flag = (n) => argv.includes(n);
const value = (n) => (argv.includes(n) ? argv[argv.indexOf(n) + 1] : undefined);
const file = argv.slice(1).find((a, i, all) => !a.startsWith('--') && !['--to', '--out', '--audio', '--profile', '--scenes'].includes(all[i - 1]));
const usage = () => { console.error('Usage : mde8.mjs check [--legacy] <fichier> [--json] | render <projet> --audio <wav> --out <mp4> [--profile draft|preview|production|final] [--no-sfx] [--replace] | qa <projet> --out <dossier> | migrate <fichier> --to v8 --out <nouveau dossier>'); process.exitCode = 2; };
const pct = (v) => `${(v * 100).toFixed(1).replace('.', ',')} %`;

function print({ ok, diagnostics, shares }) {
  if (flag('--json')) return console.log(JSON.stringify({ ok, shares, diagnostics }, null, 2));
  console.log(ok ? 'ACCEPTÉ' : 'REFUSÉ');
  if (shares) console.log(`À l'écran : éditorial ${pct(shares.editorial)}, médias réels ${pct(shares.media)}, personnages ${pct(shares.actor)}, 3D ${pct(shares.spatial3d)}, vide ${pct(shares.empty)}`);
  const groups = new Map();
  for (const d of diagnostics) groups.set(d.code, [...(groups.get(d.code) ?? []), d]);
  const order = [...groups.values()].sort((a, b) => (a[0].severity === 'error' ? 0 : 1) - (b[0].severity === 'error' ? 0 : 1));
  for (const list of order) {
    const d = list[0];
    const where = [d.sceneKey, d.objectKey].filter(Boolean).join(' / ') || d.propertyPath || 'film entier';
    console.log(`\n${d.severity === 'error' ? 'ERREUR' : 'ALERTE'} ${d.code}${list.length > 1 ? ` (${list.length} fois, premier cas)` : ''}\n  Où      : ${where}\n  Cause   : ${d.rootCause}\n  À faire : ${d.suggestedFix}`);
  }
}

function migrate() {
  const out = value('--out');
  if (value('--to') !== 'v8' || !out) return usage();
  if (fs.existsSync(out)) throw new Error(`Le dossier ${out} existe déjà : rien n'a été écrit.`);
  const m = migrateLegacy(JSON.parse(fs.readFileSync(file, 'utf8')));
  fs.mkdirSync(out, { recursive: true });
  fs.writeFileSync(path.join(out, 'project.mde8.json'), `${JSON.stringify(m.project, null, 2)}\n`);
  const by = new Map();
  for (const n of m.notes) by.set(n.what, [...(by.get(n.what) ?? []), n]);
  const lines = ['# Conversion vers mde/v8', '', `Source : \`${path.basename(file)}\` (inchangée).`, '', `- Scènes : ${m.scenes}`, `- Scènes dont les données sont reprises : ${m.recovered}`, `- Scènes réduites à leur titre : ${m.scenes - m.recovered}`, '', 'Ce brouillon est refusé par le compilateur tant que les « À compléter » restent.', '', '| À compléter | Scènes | Besoin |', '| --- | --- | --- |',
    ...[...by].map(([what, list]) => `| ${what} | ${list.length > 6 ? `${list.length} scènes` : list.map((n) => n.sceneKey).filter(Boolean).join(', ') || 'projet'} | ${list[0].need} |`)];
  fs.writeFileSync(path.join(out, 'MIGRATION.md'), `${lines.join('\n')}\n`);
  console.log(`Écrit dans ${out} : project.mde8.json et MIGRATION.md (${m.recovered}/${m.scenes} scènes avec données reprises).`);
}

async function render() {
  const [out, audio] = [value('--out'), value('--audio')];
  if (!out || !audio) return usage();
  if (fs.existsSync(out) && !flag('--replace')) throw new Error(`${out} existe déjà : ajouter --replace pour le remplacer.`);
  // Loaded here so that "check" needs neither Chrome nor esbuild.
  const { PROFILES, readFilm, renderFilm } = await import('../packages/mde-render/src/film.ts');
  const profile = value('--profile') ?? 'production';
  if (!Object.hasOwn(PROFILES, profile)) return usage();
  const { inspectFilm } = await import('../packages/mde-qa/src/qa.ts');
  const res = await renderFilm(readFilm(file), {
    audio, out, profile, sfx: !flag('--no-sfx'),
    inspect: async (stage, ir) => (await inspectFilm(stage, ir)).diagnostics,
    onSegment: (n, total, reused) => process.stderr.write(`segment ${n}/${total}${reused ? ' (déjà fait)' : ''}\n`),
  });
  if (!res.ok) { print({ ok: false, diagnostics: res.diagnostics }); process.exitCode = 1; return; }
  console.log(JSON.stringify({ ok: true, out, warnings: res.diagnostics.map((d) => d.code), ...res.stats }, null, 2));
}

async function qa() {
  const out = value('--out');
  if (!out) return usage();
  const { readFilm } = await import('../packages/mde-render/src/film.ts');
  const { openStage } = await import('../packages/mde-stage/src/node/render.ts');
  const { inspectFilm } = await import('../packages/mde-qa/src/qa.ts');
  const film = readFilm(file);
  const stage = await openStage({ files: film.files, credits: film.credits, plans: film.plans, cacheDir: path.resolve(process.env.MDE_CACHE_DIR ?? '.media-cache', 'mde8/clips') });
  try {
    const res = await stage.compile(film.input);
    if (!res.ir) { print(res); process.exitCode = 1; return; }
    const report = await inspectFilm(stage, res.ir);
    const diagnostics = [...res.diagnostics, ...report.diagnostics];
    const ok = !diagnostics.some((d) => d.severity === 'error');
    fs.mkdirSync(out, { recursive: true });
    report.sheets.forEach((png, i) => fs.writeFileSync(path.join(out, `planche-${i + 1}.png`), png));
    fs.writeFileSync(path.join(out, 'qa.json'), `${JSON.stringify({ ok, pictures: report.pictures, diagnostics }, null, 2)}\n`);
    print({ ok, diagnostics });
    process.exitCode = ok ? 0 : 1;
  } finally { await stage.close(); }
}

/** One picture per scene, near its end, and sheets of 24: a quick look at the layout, not a check. */
async function preview() {
  const out = value('--out');
  if (!out) return usage();
  const { execFileSync } = await import('node:child_process');
  const { readFilm } = await import('../packages/mde-render/src/film.ts');
  const { openStage } = await import('../packages/mde-stage/src/node/render.ts');
  const { nearestFrame } = await import('../packages/mde-core/src/ticks.ts');
  const film = readFilm(file);
  const only = value('--scenes')?.split(',');
  const stage = await openStage({ files: film.files, credits: film.credits, plans: film.plans, cacheDir: path.resolve(process.env.MDE_CACHE_DIR ?? '.media-cache', 'mde8/clips') });
  try {
    const res = await stage.compile(film.input);
    if (!res.ir) { print(res); process.exitCode = 1; return; }
    const unknown = only?.filter((k) => !res.ir.sequences.some((q) => q.scenes.some((s) => s.key === k)));
    if (unknown?.length) throw new Error(`Scènes inconnues : ${unknown.join(', ')}`);
    fs.mkdirSync(out, { recursive: true });
    const scenes = [];
    for (const seq of res.ir.sequences) {
      const mine = seq.scenes.filter((s) => !only || only.includes(s.key));
      if (!mine.length) continue;
      await stage.load(res.ir, seq);
      for (const s of mine) {
        const b = s.beats.at(-1);
        await stage.seek(Math.max(nearestFrame(b.start, res.ir.fps), nearestFrame(b.end, res.ir.fps) - 14));
        const picture = path.join(out, `${String(scenes.length).padStart(3, '0')}.jpg`);
        fs.writeFileSync(picture, await stage.page.screenshot({ type: 'jpeg', quality: 80 }));
        scenes.push({ key: s.key, picture });
      }
    }
    const sheets = [];
    for (let at = 0; at < scenes.length; at += 24) {
      const sheet = path.join(out, `planche-${sheets.length + 1}.jpg`);
      const rows = Math.ceil(Math.min(24, scenes.length - at) / 4);
      execFileSync('ffmpeg', ['-v', 'error', '-y', '-start_number', String(at), '-i', path.join(out, '%03d.jpg'), '-vf', `scale=480:270,tile=4x${rows}`, '-frames:v', '1', sheet]);
      sheets.push(sheet);
    }
    console.log(JSON.stringify({ ok: true, scenes, sheets }, null, 2));
  } finally { await stage.close(); }
}

try {
  if (!file || !['check', 'migrate', 'render', 'qa', 'preview'].includes(argv[0])) usage();
  else if (argv[0] === 'migrate') migrate();
  else if (argv[0] === 'render') await render();
  else if (argv[0] === 'qa') await qa();
  else if (argv[0] === 'preview') await preview();
  else {
    const res = flag('--legacy') ? readLegacy(JSON.parse(fs.readFileSync(file, 'utf8'))) : compileProject(loadProject(file));
    print({ ok: res.ok, diagnostics: res.diagnostics, shares: res.shares ?? (res.ir && registerShares(lintInputOf(res.ir))) });
    process.exitCode = res.ok ? 0 : 1;
  }
} catch (e) {
  console.error(e.message);
  process.exitCode = 2;
}
