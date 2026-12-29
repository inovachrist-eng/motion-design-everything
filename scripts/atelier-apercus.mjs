#!/usr/bin/env node
/**
 * Draws one picture of each component of the starting library, from the example of its own note: `apercu.webp`, shown by the Atelier page.
 *   node --experimental-strip-types scripts/atelier-apercus.mjs [id …]      (all those without a picture by default)
 */
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { filmToMdsl } from '../packages/artistique/src/mdsl.ts';
import { loadFilmSpec } from '../packages/mde-native/src/index.ts';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const GIVEN = path.join(ROOT, 'packages/atelier-depart');
const PICTURES = path.join(ROOT, 'docs/guide-visuel');
/** The moment that says most, when it is not the middle of the gesture. */
const AT = { 'nuee-en-mot': 1.8, carton: 1.6, 'code-qui-s-ecrit': 3.8, presentateur: 3.4, courbe: 4.6, 'mots-portes-par-la-voix': 3.4, 'avant-apres': 2.2, 'ecran-montre': 1.2, 'onde-sonore': 1.5, 'sous-titres': 1.5 };
/** Our own renders stand for the pictures a person would give. */
const IMAGES = { rue: 'effet-rue.webp', fond: 'lieux-3d.webp', premierPlan: 'effet-profondeur.webp', portrait: 'objets-3d.webp', a: 'monde-3d.webp', b: 'heures-3d.webp', c: 'film-eau.webp' };
/** What the example of a note leaves to the film around it. */
const PROPS = { 'onde-sonore': { son: 0.6 }, 'sous-titres': { y: 0.5, taille: 118 }, 'mots-portes-par-la-voix': { couleur: '#f4f1ea', taille: 190 } };
/** A layer that finishes a picture, or is read on one, needs that picture. */
const BEHIND = { finition: 'rue', 'sous-titres': 'fond' };
const SAID = ['Ma', 'voix,', 'mes', 'mots,', 'tout', 'de', 'suite.'];

/** The layers an example of a note gives. */
function read(example) {
  const file = path.join(dir, 'exemple.mdsl');
  fs.writeFileSync(file, `scene exemple 3s {\n${example}\n}\n`);
  return loadFilmSpec(file, ROOT).scenes[0].layers;
}

const folder = path.join(GIVEN, 'composants');
const asked = process.argv.slice(2);
const ids = asked.length ? asked : fs.readdirSync(folder).filter((id) => !fs.existsSync(path.join(folder, id, 'apercu.webp')));
if (!ids.length) { console.log('Tous les composants ont déjà leur image.'); process.exit(0); }

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-apercus-'));
try {
  for (const kind of ['composants', 'scripts']) fs.cpSync(path.join(GIVEN, kind), path.join(dir, 'atelier'), { recursive: true });
  fs.mkdirSync(path.join(dir, 'medias'));
  for (const file of Object.values(IMAGES)) fs.copyFileSync(path.join(PICTURES, file), path.join(dir, 'medias', file));
  // Nobody real: a drawn head stands for the person who will film themselves.
  const head = '<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720"><defs><radialGradient id="m" cx=".3" cy=".3"><stop stop-color="#dccfba"/><stop offset="1" stop-color="#8c7d69"/></radialGradient></defs><rect width="1280" height="720" fill="url(#m)"/><path d="M390 720c0-160 100-190 190-210h120c90 20 190 50 190 210z" fill="#2b4760"/><path d="M590 420h100v95c-26 40-74 40-100 0z" fill="#8d5637"/><ellipse cx="640" cy="316" rx="108" ry="142" fill="#a96d4a"/><path d="M527 310c-20-152 60-198 126-192 98 7 125 86 103 192-13-60-33-86-60-99-60 20-126 13-143 13-13 20-22 53-26 86z" fill="#1d1613"/><circle cx="597" cy="313" r="9" fill="#1a1210"/><circle cx="683" cy="313" r="9" fill="#1a1210"/><path d="M603 398q37 24 74 0" stroke="#5a2a1d" stroke-width="8" fill="none" stroke-linecap="round"/></svg>';
  const browser = await (await import('playwright-core')).chromium.launch({ executablePath: process.env.CHROME_PATH, ...(process.env.CHROME_PATH ? {} : { channel: 'chrome' }) });
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  await page.setContent(`<body style="margin:0">${head}</body>`);
  await page.screenshot({ path: path.join(dir, 'tete.png') });
  execFileSync('ffmpeg', ['-v', 'error', '-y', '-loop', '1', '-framerate', '30', '-i', path.join(dir, 'tete.png'), '-t', '6', '-pix_fmt', 'yuv420p', path.join(dir, 'medias', 'moi-1.mp4')]);
  const spoken = ids.includes('sous-titres');
  if (spoken) execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'lavfi', '-i', 'anullsrc=r=48000:cl=mono', '-t', String(ids.length * 6), path.join(dir, 'voix.wav')]);
  fs.writeFileSync(path.join(dir, 'voix-mots.json'), JSON.stringify({ sampleRate: 48_000, words: ids.flatMap((id, i) => SAID.map((w, k) => ({ w, start: Math.round((i * 6 + 0.3 + k * 0.4) * 48_000), end: Math.round((i * 6 + 0.68 + k * 0.4) * 48_000) }))) }));

  const scenes = ids.map((id) => {
    const note = fs.readFileSync(path.join(folder, id, `${id}.md`), 'utf8');
    const written = read(/```mdsl\r?\n([\s\S]*?)```/.exec(note)[1]);
    const layers = written.map((l) => (l.use === id && PROPS[id] ? { ...l, props: { ...l.props, ...PROPS[id] } } : l));
    if (BEHIND[id]) layers.unshift({ use: 'image', props: { src: `$assets.${BEHIND[id]}` } });
    // Letters alone need a ground to be read on.
    const alone = !['fond', 'image', 'video', 'scene-3d', 'scene-hdr'].includes(layers[0].use) && !['carton', 'avant-apres'].includes(id);
    return { id, title: id, narrationMode: 'silent', durationSec: 6, cues: [{ atSec: 0.5 }, { atSec: 3 }], transition: { type: 'cut', duration: 0 }, layers: [...(alone ? [{ use: 'fond', props: { couleur: '#241c17', vers: '#0c0908', angle: 160 } }] : []), ...layers] };
  });
  const assets = Object.fromEntries([...Object.entries(IMAGES).map(([k, f]) => [k, { type: 'image', src: `./medias/${f}` }]), ['moi-1', { type: 'video', src: './medias/moi-1.mp4' }]]);
  // An import nobody uses is a mistake for the engine.
  const used = JSON.stringify(scenes);
  const kept = (group, all) => Object.fromEntries(Object.entries(all).filter(([k]) => used.includes(`$${group}.${k}`)));
  fs.writeFileSync(path.join(dir, 'film.mdsl'), filmToMdsl({ $schema: 'mde/v5', schemaVersion: '5.0.0', title: 'Aperçus', direction: { format: '16:9', theme: 'light-editorial', fps: 30, ...(spoken ? { syncMode: 'audioTrack', voiceSource: 'audioTrack', audioTrack: './voix.wav' } : { syncMode: 'fixed', voiceSource: 'silent' }), captions: false, sfx: false, bpm: 120 }, imports: { data: spoken ? { 'voix-mots': './voix-mots.json' } : {}, assets: kept('assets', assets) }, scenes }));

  // Those of the same moment are drawn in one opening of the browser.
  const moments = new Map();
  for (const id of ids) { const at = AT[id] ?? 2.6; moments.set(at, [...(moments.get(at) ?? []), id]); }
  await browser.close();
  for (const [at, group] of moments) {
    const out = path.join(dir, `vue-${at}`);
    const drawn = spawnSync(process.execPath, ['--experimental-strip-types', '--no-warnings', path.join(ROOT, 'scripts/render-artistique.mjs'), '--spec', path.join(dir, 'film.mdsl'), '--preview-only', '--preview-dir', out, '--preview-at', String(at), '--only-scenes', group.join(',')], { cwd: dir, encoding: 'utf8', maxBuffer: 1 << 26 });
    if (drawn.status !== 0) { console.error(`${group.join(', ')} : ${(drawn.stdout + drawn.stderr).trim().split(/\r?\n/).filter((l) => !/never referenced|deprecated/.test(l)).slice(-14).join('\n')}`); process.exitCode = 1; continue; }
    for (const id of group) {
      const n = String(ids.indexOf(id) + 1).padStart(2, '0');
      const made = fs.readdirSync(out).find((f) => f.startsWith(`scene-${n}-`) && f.endsWith('.png') && !f.includes('.nom.'));
      if (!made) { console.error(`${id} : pas d'image`); process.exitCode = 1; continue; }
      execFileSync('ffmpeg', ['-v', 'error', '-y', '-i', path.join(out, made), '-vf', 'scale=720:-2:flags=lanczos', '-c:v', 'libwebp', '-quality', '80', path.join(folder, id, 'apercu.webp')]);
      console.log(`${id} : ${Math.round(fs.statSync(path.join(folder, id, 'apercu.webp')).size / 1024)} Ko`);
    }
  }
} finally { fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }); }
