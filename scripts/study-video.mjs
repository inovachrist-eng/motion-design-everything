#!/usr/bin/env node
/**
 * Reads how a video is made: its cuts, its pace, its colours, its movement. Not what it says, and nothing is copied from it.
 *   node scripts/study-video.mjs --video <file> --project <folder> [--nom reference] [--de s] [--a s]
 * Writes `donnees/style.json` (colours, rhythm, texts), which the film reads with $data.style.…, and a sheet of its shots in tmp/.
 */
import { execFile, spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { promisify } from 'node:util';
import { pathToFileURL } from 'node:url';

const run = promisify(execFile);
/** Small pictures: enough to see a cut, a colour and a movement. */
const [W, H] = [64, 36];
const SIZE = W * H * 3;
const round = (x, n = 2) => Number(x.toFixed(n));
const median = (x) => { const s = [...x].sort((a, b) => a - b); return s.length ? (s[(s.length - 1) >> 1] + s[s.length >> 1]) / 2 : 0; };

/** How different two pictures are, once by place and once by colours only: a movement changes the first, a cut changes both. */
export function difference(a, b) {
  let place = 0;
  const [ha, hb] = [new Uint32Array(216), new Uint32Array(216)];
  for (let i = 0; i < SIZE; i += 3) {
    place += Math.abs(a[i] - b[i]) + Math.abs(a[i + 1] - b[i + 1]) + Math.abs(a[i + 2] - b[i + 2]);
    ha[((a[i] * 6) >> 8) * 36 + ((a[i + 1] * 6) >> 8) * 6 + ((a[i + 2] * 6) >> 8)]++;
    hb[((b[i] * 6) >> 8) * 36 + ((b[i + 1] * 6) >> 8) * 6 + ((b[i + 2] * 6) >> 8)]++;
  }
  let same = 0;
  for (let i = 0; i < 216; i++) same += Math.min(ha[i], hb[i]);
  return { place: place / SIZE / 255, colours: 1 - same / (W * H) };
}

/** Pictures where a new shot starts. A cut stands out from what surrounds it: a fast movement or a flash does not. */
export function cutsOf(frames, fps) {
  const d = [{ place: 0, colours: 0 }];
  for (let i = 1; i < frames.length; i++) d.push(difference(frames[i - 1], frames[i]));
  const near = Math.max(3, Math.round(fps * 0.3));
  const cuts = [];
  for (let i = 1; i < d.length; i++) {
    const around = [];
    for (let j = Math.max(1, i - near); j <= Math.min(d.length - 1, i + near); j++) if (j !== i) around.push(d[j].place);
    const calm = median(around);
    if (d[i].place < 0.045 || d[i].place < calm * 3.2 + 0.02) continue;
    if (d[i].colours < 0.16 && d[i].place < 0.14) continue;
    // A flash comes back to the same picture right after: neither its start nor its end is a cut.
    const same = (a, b) => (a && b ? difference(a, b).place : 1);
    const back = Math.min(...[1, 2, 3].flatMap((k) => [same(frames[i - 1], frames[i + k]), same(frames[i - 1 - k], frames[i])]));
    if (back < d[i].place * 0.35) continue;
    if (cuts.length && i - cuts.at(-1) < Math.max(3, fps * 0.12)) { if (d[i].place > d[cuts.at(-1)].place) cuts[cuts.length - 1] = i; continue; }
    cuts.push(i);
  }
  const still = new Set(cuts);
  return { cuts, moves: d.map((x) => x.place).filter((_, i) => i && !still.has(i)) };
}

const toLab = (r, g, b) => {
  const f = (c) => { c /= 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; };
  const [R, G, B] = [f(r), f(g), f(b)];
  const l = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B);
  const m = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B);
  const s = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
};
const hex = ([r, g, b]) => `#${[r, g, b].map((x) => Math.round(x).toString(16).padStart(2, '0')).join('')}`;
const light = (h) => { const f = (i) => { const c = parseInt(h.slice(i, i + 2), 16) / 255; return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; }; return 0.2126 * f(1) + 0.7152 * f(3) + 0.0722 * f(5); };
export const contrast = (a, b) => { const [x, y] = [light(a), light(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };

/** The colours that fill the video, gathered by eye distance, with the part of the picture each one takes. */
export function paletteOf(frames, count = 7) {
  const bins = new Map();
  for (const f of frames) for (let i = 0; i < SIZE; i += 3) {
    const k = ((f[i] >> 4) << 8) | ((f[i + 1] >> 4) << 4) | (f[i + 2] >> 4);
    const b = bins.get(k) ?? [0, 0, 0, 0];
    b[0] += f[i]; b[1] += f[i + 1]; b[2] += f[i + 2]; b[3]++;
    bins.set(k, b);
  }
  const all = [...bins.values()].map(([r, g, b, n]) => ({ rgb: [r / n, g / n, b / n], n })).sort((a, b) => b.n - a.n).slice(0, 700).map((c) => ({ ...c, lab: toLab(...c.rgb) }));
  const total = frames.length * W * H;
  const far = (a, b) => Math.hypot(a[0] - b[0], (a[1] - b[1]) * 1.6, (a[2] - b[2]) * 1.6);
  const groups = [];
  for (const c of all) {
    const near = groups.find((g) => far(g.lab, c.lab) < 0.085);
    if (near) near.n += c.n; else groups.push({ ...c });
  }
  return groups.sort((a, b) => b.n - a.n).slice(0, count * 3).map((g) => ({ couleur: hex(g.rgb), part: round(g.n / total, 3), vif: round(Math.hypot(g.lab[1], g.lab[2]), 3) }));
}

/** Five colours a film can use at once: each must be read on the background. */
export function rolesOf(palette) {
  const fond = palette[0].couleur;
  const dark = light(fond) < 0.25;
  // A colour that must be read is taken from the video when it is there, else pushed until it is.
  const read = (list, least, otherwise) => list.find((c) => contrast(c.couleur, fond) >= least)?.couleur ?? otherwise;
  const texte = read([...palette].sort((a, b) => contrast(b.couleur, fond) - contrast(a.couleur, fond)), 7, dark ? '#f6f3ee' : '#14120f');
  const accent = read(palette.filter((c) => c.part >= 0.002 && c.vif >= 0.07).sort((a, b) => b.vif * b.part ** 0.25 - a.vif * a.part ** 0.25), 2.4, texte);
  const plan = palette.slice(1).find((c) => c.couleur !== accent && contrast(c.couleur, fond) < 2 && c.part > 0.02)?.couleur ?? fond;
  const second = read(palette.filter((c) => ![accent, texte, plan].includes(c.couleur)), 4.5, texte);
  return { background: fond, surface: plan, text: texte, secondary: second, accent };
}

async function framesOf(file, from, sec) {
  const { stdout } = await run('ffprobe', ['-v', 'error', '-show_entries', 'format=duration:stream=codec_type,width,height,avg_frame_rate', '-of', 'json', file]);
  const { streams, format } = JSON.parse(stdout);
  const video = streams.find((s) => s.codec_type === 'video');
  if (!video) throw new Error('This file has no picture.');
  const [n, d] = video.avg_frame_rate.split('/').map(Number);
  const own = n / d || 30;
  // Beyond thirty pictures a second, a cut is not seen better.
  const fps = own > 31 ? own / 2 : own;
  const total = Math.min(sec ?? Infinity, Number(format.duration) - from);
  if (total > 600) throw new Error('Ten minutes at most at once: choose with "from" and "to" (--de, --a).');
  const child = spawn('ffmpeg', ['-v', 'error', '-nostdin', '-ss', String(from), '-t', String(total), '-i', file, '-an', '-vf', `fps=${fps},scale=${W}:${H}:flags=area`, '-pix_fmt', 'rgb24', '-f', 'rawvideo', 'pipe:1']);
  const parts = []; let said = '';
  child.stdout.on('data', (x) => parts.push(x)); child.stderr.on('data', (x) => { said += x; });
  const code = await new Promise((done, fail) => { child.on('error', fail); child.on('close', done); });
  if (code !== 0) throw new Error(`This video cannot be read: ${said.trim().split(/\r?\n/).pop() ?? code}`);
  const all = Buffer.concat(parts);
  const frames = Array.from({ length: Math.floor(all.length / SIZE) }, (_, i) => all.subarray(i * SIZE, (i + 1) * SIZE));
  return { frames, fps, taille: [video.width, video.height], son: streams.some((s) => s.codec_type === 'audio') };
}

export async function studyVideo({ video, project, nom = 'reference', de = 0, a }) {
  const file = path.resolve(video);
  if (!fs.existsSync(file)) throw new Error(`Video not found: ${video}`);
  const from = Math.max(0, Number(de));
  const { frames, fps, taille, son } = await framesOf(file, from, a === undefined ? undefined : Number(a) - from);
  if (frames.length < 10) throw new Error('This passage is too short to be studied.');
  const { cuts, moves } = cutsOf(frames, fps);
  const starts = [0, ...cuts];
  const shots = starts.map((s, i) => ({ de: round(from + s / fps), sec: round(((starts[i + 1] ?? frames.length) - s) / fps) }));
  const lasts = shots.map((s) => s.sec);
  const calm = moves.filter((m) => m < 0.004).length / Math.max(1, moves.length);
  const sampled = frames.filter((_, i) => i % Math.max(1, Math.round(frames.length / 160)) === 0);
  const palette = paletteOf(sampled);
  // style.json is read in film.mdsl as $data.style.colors.accent: its names are English, like the language.
  const colors = rolesOf(palette);
  const rhythm = {
    shots: shots.length, medianShot: round(median(lasts)), shortestShot: round(Math.min(...lasts)), longestShot: round(Math.max(...lasts)),
    shotsPerMinute: round((shots.length / (frames.length / fps)) * 60, 1), movement: round(median(moves) * 100, 2), still: round(calm),
  };
  const root = path.resolve(project);
  for (const d of ['donnees', 'tmp']) fs.mkdirSync(path.join(root, d), { recursive: true });
  const target = path.join(root, 'donnees', 'style.json');
  const before = fs.existsSync(target) ? JSON.parse(fs.readFileSync(target, 'utf8')) : undefined;
  // The texts are read by eye on the sheet: what someone already chose stays.
  const texts = before?.texts ?? { font: 'MDE Affiche', size: Math.round(Math.min(...taille) >= 1000 ? 150 : 130), y: taille[1] > taille[0] ? 0.68 : 0.84 };
  fs.writeFileSync(target, `${JSON.stringify({ colors, rhythm, texts }, null, 2)}\n`);

  const sheet = path.join(root, 'tmp', `${nom}-planche.jpg`);
  const pick = shots.length <= 20 ? shots : Array.from({ length: 20 }, (_, i) => shots[Math.round((i * (shots.length - 1)) / 19)]);
  const tall = taille[1] > taille[0];
  const across = tall ? Math.min(7, pick.length) : Math.min(4, pick.length);
  // One reading of the file for all the pictures: opening it twenty times takes far longer.
  const at = pick.map((s) => Math.round((s.de - from + s.sec / 2) * fps));
  await run('ffmpeg', ['-v', 'error', '-nostdin', '-y', '-ss', String(from), '-i', file, '-an', '-vf', `fps=${fps},select='${at.map((n) => `eq(n,${n})`).join('+')}',scale=${tall ? '200:-2' : '360:-2'},tile=${across}x${Math.ceil(pick.length / across)}:padding=6`, '-frames:v', '1', '-fps_mode', 'vfr', '-q:v', '4', sheet], { maxBuffer: 1 << 24 });
  return {
    ok: true, resume: `${shots.length} shot${shots.length > 1 ? 's' : ''} in ${round(frames.length / fps, 1)} s, a change every ${round((frames.length / fps) / shots.length, 1)} s`,
    taille, son, colors, rhythm, plans: shots.slice(0, 40).map((s) => [s.de, s.sec]), palette: palette.slice(0, 8), style: 'donnees/style.json', planche: sheet,
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const given = {};
  for (let i = 2; i < process.argv.length; i += 2) given[process.argv[i].replace(/^--/, '')] = process.argv[i + 1];
  try {
    if (!given.video || !given.project) throw new Error('Usage: study-video.mjs --video <file> --project <folder>');
    console.log(JSON.stringify(await studyVideo(given)));
  } catch (e) { console.error(e.message.split('\n').slice(0, 6).join('\n')); process.exit(1); }
}
