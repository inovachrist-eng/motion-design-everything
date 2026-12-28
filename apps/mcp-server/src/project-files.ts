/**
 * The files of a project, for an AI that has neither the code nor a terminal: write, read, look.
 * Everything stays inside the project folder.
 */
import { execFile } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { promisify } from 'node:util';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';
import { validateMdeStrict } from '../../../packages/artistique/src/index.ts';
import { apiRequest, compactJson, useProgramTools } from './client.ts';
import { questionsFor } from './skills-loader.ts';

const run = promisify(execFile);
const TEXT = /\.(json|tsx?|jsx|css|html|svg|md|txt|srt|csv)$/i;
const COPY = /\.(png|jpe?g|webp|svg|mp4|webm|mov|mp3|wav|ogg|m4a|glb|json|csv|txt|srt)$/i;
const PICTURE: Record<string, string> = { '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.webp': 'image/webp' };
const MAX_TEXT = 60_000;

type Content = { type: 'text'; text: string } | { type: 'image'; data: string; mimeType: string };
const text = (x: unknown): Content => ({ type: 'text', text: compactJson(x) });
const picture = (file: string): Content => ({ type: 'image', data: fs.readFileSync(file).toString('base64'), mimeType: PICTURE[path.extname(file).toLowerCase()]! });
/** An answer, or the reason of the refusal in words: never a stack. */
const answer = async (work: () => Promise<Content[]>) => {
  try { return { content: await work() }; } catch (e) {
    const err = e as Error & { stderr?: string; killed?: boolean };
    if (err.killed) return { content: [text({ ok: false, error: 'The computer is overloaded: this took too long and was stopped. Nothing is wrong in the film. Try again, with one or two scenes.' })], isError: true };
    const said = (err.stderr?.trim() || err.message).split(/\r?\n/).filter((l) => !/^\s+at /.test(l)).join('\n');
    const closed = /fetch failed|aborted/i.test(said);
    return { content: [text({ ok: false, error: closed ? 'Motion Studio is not running. Start it, then try again.' : said.slice(-1500) })], isError: true };
  }
};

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

/** Twelve moments of a finished video in one light picture. */
export async function sheetOf(video: string): Promise<Content> {
  const { stdout } = await run('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', video]);
  const out = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'mde-planche-')), 'planche.jpg');
  await run('ffmpeg', ['-v', 'error', '-y', '-i', video, '-vf', `fps=${12 / Number.parseFloat(stdout)},scale=480:-2,tile=4x3:padding=6`, '-frames:v', '1', '-q:v', '4', out], { timeout: 120_000 });
  const seen = picture(out);
  fs.rmSync(path.dirname(out), { recursive: true, force: true });
  return seen;
}

export function registerProjectFiles(server: McpServer, repo: string): void {
  const project = z.string().min(1).describe('Id of the project, or full path of its folder');

  server.tool('project_write', 'Write the files of a project: film.json, components, data, notes. Send all of them in one call; the answer says what is wrong in film.json. To change a file, prefer edits: only the words that change. To bring a picture, a voice or data from this computer, give from.', {
    project,
    files: z.array(z.object({
      path: z.string().min(1).describe('In the project: film.json, enseigne.tsx, donnees/ventes.json, medias/rue.jpg'),
      content: z.string().max(400_000).optional().describe('The whole file'),
      edits: z.array(z.object({ old: z.string().min(1), new: z.string() })).max(60).optional().describe('Exact text to replace, there once in the file'),
      from: z.string().optional().describe('Full path of a media or data file to copy'),
    })).min(1).max(40),
  }, ({ project, files }) => answer(async () => {
    const root = await folderOf(project);
    return [text({ written: writeFiles(root, files), film: checkFilm(root) })];
  }));

  server.tool('project_read', 'Read a file of a project. A picture is returned as a picture.', { project, path: z.string().min(1) }, ({ project, path: name }) => answer(async () => {
    const file = fileIn(await folderOf(project), name);
    if (PICTURE[path.extname(file).toLowerCase()]) {
      if (fs.statSync(file).size > 6_000_000) throw new Error(`${name}: picture too heavy to look at`);
      return [picture(file)];
    }
    if (!TEXT.test(file)) throw new Error(`${name}: neither text nor picture`);
    const all = fs.readFileSync(file, 'utf8');
    return [{ type: 'text', text: all.length > MAX_TEXT ? `${all.slice(0, MAX_TEXT)}\n[cut: ${all.length} characters]` : all }];
  }));

  server.tool('project_preview', 'See the film before rendering it: checks film.json, draws the moments you ask, and returns them as one light picture, one scene after the other, with the questions a director would ask. Fix everything you see in one project_write, then look again.', {
    project,
    at: z.array(z.number().min(0)).min(1).max(8).optional().describe('Seconds inside each scene; by default one moment per scene'),
    scenes: z.array(z.string().min(1)).optional().describe('Ids of the scenes to look at; all by default'),
  }, ({ project, at, scenes }) => answer(async () => {
    const root = await folderOf(project);
    const film = checkFilm(root);
    if (film.ok !== true) return [text({ ok: false, film })];
    const { stdout } = await run(process.execPath, ['--experimental-strip-types', '--no-warnings', path.join(repo, 'scripts', 'render-artistique.mjs'),
      '--spec', path.join(root, 'film.json'), '--preview-only', '--preview-dir', path.join(root, 'tmp', 'apercu'),
      ...(process.env.MDE_CACHE_DIR ? ['--cache-dir', path.join(process.env.MDE_CACHE_DIR, '..', 'scenes-web')] : []),
      ...(at ? ['--preview-at', at.join(',')] : []), ...(scenes?.length ? ['--only-scenes', scenes.join(',')] : [])], { cwd: repo, timeout: 180_000, maxBuffer: 20e6 });
    const made = JSON.parse(stdout.trim().split(/\r?\n/).pop()!) as { sheet?: string; columns?: number; shots: { scene: string; t: number; file: string }[] };
    if (!made.sheet) throw new Error('The preview made no picture');
    return [text({ film, columns: made.columns, shots: made.shots.map((s) => `${s.scene} ${s.t}s ${path.relative(root, s.file).replaceAll('\\', '/')}`) }), picture(made.sheet), { type: 'text', text: questionsFor(root) }];
  }));
}
