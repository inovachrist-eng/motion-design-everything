/**
 * The files of a project, for an AI that has neither the code nor a terminal: write, read, look.
 * Everything stays inside the project folder.
 */
import { execFile } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { isDeepStrictEqual, promisify } from 'node:util';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';
import { validateMdeStrict } from '../../../packages/artistique/src/index.ts';
import { apiRequest, compactJson, useProgramTools } from './client.ts';
import { questionsFor } from './skills-loader.ts';

const run = promisify(execFile);
const TEXT = /\.(json|mdsl|tsx?|jsx|wgsl|glsl|css|html|svg|md|txt|srt|csv)$/i;
const COPY = /\.(png|jpe?g|webp|svg|mp4|webm|mov|mp3|wav|ogg|m4a|glb|json|csv|txt|srt)$/i;
const PICTURE: Record<string, string> = { '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.webp': 'image/webp' };
const MAX_TEXT = 60_000;

type Content = { type: 'text'; text: string } | { type: 'image'; data: string; mimeType: string };
const text = (x: unknown): Content => ({ type: 'text', text: compactJson(x) });
export const picture = (file: string): Content => ({ type: 'image', data: fs.readFileSync(file).toString('base64'), mimeType: PICTURE[path.extname(file).toLowerCase()]! });
/** An answer, or the reason of the refusal in words: never a stack. */
const answer = async (work: () => Promise<Content[]>) => {
  try { return { content: await work() }; } catch (e) {
    const err = e as Error & { stderr?: string; killed?: boolean };
    if (err.killed) return { content: [text({ ok: false, error: `Stopped after ${PATIENCE / 60_000} minutes, at this point: ${lastWords(err.stderr) || 'the browser had not started'}. The film may be right: try again with one scene (scenes) and two moments (at). get_system_metrics says whether the computer is busy.` })], isError: true };
    const said = (err.stderr?.trim() || err.message).split(/\r?\n/).filter((l) => !/^\s+at /.test(l)).join('\n');
    const closed = /fetch failed|aborted/i.test(said);
    return { content: [text({ ok: false, error: closed ? 'Motion Studio is not running. Start it, then try again.' : said.slice(-1500) })], isError: true };
  }
};

/** How long a preview may take before it is stopped. */
const PATIENCE = 180_000;
const lastWords = (said?: string) => said?.trim().split(/\r?\n/).filter((l) => !/^\s+at /.test(l)).pop()?.slice(0, 200);

const inside = (root: string, file: string) => { const r = path.relative(root, file); return r !== '' && !r.startsWith('..') && !path.isAbsolute(r); };
/** The folder of a project, from its id or its full path. A path must be in the workspace. */
export async function folderOf(project: string): Promise<string> {
  await useProgramTools();
  if (!path.isAbsolute(project)) return (await apiRequest<{ path: string }>(`/api/films/${encodeURIComponent(project)}`)).path;
  const { path: workspace } = await apiRequest<{ path: string }>('/api/film-workspace');
  if (!fs.existsSync(project) || !inside(fs.realpathSync(workspace), fs.realpathSync(project))) throw new Error(`Not a project of the workspace: ${project}`);
  return path.resolve(project);
}
/** A file of the project; a link that leads out is refused. */
export function fileIn(root: string, name: string): string {
  const file = path.resolve(root, name);
  if (path.isAbsolute(name) || !inside(root, file)) throw new Error(`The path must stay in the project: ${name}`);
  let there = file;
  while (!fs.existsSync(there)) there = path.dirname(there);
  const real = fs.realpathSync(there);
  if (real !== fs.realpathSync(root) && !inside(fs.realpathSync(root), real)) throw new Error(`The path must stay in the project: ${name}`);
  return file;
}

interface Change { path: string; content?: string; from?: string; edits?: { old: string; new: string }[] }
/** All or nothing: every change is prepared before the first is written. What is replaced is kept in tmp/avant/. */
export function writeFiles(root: string, changes: Change[]): string[] {
  const ready = changes.map((c) => {
    const file = fileIn(root, c.path);
    if (/^sorties[\\/]/i.test(path.relative(root, file))) throw new Error(`${c.path}: sorties/ belongs to the renders`);
    if ([c.content, c.from, c.edits].filter((x) => x !== undefined).length !== 1) throw new Error(`${c.path}: give one of content, edits, from`);
    if (c.from !== undefined) {
      if (!COPY.test(c.from) || path.extname(c.from).toLowerCase() !== path.extname(file).toLowerCase()) throw new Error(`${c.path}: only media and data files can be copied, with the same extension`);
      if (!path.isAbsolute(c.from) || !fs.existsSync(c.from)) throw new Error(`${c.path}: file not found: ${c.from}`);
      return { file, name: c.path, data: fs.readFileSync(c.from) };
    }
    if (!TEXT.test(file)) throw new Error(`${c.path}: not a text file a film can use`);
    if (c.content !== undefined) return { file, name: c.path, data: c.content };
    if (!fs.existsSync(file)) throw new Error(`${c.path}: nothing to edit, the file does not exist`);
    let now = fs.readFileSync(file, 'utf8');
    for (const e of c.edits!) {
      const times = e.old ? now.split(e.old).length - 1 : 0;
      if (times !== 1) throw new Error(`${c.path}: "${e.old.slice(0, 60)}" is there ${times} times, it must be there once`);
      now = now.replace(e.old, () => e.new);
    }
    return { file, name: c.path, data: now };
  });
  for (const r of ready) {
    if (fs.existsSync(r.file)) {
      const kept = path.join(root, 'tmp', 'avant', path.relative(root, r.file));
      fs.mkdirSync(path.dirname(kept), { recursive: true });
      fs.copyFileSync(r.file, kept);
    }
    fs.mkdirSync(path.dirname(r.file), { recursive: true });
    fs.writeFileSync(r.file, r.data);
  }
  return ready.map((r) => r.name);
}

type Made = { film: unknown; told?: { film: unknown; source: string } };
const readJson = <T>(file: string): T | undefined => { try { return JSON.parse(fs.readFileSync(file, 'utf8')) as T; } catch { return undefined; } };

/** What changed from one film to the other, said by its place: `scenes[1].durationSec: 3 → 5`. */
export function changesOf(before: unknown, after: unknown, at = ''): string[] {
  if (isDeepStrictEqual(before, after)) return [];
  const short = (x: unknown) => { const s = JSON.stringify(x) ?? 'nothing'; return s.length > 160 ? `${s.slice(0, 160)}…` : s; };
  const open = (x: unknown): x is Record<string, unknown> => typeof x === 'object' && x !== null;
  const list = Array.isArray(before) && Array.isArray(after);
  // A scene added, removed or moved shifts all the others: the new order says it in one line.
  const ids = (x: unknown) => (x as { id?: unknown }[]).map((s) => s?.id);
  if (list && at === 'scenes' && !isDeepStrictEqual(ids(before), ids(after))) {
    const kept = (after as { id?: unknown }[]).flatMap((s) => { const was = (before as { id?: unknown }[]).find((b) => b?.id === s?.id); return was ? changesOf(was, s, `scenes["${String(s.id)}"]`) : [`scenes["${String(s?.id)}"], new: ${short(s)}`]; });
    return [`the scenes are now, in this order: ${ids(after).join(', ')}`, ...kept];
  }
  if (!open(before) || !open(after) || Array.isArray(before) !== Array.isArray(after)) return [`${at}: ${short(before)} → ${short(after)}`];
  return [...new Set([...Object.keys(before), ...Object.keys(after)])].flatMap((k) => changesOf(before[k], after[k], Array.isArray(before) ? `${at}[${k}]` : at ? `${at}.${k}` : k));
}

/**
 * The person may have changed film.json in the window since it was last made: their work is never written over.
 * It is told once film.mdsl would undo it, and until film.mdsl has been written again. Returns the changes, or null when the way is free.
 */
function handChanges(root: string, source: string, film: unknown): string[] | null {
  const [target, note] = [path.join(root, 'film.json'), path.join(root, 'tmp', 'film.mdsl.json')];
  const now = readJson<unknown>(target);
  const made = readJson<Made>(note);
  if (now !== undefined && !isDeepStrictEqual(now, film) && !isDeepStrictEqual(now, made?.film)) {
    const kept = path.join(root, 'tmp', 'avant', 'film.json');
    fs.mkdirSync(path.dirname(kept), { recursive: true });
    fs.copyFileSync(target, kept);
    const answered = made?.told && isDeepStrictEqual(made.told.film, now) && made.told.source !== source;
    if (made && !answered) {
      fs.writeFileSync(note, JSON.stringify({ film: made.film, told: { film: now, source } }));
      return changesOf(made.film, now);
    }
  }
  fs.mkdirSync(path.dirname(note), { recursive: true });
  fs.writeFileSync(note, JSON.stringify({ film }));
  return null;
}

/**
 * A film written in the MDE language: film.mdsl is the source, film.json is made from it by the program.
 * Returns what is wrong in film.mdsl, line by line, or null when film.json is up to date (or there is no film.mdsl).
 */
export async function compileFilm(root: string): Promise<Record<string, unknown> | null> {
  const source = path.join(root, 'film.mdsl');
  if (!fs.existsSync(source)) return null;
  type Diagnostic = { severity: string; code: string; message: string; suggestion?: string; explain?: string; file: string; line: number; col: number };
  const made = await apiRequest<{ ok: boolean; film: unknown; diagnostics: Diagnostic[]; checks?: Diagnostic[] }>(
    '/api/langage/compile', { method: 'POST', body: JSON.stringify({ path: source, lang: 'en' }) });
  const say = (level: string) => made.diagnostics.filter((d) => d.severity === level).map((d) => `${d.file}:${d.line}:${d.col} ${d.message}${d.suggestion ? ` → ${d.suggestion}` : ''}`);
  // The rule behind each kind of error, once: a small model corrects without reading the whole guide.
  const rules = [...new Map(made.diagnostics.filter((d) => d.severity === 'error' && d.explain).map((d) => [d.code, `${d.code}: ${d.explain}`])).values()].slice(0, 4);
  if (!made.ok) return { ok: false, errors: say('error').slice(0, 12), ...(say('warning').length ? { warnings: say('warning').slice(0, 6) } : {}), ...(rules.length ? { rules } : {}), next: made.diagnostics.some((d) => d.code === 'promesse-non-tenue') ? 'A promise of the person is not kept: change the film, never film.promises.mdsl.' : 'Correct film.mdsl at these lines. If an error is unclear: get_skill "mde/film-mdsl", the section "Start here".' };
  const byHand = handChanges(root, fs.readFileSync(source, 'utf8'), made.film);
  if (byHand) return { ok: false, errors: ['The person changed the film in the window since film.mdsl was last compiled. Nothing was written over.'], changed: byHand.slice(0, 20), next: 'Write these changes in film.mdsl, then send it: film.json follows. Drop one only if the person asks for it. The film as they left it is kept in tmp/avant/film.json.' };
  fs.writeFileSync(path.join(root, 'film.json'), `${JSON.stringify(made.film, null, 1)}\n`);
  // What the render will refuse, at its line of film.mdsl (checked in Rust; film.json is still checked by validate.ts).
  const blocking = (made.checks ?? []).filter((d) => d.severity === 'error');
  const at = blocking.map((d) => `${d.file}:${d.line} ${d.code}`).slice(0, 12);
  const why = [...new Map(blocking.filter((d) => d.explain).map((d) => [d.code, `${d.code}: ${d.explain}`])).values()].slice(0, 4);
  const extra = { ...(at.length ? { at } : {}), ...(why.length ? { rules: why } : {}) };
  return say('warning').length || at.length ? { ...(say('warning').length ? { warnings: say('warning').slice(0, 6) } : {}), ...extra } : null;
}

/** film.json is made from film.mdsl when there is one: a change goes to film.mdsl, or it would be lost.
 * film.promises.mdsl holds the promises of the person: the AI never writes it. */
export function refuseHandEditOfMadeFilm(root: string, names: string[]): void {
  if (names.some((n) => /\.promises\.mdsl$/i.test(path.normalize(n).trim()))) {
    throw new Error('film.promises.mdsl holds the promises of the person: never write it. Say in your answer which promise you would add or change, and why; the person writes it.');
  }
  if (fs.existsSync(path.join(root, 'film.mdsl')) && names.some((n) => path.normalize(n) === 'film.json')) {
    throw new Error('film.json is made from film.mdsl in this project: change film.mdsl instead, film.json follows.');
  }
}

/** Compiles film.mdsl when there is one, then says what prevents film.json from being drawn. */
export async function checkSource(root: string): Promise<Record<string, unknown>> {
  const lang = await compileFilm(root);
  if (lang && lang.ok === false) return lang;
  const film = checkFilm(root);
  const warned = lang?.warnings ? { ...film, warnings: [...(lang.warnings as string[]), ...((film.warnings as string[]) ?? [])] } : film;
  // validate.ts decides; film.mdsl gives the lines where to correct it.
  return film.ok === false && lang?.at
    ? { ...warned, at: lang.at, ...(lang.rules ? { rules: lang.rules } : {}), next: 'Correct film.mdsl at these lines: film.json follows.' }
    : warned;
}

/** What prevents film.json from being drawn, said shortly. */
export function checkFilm(root: string): Record<string, unknown> {
  const file = path.join(root, 'film.json');
  if (!fs.existsSync(file)) return { ok: false, errors: ['film.json is missing'] };
  let spec: Parameters<typeof validateMdeStrict>[0];
  try { spec = JSON.parse(fs.readFileSync(file, 'utf8')); } catch (e) { return { ok: false, errors: [`film.json: ${(e as Error).message}`] }; }
  if (!/^mde\/v[567]$/.test(String(spec.$schema))) return { ok: null, next: 'Check this kind of film with film_check.' };
  const r = validateMdeStrict(spec, { baseDir: root });
  const say = (level: string) => r.issues.filter((i) => i.severity === level).map((i) => `${i.sceneId ? `${i.sceneId}: ` : ''}${i.message}${i.suggestion ? ` → ${i.suggestion}` : ''}`);
  const warnings = r.issues.filter((i) => i.severity !== 'error').map((i) => `${i.sceneId ? `${i.sceneId}: ` : ''}${i.message}`);
  return { ok: r.ok, seconds: r.totalDurationSec, ...(r.ok ? {} : { errors: say('error').slice(0, 12) }), ...(warnings.length ? { warnings: warnings.slice(0, 6) } : {}) };
}

/** The seconds of twelve pictures that follow each other, at the pace of the film. */
export function strip(root: string, sec: number): number[] {
  const { fps, direction } = JSON.parse(fs.readFileSync(path.join(root, 'film.json'), 'utf8')) as { fps?: number; direction?: { fps?: number } };
  const pace = fps ?? direction?.fps ?? 30;
  const first = Math.max(0, Math.round(sec * pace) - 5);
  return Array.from({ length: 12 }, (_, i) => (first + i) / pace);
}

/** A picture 960 wide at most: enough to judge it, three times lighter to read. */
export async function light(file: string): Promise<Content> {
  const out = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'mde-image-')), 'image.jpg');
  try {
    await useProgramTools().catch(() => {});
    await run('ffmpeg', ['-v', 'error', '-y', '-i', file, '-vf', "scale='min(960,iw)':-2", '-frames:v', '1', '-q:v', '3', out], { timeout: 30_000 });
    return picture(out);
  } catch { return picture(file); } finally { fs.rmSync(path.dirname(out), { recursive: true, force: true }); }
}

/** Twelve moments of a finished video in one light picture. */
export async function sheetOf(video: string): Promise<Content> {
  const { stdout } = await run('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', video]);
  const out = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'mde-planche-')), 'planche.jpg');
  await run('ffmpeg', ['-v', 'error', '-y', '-i', video, '-vf', `fps=${12 / Number.parseFloat(stdout)},scale=480:-2,tile=4x3:padding=6`, '-frames:v', '1', '-q:v', '4', out], { timeout: 120_000 });
  const seen = picture(out);
  fs.rmSync(path.dirname(out), { recursive: true, force: true });
  return seen;
}

/** Items of the atelier that film.json really shows: a copied one that no scene names served nothing. */
export function atelierItemsOf(root: string): string[] {
  const dir = path.join(root, 'atelier');
  if (!fs.existsSync(dir)) return [];
  const film = fs.readFileSync(path.join(root, 'film.json'), 'utf8');
  const code = fs.readdirSync(root).filter((f) => /\.(tsx?|jsx)$/.test(f)).map((f) => fs.readFileSync(path.join(root, f), 'utf8')).join('\n');
  return fs.readdirSync(dir).filter((id) => film.includes(`"${id}"`) || code.includes(`atelier/${id}/`));
}

/** A copy light enough to send. The size decides the bitrate; two passes keep it honest. */
export async function shareCopy(root: string, name: string | undefined, megabytes: number): Promise<Record<string, unknown>> {
  await useProgramTools();
  const dir = path.join(root, 'sorties');
  const made = fs.existsSync(dir) ? fs.readdirSync(dir).filter((f) => f.endsWith('.mp4')).sort((a, b) => fs.statSync(path.join(dir, b)).mtimeMs - fs.statSync(path.join(dir, a)).mtimeMs) : [];
  const wanted = name ?? made[0];
  if (!wanted || !made.includes(path.basename(wanted))) throw new Error(made.length ? `Not in sorties/: ${wanted}. There: ${made.join(', ')}` : 'No finished video yet: render the project first');
  const from = path.join(dir, path.basename(wanted));
  const size = fs.statSync(from).size;
  if (size <= megabytes * 1e6) return { video: from, megabytes: Math.round(size / 1e5) / 10, note: 'Already light enough: nothing was made' };
  const { stdout } = await run('ffprobe', ['-v', 'error', '-show_entries', 'format=duration:stream=height', '-select_streams', 'v:0', '-of', 'json', from]);
  const seen = JSON.parse(stdout) as { format: { duration: string }; streams: { height: number }[] };
  let kbps = Math.floor((megabytes * 8000 * 0.96) / Number(seen.format.duration)) - 128;
  if (kbps < 250) throw new Error(`${megabytes} MB is too little for ${Math.round(Number(seen.format.duration))} s: ask for ${Math.ceil(((250 + 128) * Number(seen.format.duration)) / 7680)} MB at least`);
  // Few bits for many pixels make blocks: a smaller clean picture is better.
  const short = kbps < 2500 && seen.streams[0]!.height >= 1080;
  const folder = path.join(root, 'partage');
  fs.mkdirSync(folder, { recursive: true });
  const out = path.join(folder, `${path.parse(from).name}-${megabytes}mo.mp4`);
  const log = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'mde-partage-')), 'passe');
  const common = () => ['-v', 'error', '-y', '-i', from, ...(short ? ['-vf', 'scale=-2:720:flags=lanczos'] : []), '-c:v', 'libx264', '-preset', 'medium', '-b:v', `${kbps}k`, '-maxrate', `${Math.round(kbps * 1.8)}k`, '-bufsize', `${kbps * 2}k`, '-pix_fmt', 'yuv420p', '-passlogfile', log];
  try {
    await run('ffmpeg', [...common(), '-pass', '1', '-an', '-f', 'null', '-'], { timeout: 600_000 });
    // A mailbox refuses what is over its limit, even by little: drawn again a little lighter when it is.
    for (let turn = 0; turn < 3; turn++) {
      await run('ffmpeg', [...common(), '-pass', '2', '-c:a', 'aac', '-b:a', '128k', '-movflags', '+faststart', out], { timeout: 600_000 });
      const got = fs.statSync(out).size;
      if (got <= megabytes * 1e6) break;
      kbps = Math.floor(kbps * ((megabytes * 1e6) / got) * 0.96);
    }
  } finally { fs.rmSync(path.dirname(log), { recursive: true, force: true }); }
  return { video: out, megabytes: Math.round(fs.statSync(out).size / 1e5) / 10, ...(short ? { note: '720 lines high, to stay clean at this size' } : {}) };
}

export function registerProjectFiles(server: McpServer, repo: string): void {
  const project = z.string().min(1).describe('Id of the project, or full path of its folder');

  server.tool('project_write', 'Write the files of a project: film.json (or film.mdsl, the shorter MDE language: get_skill "mde/film-mdsl"), components, data, notes. Send all of them in one call; the answer says what is wrong in the film, with the line for film.mdsl. When film.mdsl exists, film.json is made from it: change film.mdsl. To change a file, prefer edits: only the words that change. To bring a picture, a voice or data from this computer, give from.', {
    project,
    files: z.array(z.object({
      path: z.string().min(1).describe('In the project: film.json or film.mdsl, enseigne.tsx, donnees/ventes.json, medias/rue.jpg'),
      content: z.string().max(400_000).optional().describe('The whole file'),
      edits: z.array(z.object({ old: z.string().min(1), new: z.string() })).max(60).optional().describe('Exact text to replace, there once in the file'),
      from: z.string().optional().describe('Full path of a media or data file to copy'),
    })).min(1).max(40),
  }, ({ project, files }) => answer(async () => {
    const root = await folderOf(project);
    refuseHandEditOfMadeFilm(root, files.map((f) => f.path));
    const written = writeFiles(root, files);
    return [text({ written, film: await checkSource(root) })];
  }));

  server.tool('project_read', 'Read a file of a project. A picture is returned as a picture, light enough to be looked at; full: true gives it whole, three times heavier, for a doubt on a detail.', { project, path: z.string().min(1), full: z.boolean().optional() }, ({ project, path: name, full }) => answer(async () => {
    const file = fileIn(await folderOf(project), name);
    if (PICTURE[path.extname(file).toLowerCase()]) {
      if (fs.statSync(file).size > 6_000_000) throw new Error(`${name}: picture too heavy to look at`);
      return [full ? picture(file) : await light(file)];
    }
    if (!TEXT.test(file)) throw new Error(`${name}: neither text nor picture`);
    const all = fs.readFileSync(file, 'utf8');
    return [{ type: 'text', text: all.length > MAX_TEXT ? `${all.slice(0, MAX_TEXT)}\n[cut: ${all.length} characters]` : all }];
  }));

  server.tool('project_preview', 'See the film before rendering it: checks film.json, draws the moments you ask, and returns them as one light picture, one scene after the other, with the questions a director would ask. Fix everything you see in one project_write, then look again.', {
    project,
    at: z.array(z.number().min(0)).min(1).max(8).optional().describe('Seconds inside each scene; by default one moment per scene'),
    scenes: z.array(z.string().min(1)).optional().describe('Ids of the scenes to look at; all by default'),
    around: z.object({ scene: z.string().min(1), sec: z.number().min(0) }).optional().describe('To judge a movement: twelve pictures in a row, at the pace of the film, around this second of this scene'),
  }, ({ project, at, scenes, around }) => answer(async () => {
    const root = await folderOf(project);
    const film = await checkSource(root);
    if (film.ok !== true) return [text({ ok: false, film })];
    if (around) { scenes = [around.scene]; at = strip(root, around.sec); }
    const { stdout } = await run(process.execPath, ['--experimental-strip-types', '--no-warnings', path.join(repo, 'scripts', 'render-artistique.mjs'),
      '--spec', path.join(root, 'film.json'), '--preview-only', '--preview-dir', path.join(root, 'tmp', 'apercu'),
      ...(process.env.MDE_CACHE_DIR ? ['--cache-dir', path.join(process.env.MDE_CACHE_DIR, '..', 'scenes-web')] : []),
      ...(at ? ['--preview-at', at.map((s) => Number(s.toFixed(4))).join(',')] : []), ...(scenes?.length ? ['--only-scenes', scenes.join(',')] : [])], { cwd: repo, timeout: PATIENCE, maxBuffer: 20e6 });
    const made = JSON.parse(stdout.trim().split(/\r?\n/).pop()!) as { sheet?: string; columns?: number; shots: { scene: string; t: number; file: string }[] };
    if (!made.sheet) throw new Error('The preview made no picture');
    return [text({ film, columns: made.columns, shots: made.shots.map((s) => `${s.scene} ${s.t}s ${path.relative(root, s.file).replaceAll('\\', '/')}`) }), picture(made.sheet), { type: 'text', text: around ? 'Twelve pictures in a row. Does the movement read? A jump, a stop, an uneven gap between two pictures are corrected here.' : questionsFor(root) }];
  }));
}
