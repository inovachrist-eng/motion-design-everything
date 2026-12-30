#!/usr/bin/env node
/**
 * Turns a filmed video into what a film needs: the silences out, the voice kept, the picture in pieces of one scene each.
 * The source is only read. Every cut is written in `donnees/<name>-coupes.json`: change it, run again, nothing is lost.
 *   node scripts/prepare-video.mjs --video <file> --project <folder> [--nom moi] [--texte said.txt] [--mots transcription.json]
 *     [--parole <folder>] [--langue fr] [--de s] [--a s] [--pause 0.45] [--garder "a-b,…"] [--enlever "a-b,…"] [--format 9:16]
 */
import { execFile, spawn } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { promisify } from 'node:util';
import { pathToFileURL } from 'node:url';
import { filmToMdsl } from '../packages/artistique/src/mdsl.ts';

const run = promisify(execFile);
export const FPS = 30;
export const RATE = 48_000;
/** Samples in one picture: cutting on pictures keeps the lips and the voice together to the end. */
const STEP = RATE / FPS;
const HOP = RATE / 100;
/** A scene never lasts more than 20 s; a piece stays under it. */
const PIECE = { min: 4, max: 12 };
export const LONGEST = 600;
const FILLERS = new Set(['euh', 'heu', 'euhm', 'hum', 'hmm', 'mmh', 'bah euh', 'uh', 'um', 'uhm', 'erm']);

const round = (x, n = 2) => Number(x.toFixed(n));
const plain = (w) => w.toLowerCase().normalize('NFD').replace(/\p{M}/gu, '').replace(/[^\p{L}\p{N}%]+/gu, '');
export const clock = (sec) => `${Math.floor(sec / 60)}:${String(Math.floor(sec % 60)).padStart(2, '0')}`;

/** Loudness of each hundredth of a second, in decibels. */
export function levels(sound) {
  const out = new Float64Array(Math.floor(sound.length / HOP));
  for (let i = 0; i < out.length; i++) {
    let sum = 0;
    for (let j = i * HOP; j < (i + 1) * HOP; j++) sum += sound[j] * sound[j];
    out[i] = 10 * Math.log10(sum / HOP / 32768 ** 2 + 1e-9);
  }
  return out;
}

/** Between the noise of the room and the voice: each recording has its own limit. */
export function limitOf(db) {
  const sorted = [...db].sort((a, b) => a - b);
  const at = (p) => sorted[Math.floor((sorted.length - 1) * p)] ?? -90;
  const [noise, voice] = [at(0.1), at(0.9)];
  // Someone who never stops leaves no noise to hear: only a real hole counts then.
  return voice - noise < 14 ? voice - 24 : noise + 0.42 * (voice - noise);
}

/** When someone speaks, in seconds. A pause shorter than `pause` belongs to the sentence. */
export function speech(sound, { pause = 0.45, before = 0.08, after = 0.18 } = {}) {
  const db = levels(sound);
  const limit = limitOf(db);
  const end = sound.length / RATE;
  let runs = [];
  for (let i = 0; i < db.length; i++) {
    if (db[i] < limit) continue;
    const last = runs.at(-1);
    if (last && (i - last[1]) / 100 < 0.12) last[1] = i + 1; else runs.push([i, i + 1]);
  }
  // A click, a chair: too short to be a word.
  runs = runs.filter(([a, b]) => b - a >= 9).map(([a, b]) => [a / 100, b / 100]);
  const joined = [];
  for (const [a, b] of runs) {
    const last = joined.at(-1);
    if (last && a - last[1] < pause) last[1] = b; else joined.push([a, b]);
  }
  return joined.map(([a, b]) => [Math.max(0, a - before), Math.min(end, b + after)]);
}

/** Ranges put together: what is kept wins over the silence, what is taken out wins over all. */
export function combine(kept, add = [], out = []) {
  const all = [...kept, ...add].filter(([a, b]) => b > a).sort((x, y) => x[0] - y[0]);
  const union = [];
  for (const [a, b] of all) { const last = union.at(-1); if (last && a <= last[1]) last[1] = Math.max(last[1], b); else union.push([a, b]); }
  let left = union;
  for (const [x, y] of out) left = left.flatMap(([a, b]) => (y <= a || x >= b ? [[a, b]] : [[a, Math.min(b, x)], [Math.max(a, y), b]].filter(([p, q]) => q - p > 0)));
  return left;
}

/** The same ranges on whole pictures, without crumbs. */
export const onPictures = (ranges, total) => ranges
  .map(([a, b]) => [Math.max(0, Math.floor(a * FPS)), Math.min(Math.floor(total * FPS), Math.ceil(b * FPS))])
  .reduce((all, [a, b]) => { const last = all.at(-1); if (last && a <= last[1]) last[1] = Math.max(last[1], b); else if (b - a >= 6) all.push([a, b]); return all; }, []);

/** One scene per piece: the end falls where the person paused the longest. */
export function piecesOf(shots, { min = PIECE.min, max = PIECE.max } = {}) {
  // Someone who speaks without a pause for longer than a scene: cut there all the same, the voice does not stop.
  const cut = shots.flatMap(([a, b]) => { const n = Math.ceil((b - a) / (max * FPS)); return Array.from({ length: n }, (_, i) => [a + Math.round(((b - a) * i) / n), a + Math.round(((b - a) * (i + 1)) / n)]); });
  const pieces = [];
  let i = 0;
  while (i < cut.length) {
    let [sum, best, score] = [0, i, -1];
    for (let j = i; j < cut.length; j++) {
      sum += cut[j][1] - cut[j][0];
      if (sum > max * FPS && j > i) break;
      const next = cut[j + 1];
      if (!next) { best = j; break; }
      const s = (sum >= min * FPS ? 1000 : 0) + Math.min(90, next[0] - cut[j][1]) - Math.abs(sum / FPS - (min + max) / 2) * 4;
      if (s >= score) { score = s; best = j; }
    }
    pieces.push(cut.slice(i, best + 1));
    i = best + 1;
  }
  // A last word alone goes with the piece before when it fits.
  const long = (p) => p.reduce((s, [a, b]) => s + b - a, 0);
  if (pieces.length > 1 && long(pieces.at(-1)) < 2 * FPS && long(pieces.at(-1)) + long(pieces.at(-2)) <= 19 * FPS) pieces.splice(-2, 2, [...pieces.at(-2), ...pieces.at(-1)]);
  return pieces;
}

/** The written words with the times of the heard ones: the text is right for the spelling, the sound for the time. */
export function alignWords(written, heard) {
  const [n, m] = [written.length, heard.length];
  const cost = Array.from({ length: n + 1 }, (_, i) => { const row = new Float64Array(m + 1); row[0] = i; return row; });
  for (let j = 0; j <= m; j++) cost[0][j] = j;
  const far = (a, b) => (plain(a) === plain(b) ? 0 : plain(a).slice(0, 3) === plain(b).slice(0, 3) ? 0.6 : 1.4);
  for (let i = 1; i <= n; i++) for (let j = 1; j <= m; j++) cost[i][j] = Math.min(cost[i - 1][j - 1] + far(written[i - 1], heard[j - 1].w), cost[i - 1][j] + 1, cost[i][j - 1] + 1);
  const out = written.map((w) => ({ w }));
  const differs = [];
  for (let i = n, j = m; i > 0 && j > 0;) {
    const f = far(written[i - 1], heard[j - 1].w);
    if (Math.abs(cost[i][j] - cost[i - 1][j - 1] - f) < 1e-9) {
      Object.assign(out[i - 1], { start: heard[j - 1].start, end: heard[j - 1].end, confidence: f ? 0.5 : (heard[j - 1].confidence ?? 0.9) });
      if (f) differs.unshift({ ecrit: written[i - 1], entendu: heard[j - 1].w, sec: round(heard[j - 1].start / RATE) });
      i--; j--;
    } else if (Math.abs(cost[i][j] - cost[i - 1][j] - 1) < 1e-9) i--; else j--;
  }
  // A word that was not heard takes its share of the hole around it.
  for (let i = 0; i < n; i++) if (out[i].start === undefined) {
    let k = i; while (k < n && out[k].start === undefined) k++;
    const from = out[i - 1]?.end ?? 0; const to = out[k]?.start ?? from + (k - i) * RATE * 0.25;
    for (let x = i; x < k; x++) { const part = Math.max(0, to - from) / (k - i); Object.assign(out[x], { start: Math.round(from + (x - i) * part), end: Math.round(from + (x - i + 1) * part), confidence: 0.2 }); differs.push({ ecrit: out[x].w, entendu: null, sec: round((from + (x - i) * part) / RATE) }); }
    i = k - 1;
  }
  return { words: out, differs };
}

/** Without a program that hears: the words of the text are spread over the moments where the person speaks. Near, never exact. */
export function spreadWords(text, spoken) {
  const words = text.split(/\s+/).filter((w) => plain(w));
  const total = spoken.reduce((s, [a, b]) => s + b - a, 0);
  const weight = words.map((w) => plain(w).length + 1.6 + (/[.!?…]$/.test(w) ? 2.4 : /[,;:]$/.test(w) ? 1.2 : 0));
  const whole = weight.reduce((a, b) => a + b, 0);
  const at = (x) => { for (const [a, b] of spoken) { if (x <= b - a) return a + x; x -= b - a; } return spoken.at(-1)?.[1] ?? 0; };
  let sum = 0;
  const out = words.map((w, i) => { const start = at((sum / whole) * total); sum += weight[i]; return { w, start, end: at((sum / whole) * total - 1e-6), confidence: 0.3 }; });
  // A sentence starts where a breath ends.
  for (let i = 1; i < out.length; i++) if (/[.!?…,;:]$/.test(out[i - 1].w)) {
    const near = spoken.map(([a]) => a).reduce((best, a) => (Math.abs(a - out[i].start) < Math.abs(best - out[i].start) ? a : best), Infinity);
    if (Math.abs(near - out[i].start) < 0.5 && near > out[i - 1].start + 0.05 && near < out[i].end) { out[i].start = near; out[i - 1].end = Math.min(out[i - 1].end, near); }
  }
  return out.map((w) => ({ ...w, start: Math.round(w.start * RATE), end: Math.round(Math.max(w.end, w.start + 0.05) * RATE) }));
}

/** Subtitles made elsewhere (.srt, .vtt): each line is spread over its own time. */
export function readSubtitles(text) {
  const sec = (x) => x.replace(',', '.').split(':').reduce((s, n) => s * 60 + Number(n), 0);
  const words = text.replace(/\r/g, '').split(/\n{2,}/).flatMap((block) => {
    const [, a, b, said] = /((?:\d+:)?\d+:\d+[.,]\d+)\s*-->\s*((?:\d+:)?\d+:\d+[.,]\d+)[^\n]*\n([\s\S]+)/.exec(block) ?? [];
    return said ? spreadWords(said.replace(/<[^>]+>/g, ' '), [[sec(a), sec(b)]]) : [];
  });
  if (!words.length) throw new Error('These subtitles cannot be read: a .srt or .vtt file is needed.');
  return { sampleRate: RATE, words };
}

const ffmpeg = (args, opts = {}) => run('ffmpeg', ['-v', 'error', '-nostdin', '-y', ...args], { maxBuffer: 1 << 26, ...opts });

async function probe(file) {
  const { stdout } = await run('ffprobe', ['-v', 'error', '-show_entries', 'format=duration:stream=codec_type,width,height,color_transfer,r_frame_rate:stream_side_data=rotation', '-of', 'json', file]);
  const { streams = [], format = {} } = JSON.parse(stdout);
  const video = streams.find((s) => s.codec_type === 'video');
  if (!video) throw new Error('This file has no picture: give a video.');
  if (!streams.some((s) => s.codec_type === 'audio')) throw new Error('This video has no sound: there is no voice to keep. Put it as it is in medias/ and use the "video" layer.');
  const turned = Math.abs(video.side_data_list?.find((d) => d.rotation)?.rotation ?? 0) % 180 === 90;
  return { sec: Number(format.duration), width: turned ? video.height : video.width, height: turned ? video.width : video.height, hdr: ['arib-std-b67', 'smpte2084'].includes(video.color_transfer) };
}

async function listen(file, from, sec) {
  const child = spawn('ffmpeg', ['-v', 'error', '-nostdin', '-ss', String(from), '-t', String(sec), '-i', file, '-vn', '-ac', '1', '-ar', String(RATE), '-f', 's16le', 'pipe:1']);
  const parts = []; let said = '';
  child.stdout.on('data', (d) => parts.push(d)); child.stderr.on('data', (d) => { said += d; });
  const code = await new Promise((done, fail) => { child.on('error', fail); child.on('close', done); });
  if (code !== 0) throw new Error(`The sound cannot be read: ${said.trim().split(/\r?\n/).pop() ?? code}`);
  const all = Buffer.concat(parts);
  return new Int16Array(all.buffer.slice(all.byteOffset, all.byteOffset + all.byteLength - (all.byteLength % 2)));
}

/** The kept moments end to end. Six thousandths of a second of fade at each cut: no click. */
export function joinSound(sound, shots) {
  const out = new Int16Array(shots.reduce((s, [a, b]) => s + (b - a) * STEP, 0));
  const fade = Math.round(RATE * 0.006);
  let at = 0;
  for (const [a, b] of shots) {
    const n = (b - a) * STEP;
    for (let i = 0; i < n; i++) out[at + i] = Math.round((sound[a * STEP + i] ?? 0) * Math.min(1, i / fade, (n - i) / fade));
    at += n;
  }
  return out;
}

async function writeVoice(pcm, file, tmp) {
  const raw = path.join(tmp, 'voix.raw');
  fs.writeFileSync(raw, Buffer.from(pcm.buffer, pcm.byteOffset, pcm.byteLength));
  const input = ['-f', 's16le', '-ar', String(RATE), '-ac', '1', '-i', raw];
  const heard = await run('ffmpeg', ['-hide_banner', '-nostdin', ...input, '-af', 'highpass=f=70,ebur128', '-f', 'null', '-'], { maxBuffer: 1 << 26 });
  const lufs = Number(/I:\s+(-?[\d.]+) LUFS(?![\s\S]*I:\s)/.exec(heard.stderr)?.[1] ?? -16);
  // One gain for the whole voice: its nuances stay. Only the highest peaks are held.
  const gain = Math.max(-20, Math.min(24, -16 - lufs));
  await ffmpeg([...input, '-af', `highpass=f=70,volume=${gain.toFixed(2)}dB,alimiter=limit=0.89:level=false`, '-ar', String(RATE), '-c:a', 'pcm_s16le', file]);
  return round(gain, 1);
}

async function writePiece(source, info, from, shots, file, side) {
  const first = shots[0][0];
  const picks = shots.map(([a, b]) => `between(n,${a - first},${b - first - 1})`).join('+');
  // A phone films in HDR: brought back to ordinary colours, or the skin turns grey.
  const colours = info.hdr ? 'zscale=t=linear:npl=203,format=gbrpf32le,zscale=p=bt709,tonemap=hable:desat=0,zscale=t=bt709:m=bt709:r=tv,' : '';
  const size = info.width >= info.height ? `scale='min(${side},iw)':-2` : `scale=-2:'min(${side},ih)'`;
  await ffmpeg(['-ss', (from + first / FPS).toFixed(4), '-t', ((shots.at(-1)[1] - first) / FPS + 0.2).toFixed(4), '-i', source, '-an',
    '-vf', `fps=${FPS},select='${picks}',setpts=N/${FPS}/TB,${size},${colours}format=yuv420p`,
    '-frames:v', String(shots.reduce((s, [a, b]) => s + b - a, 0)), '-r', String(FPS), '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '17', '-movflags', '+faststart', file]);
}

/** The program that hears the words, if the person has it: see get-speech.mjs. */
export function speechTools(dir) {
  try {
    const { programme, modele } = JSON.parse(fs.readFileSync(path.join(dir, 'chemin.json'), 'utf8'));
    const found = { exe: path.join(dir, programme), model: path.join(dir, modele) };
    return fs.existsSync(found.exe) && fs.existsSync(found.model) ? found : undefined;
  } catch { return undefined; }
}

/** What whisper.cpp writes with one word per line, as samples. */
export function readHeard(json) {
  return (json.transcription ?? []).flatMap((s) => {
    const w = s.text.trim();
    return plain(w) ? [{ w, start: Math.round((s.offsets.from / 1000) * RATE), end: Math.round((s.offsets.to / 1000) * RATE), confidence: 0.8 }] : [];
  });
}

async function hear({ exe, model }, voice, language, tmp) {
  const wav = path.join(tmp, 'ecoute.wav');
  await ffmpeg(['-i', voice, '-ac', '1', '-ar', '16000', '-c:a', 'pcm_s16le', wav]);
  await run(exe, ['-m', model, '-l', language, '-f', wav, '-ml', '1', '-sow', '-oj', '-of', path.join(tmp, 'mots'), '-t', String(Math.max(1, os.cpus().length - 1)), '-np'], { maxBuffer: 1 << 26, cwd: path.dirname(exe) });
  return readHeard(JSON.parse(fs.readFileSync(path.join(tmp, 'mots.json'), 'utf8')));
}

const samples = (shots) => { let at = 0; return shots.map(([a, b]) => { const s = { from: a * STEP, to: b * STEP, at }; at += (b - a) * STEP; return s; }); };
/** From the time of the cut video to that of the source, and back. */
const toSource = (map, x) => { const s = map.findLast((m) => x >= m.at) ?? map[0]; return s.from + (x - s.at); };

/** Everything, from the file of the person to the scenes. */
export async function prepareVideo(ask) {
  const source = path.resolve(ask.video);
  if (!fs.existsSync(source)) throw new Error(`Video not found: ${ask.video}`);
  const info = await probe(source);
  const from = Math.max(0, Number(ask.de ?? 0));
  const to = Math.min(info.sec, Number(ask.a ?? info.sec));
  if (!(to > from)) throw new Error(`"from" and "to" (--de, --a) do not fit in the video, which lasts ${clock(info.sec)}.`);
  if (to - from > LONGEST) throw new Error(`This passage lasts ${clock(to - from)}. Ten minutes at most at once: choose with "from" and "to" (--de, --a).`);
  const name = ask.nom ?? 'moi';
  if (!/^[a-z0-9-]{1,40}$/.test(name)) throw new Error('The name: lowercase letters, digits and hyphens.');
  const root = path.resolve(ask.project);
  for (const d of ['medias', 'voix', 'donnees', 'tmp']) fs.mkdirSync(path.join(root, d), { recursive: true });
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-video-'));
  try {
    const sound = await listen(source, from, to - from);
    const total = Math.min(to - from, sound.length / RATE);
    const here = (ranges) => (ranges ?? []).map(([a, b]) => [a - from, b - from]);
    const spoken = speech(sound, { pause: Number(ask.pause ?? 0.45) });
    if (!spoken.length && !ask.garder?.length) throw new Error('No voice heard in this passage. Give "keep" (--garder) to choose the moments yourself.');
    let shots = onPictures(combine(spoken, here(ask.garder), here(ask.enlever)), total);
    const voice = path.join(root, 'voix', `${name}.wav`);
    let gain = await writeVoice(joinSound(sound, shots), voice, tmp);

    // The words, by the surest way there is.
    let words = [], by = 'aucun', differs = [], fillers = 0;
    const text = ask.texte?.trim();
    const tools = ask.parole ? speechTools(ask.parole) : undefined;
    if (ask.mots) {
      // Given for the whole source: only what is kept stays, at its new place.
      const map = samples(shots); const k = RATE / ask.mots.sampleRate; const start = from * RATE;
      words = ask.mots.words.flatMap((w) => { const [a, b] = [w.start * k - start, w.end * k - start]; const s = map.find((m) => (a + b) / 2 >= m.from && (a + b) / 2 < m.to); return s ? [{ ...w, start: Math.round(Math.max(a, s.from) - s.from + s.at), end: Math.round(Math.min(b, s.to) - s.from + s.at) }] : []; });
      by = 'donnes';
      if (text && words.length) ({ words, differs } = alignWords(text.split(/\s+/).filter((w) => plain(w)), words));
    } else if (tools) {
      words = await hear(tools, voice, ask.langue ?? 'fr', tmp); by = 'entendus';
      const drop = words.filter((w) => FILLERS.has(plain(w.w)));
      if (drop.length && ask.hesitations !== 'garder') {
        const map = samples(shots);
        const out = drop.map((w) => [toSource(map, w.start) / RATE, toSource(map, w.end) / RATE]);
        const former = shots;
        shots = onPictures(former.flatMap(([a, b]) => combine([[a / FPS, b / FPS]], [], out)), total);
        const now = samples(shots);
        const back = (x) => { const s = toSource(map, x); const k = now.find((m) => s < m.to) ?? now.at(-1); return k.at + Math.min(k.to - k.from, Math.max(0, s - k.from)); };
        words = words.filter((w) => !drop.includes(w)).map((w) => ({ ...w, start: Math.round(back(w.start)), end: Math.round(back(w.end)) }));
        fillers = drop.length;
        gain = await writeVoice(joinSound(sound, shots), voice, tmp);
      }
      if (text) ({ words, differs } = alignWords(text.split(/\s+/).filter((w) => plain(w)), words));
    } else if (text) {
      const cut = joinSound(sound, shots);
      words = spreadWords(text, speech(cut, { pause: 0.16, before: 0.02, after: 0.04 })); by = 'repartis';
    }

    const pieces = piecesOf(shots);
    const side = Number(ask.cote ?? 1920);
    const scenes = [];
    let at = 0;
    for (const [i, piece] of pieces.entries()) {
      const id = `${name}-${i + 1}`;
      await writePiece(source, info, from, piece, path.join(root, 'medias', `${id}.mp4`), side);
      let sum = 0;
      const cuts = piece.slice(0, -1).map(([a, b]) => { sum += b - a; return round(sum / FPS, 3); }).filter((_, k) => piece[k + 1][0] !== piece[k][1]);
      const long = piece.reduce((s, [a, b]) => s + b - a, 0) / FPS;
      const said = words.filter((w) => w.start / RATE >= at - 0.02 && w.start / RATE < at + long - 0.02);
      scenes.push({ id, debut: round(at, 3), sec: round(long, 4), coupes: cuts, source: [round(from + piece[0][0] / FPS), round(from + piece.at(-1)[1] / FPS)], ...(said.length ? { dit: said.map((w) => w.w).join(' '), mots: said.map((w) => [w.w, round(w.start / RATE - at)]) } : {}) });
      at += long;
      process.stderr.write(`Passage ${i + 1} of ${pieces.length}\n`);
    }
    // Pieces of an earlier and longer try would stay behind.
    for (const f of fs.readdirSync(path.join(root, 'medias'))) { const n = new RegExp(`^${name}-(\\d+)\\.mp4$`).exec(f)?.[1]; if (n && Number(n) > pieces.length) fs.rmSync(path.join(root, 'medias', f)); }

    const kept = shots.reduce((s, [a, b]) => s + b - a, 0) / FPS;
    const gone = []; let last = 0;
    for (const [a, b] of [...shots.map(([x, y]) => [x / FPS, y / FPS]), [total, total]]) { if (a - last > 0.05) gone.push([round(from + last), round(from + a)]); last = b; }
    const write = (file, x) => fs.writeFileSync(path.join(root, file), `${JSON.stringify(x, null, 1)}\n`);
    write(`donnees/${name}-coupes.json`, { source, empreinte: crypto.createHash('sha256').update(`${fs.statSync(source).size}|${fs.statSync(source).mtimeMs}`).digest('hex').slice(0, 16), passage: [round(from), round(to)], pause: Number(ask.pause ?? 0.45), garde: shots.map(([a, b]) => [round(from + a / FPS, 3), round(from + b / FPS, 3)]), enleve: gone });
    // Fifty heights per second: what draws the voice on screen.
    const cut = joinSound(sound, shots); const bin = RATE / 50; const peaks = [];
    for (let i = 0; i < cut.length; i += bin) { let top = 0; for (let j = i; j < Math.min(cut.length, i + bin); j++) top = Math.max(top, Math.abs(cut[j])); peaks.push(top); }
    const most = Math.max(1, ...peaks);
    write(`donnees/${name}-onde.json`, { parSeconde: 50, hauteurs: peaks.map((p) => round(p / most, 3)) });
    if (words.length) write(`voix/${name}-mots.json`, { audioSha256: crypto.createHash('sha256').update(fs.readFileSync(voice)).digest('hex'), sampleRate: RATE, durationSamples: Math.round(kept * RATE), words, par: by });

    const sheet = path.join(root, 'tmp', `${name}-planche.jpg`);
    await sheetOf(root, scenes, sheet, tmp);
    const upright = info.height > info.width;
    const removed = gone.filter(([a, b]) => b - a >= 0.2).length;
    return {
      ok: true,
      resume: `${clock(total)} → ${clock(kept)}, ${removed} silence${removed === 1 ? '' : 's'} removed${fillers ? `, ${fillers} hesitation${fillers > 1 ? 's' : ''}` : ''}`,
      sec: { avant: round(total), apres: round(kept) }, format: ask.format ?? (upright ? '9:16' : Math.abs(info.width - info.height) < 20 ? '1:1' : '16:9'),
      taille: [info.width, info.height], voix: `voix/${name}.wav`, gain,
      mots: { par: by, nombre: words.length, ...(differs.length ? { a_verifier: differs.slice(0, 20) } : {}) },
      passages: scenes, planche: sheet, coupes: `donnees/${name}-coupes.json`, onde: `donnees/${name}-onde.json`,
    };
  } finally { fs.rmSync(tmp, { recursive: true, force: true }); }
}

/** The middle of each piece, side by side, under ten lines by ten: to say where the face is. */
async function sheetOf(root, scenes, out, tmp) {
  const pick = scenes.length <= 9 ? scenes : Array.from({ length: 9 }, (_, i) => scenes[Math.round((i * (scenes.length - 1)) / 8)]);
  for (const [i, s] of pick.entries()) await ffmpeg(['-ss', (s.sec / 2).toFixed(2), '-i', path.join(root, 'medias', `${s.id}.mp4`), '-frames:v', '1', '-vf', "scale=480:480:force_original_aspect_ratio=decrease,drawgrid=w=iw/10:h=ih/10:t=1:c=white@0.45,drawgrid=w=iw/2:h=ih/2:t=2:c=yellow@0.7", path.join(tmp, `p${String(i + 1).padStart(2, '0')}.png`)]);
  const across = Math.min(3, pick.length);
  await ffmpeg(['-start_number', '1', '-i', path.join(tmp, 'p%02d.png'), '-vf', `tile=${across}x${Math.ceil(pick.length / across)}:padding=8`, '-frames:v', '1', '-q:v', '4', out]);
}

/** A film that already plays: the person whole, their words under them. The drawings are for the author to add. */
export function filmOf(done, { titre = 'Ma vidéo', visage } = {}) {
  const name = done.voix.replace(/^voix\/|\.wav$/g, '');
  const words = done.mots.nombre > 0;
  return {
    $schema: 'mde/v5', schemaVersion: '5.0.0', title: titre,
    direction: { format: done.format, theme: 'light-editorial', fps: FPS, syncMode: 'audioTrack', voiceSource: 'audioTrack', audioTrack: `./${done.voix}`, captions: false, sfx: false },
    imports: {
      // Only what the scenes use: the engine refuses the rest. The drawing of the voice waits in donnees/.
      data: words ? { [`${name}-mots`]: `./voix/${name}-mots.json` } : {},
      assets: Object.fromEntries(done.passages.map((p) => [p.id, { type: 'video', src: `./medias/${p.id}.mp4` }])),
    },
    scenes: done.passages.map((p, i) => ({
      id: p.id, title: (p.dit ?? `Passage ${i + 1}`).split(/\s+/).slice(0, 8).join(' '), narrationMode: 'silent', durationSec: p.sec, transition: { type: 'cut', duration: 0 },
      // Moments where the picture must change: a breath of the voice, else every three seconds.
      cues: (p.coupes.length > 1 ? p.coupes : Array.from({ length: Math.max(1, Math.floor(p.sec / 3)) }, (_, k) => 0.3 + k * 3)).map((atSec) => ({ atSec: round(atSec) })),
      layers: [
        { use: 'presentateur', props: { video: `$assets.${p.id}`, ...(visage ? { visage } : {}), ...(p.coupes.length ? { coupes: p.coupes } : {}) } },
        ...(words ? [{ use: 'sous-titres', props: {} }] : []),
      ],
    })),
  };
}

const ranges = (s) => s?.split(',').filter(Boolean).map((x) => { const [a, b] = x.split('-').map(Number); if (!(b > a)) throw new Error(`Unreadable moment: "${x}". Write 12.5-14.`); return [a, b]; });

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const given = {};
  for (let i = 2; i < process.argv.length; i += 2) given[process.argv[i].replace(/^--/, '')] = process.argv[i + 1];
  try {
    if (!given.video || !given.project) throw new Error('Usage: prepare-video.mjs --video <file> --project <folder>');
    const read = (f) => fs.readFileSync(f, 'utf8');
    const done = await prepareVideo({ ...given, texte: given.texte && read(given.texte), mots: given.mots && (/\.(srt|vtt)$/i.test(given.mots) ? readSubtitles(read(given.mots)) : JSON.parse(read(given.mots))), garder: ranges(given.garder), enlever: ranges(given.enlever) });
    const film = path.join(path.resolve(given.project), 'film.mdsl');
    const visage = given.visage?.split(',').map(Number);
    const draft = filmOf(done, { titre: given.titre, visage: visage && { x: visage[0], y: visage[1] } });
    const now = fs.existsSync(film) ? read(film) : '';
    const named = /^title\s+("(?:[^"\\]|\\.)*")/m.exec(now)?.[1];
    // A film that has scenes belongs to its author.
    if (!/^\s*(?:scene|for|if|match|include|template|let)\b/m.test(now)) { fs.writeFileSync(film, filmToMdsl({ ...draft, title: given.titre ?? (named ? JSON.parse(named) : draft.title) })); done.film = 'written'; } else done.film = 'kept as it is: take the passages from this answer';
    console.log(JSON.stringify(done));
  } catch (e) { console.error(e.message.split('\n').slice(0, 6).join('\n')); process.exit(1); }
}
