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
import { filmSound } from './film-sound.ts';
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

/** What a project without its film.mdsl is told: an old film in JSON is named, never read. */
export const missing = (root: string) => (fs.existsSync(path.join(root, 'film.json'))
  ? 'This project has no film.mdsl. Its film.json is not read: write the film in film.mdsl, in the MDE language (get_skill "mde/film-mdsl").'
  : 'This project has no film.mdsl yet: write it with project_write, in the MDE language (get_skill "mde/film-mdsl").');

/**
 * film.mdsl is the film; the program compiles it, and makes the film.json the engine reads.
 * Returns what is wrong in film.mdsl, line by line, or null when nothing is.
 */
export async function compileFilm(root: string): Promise<Record<string, unknown> | null> {
  const source = path.join(root, 'film.mdsl');
  if (!fs.existsSync(source)) return { ok: false, errors: [missing(root)] };
  type Diagnostic = { severity: string; code: string; message: string; suggestion?: string; explain?: string; file: string; line: number; col: number };
  const made = await apiRequest<{ ok: boolean; made?: string | null; diagnostics: Diagnostic[]; checks?: Diagnostic[] }>(
    '/api/langage/compile', { method: 'POST', body: JSON.stringify({ path: source, lang: 'en' }) });
  const say = (level: string) => made.diagnostics.filter((d) => d.severity === level).map((d) => `${d.file}:${d.line}:${d.col} ${d.message}${d.suggestion ? ` → ${d.suggestion}` : ''}`);
  // The rule behind each kind of error, once: a small model corrects without reading the whole guide.
  const rules = [...new Map(made.diagnostics.filter((d) => d.severity === 'error' && d.explain).map((d) => [d.code, `${d.code}: ${d.explain}`])).values()].slice(0, 4);
  if (!made.ok) return { ok: false, errors: say('error').slice(0, 12), ...(say('warning').length ? { warnings: say('warning').slice(0, 6) } : {}), ...(rules.length ? { rules } : {}), next: made.diagnostics.some((d) => d.code === 'promise-broken') ? 'A promise of the person is not kept: change the film, never film.promises.mdsl.' : 'Correct film.mdsl at these lines. If an error is unclear: get_skill "mde/film-mdsl", the section "Start here".' };
  if (!made.made) return { ok: false, errors: ['The Motion Studio that answers is older than this server: it does not prepare the film for its engine. Ask the person to update Motion Studio, then to start it again.'] };
  // What the render will refuse, at its line of film.mdsl (checked in Rust; validate.ts still checks the film).
  const blocking = (made.checks ?? []).filter((d) => d.severity === 'error');
  const at = blocking.map((d) => `${d.file}:${d.line} ${d.code}`).slice(0, 12);
  const why = [...new Map(blocking.filter((d) => d.explain).map((d) => [d.code, `${d.code}: ${d.explain}`])).values()].slice(0, 4);
  const extra = { ...(at.length ? { at } : {}), ...(why.length ? { rules: why } : {}) };
  return say('warning').length || at.length ? { ...(say('warning').length ? { warnings: say('warning').slice(0, 6) } : {}), ...extra } : null;
}

/** Whether a filename is generated by Motion Studio and must never be read or written by an AI. */
export function isProgramFile(name: string): boolean {
  // Windows forgets the dots and the spaces at the end of a name, and what follows `:` is an ADS stream.
  const base = path.basename(name).split(':')[0]!.trimEnd().replace(/[ .]+$/, '').toLowerCase();
  return base === 'film.json' || base.endsWith('.film.json')
    || base === '.film.json.sha256' || (base.startsWith('.') && base.endsWith('.film.json.sha256'))
    || (base.endsWith('.json') && (base.startsWith('film.old-') || base.includes('.film.old-')));
}

/** Runs `tsc --noEmit` on written `.ts`/`.tsx` files when TypeScript is available (no network, fast local check). */
export async function typecheckWrittenTs(root: string, written: string[], repoRoot?: string): Promise<string[]> {
  const tsFiles = written
    .filter((rel) => /\.(tsx?|mts|cts)$/i.test(rel) && !rel.endsWith('.d.ts'))
    .map((rel) => path.join(root, rel))
    .filter((abs) => fs.existsSync(abs));
  if (!tsFiles.length) return [];
  const tscCandidates = [
    ...(repoRoot ? [path.join(repoRoot, 'node_modules', 'typescript', 'bin', 'tsc')] : []),
    path.join(process.cwd(), 'node_modules', 'typescript', 'bin', 'tsc'),
  ];
  const tscBin = tscCandidates.find((p) => fs.existsSync(p));
  if (!tscBin) return [];
  try {
    await run(process.execPath, [
      tscBin,
      '--noEmit',
      '--skipLibCheck',
      '--jsx', 'react-jsx',
      '--moduleResolution', 'bundler',
      '--module', 'esnext',
      '--target', 'es2022',
      '--strict', 'false',
      '--allowJs',
      ...tsFiles,
    ], { cwd: root, timeout: 30_000, maxBuffer: 4e6 });
    return [];
  } catch (err) {
    const out = `${(err as { stdout?: string }).stdout ?? ''}\n${(err as { stderr?: string }).stderr ?? ''}`;
    const lines = out
      .split(/\r?\n/)
      .map((l) => l.trim())
      .filter((l) => l && /error TS\d+/.test(l))
      .slice(0, 12);
    return lines.length ? lines : [];
  }
}

/** What an AI never writes: film.json, which the program makes, and the promises, which are the person's. */
export function refuseWhatIsNotWritten(names: string[]): void {
  // Windows forgets the dots and the spaces at the end of a name, and what follows `:` is an ADS stream.
  const said = names.map((n) => path.basename(path.normalize(n)).split(':')[0]!.toLowerCase().replace(/[ .]+$/, ''));
  if (said.some((n) => n.endsWith('.promises.mdsl'))) {
    throw new Error('film.promises.mdsl holds the promises of the person: never write it. Say in your answer which promise you would add or change, and why; the person writes it.');
  }
  // The same names as is_made in crates/ms-films/src/source.rs: what the program makes and keeps for itself.
  if (names.some((n, i) => isProgramFile(n) || said[i]!.endsWith('.mde.json'))) {
    throw new Error('A film is written in film.mdsl, in the MDE language: JSON is refused, and film.json is made by the program. get_skill "mde/film-mdsl" says how to write it.');
  }
}

/** Compiles film.mdsl, then says what prevents the film from being drawn. */
export async function checkSource(root: string): Promise<Record<string, unknown>> {
  const lang = await compileFilm(root);
  if (lang && lang.ok === false) return lang;
  const film = checkFilm(root);
  const warned = lang?.warnings ? { ...film, warnings: [...(lang.warnings as string[]), ...((film.warnings as string[]) ?? [])] } : film;
  // validate.ts decides; film.mdsl gives the lines where to correct it.
  return film.ok === false && lang?.at
    ? { ...warned, at: lang.at, ...(lang.rules ? { rules: lang.rules } : {}), next: 'Correct film.mdsl at these lines.' }
    : warned;
}

/** What prevents a compiled film from being drawn, said shortly. */
function checkFilm(root: string): Record<string, unknown> {
  const file = path.join(root, 'film.json');
  if (!fs.existsSync(file)) return { ok: false, errors: [missing(root)] };
  let spec: Parameters<typeof validateMdeStrict>[0];
  try { spec = JSON.parse(fs.readFileSync(file, 'utf8')); } catch (e) { return { ok: false, errors: [`The compiled film cannot be read: ${(e as Error).message}`] }; }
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

/** Items of the atelier that the film really shows: a copied one that no scene names served nothing. */
export function atelierItemsOf(root: string): string[] {
  const dir = path.join(root, 'atelier');
  if (!fs.existsSync(dir)) return [];
  const parts: string[] = [];
  for (const name of ['film.mdsl', 'film.json']) {
    const file = path.join(root, name);
    if (fs.existsSync(file)) parts.push(fs.readFileSync(file, 'utf8'));
  }
  const skip = new Set(['atelier', 'tmp', 'sorties', 'partage', 'node_modules', '.git']);
  const walk = (folder: string, depth: number) => {
    if (depth > 3) return;
    for (const entry of fs.readdirSync(folder, { withFileTypes: true })) {
      if (entry.isDirectory()) {
        if (!skip.has(entry.name)) walk(path.join(folder, entry.name), depth + 1);
      } else if (/\.(tsx?|jsx|wgsl)$/i.test(entry.name)) {
        parts.push(fs.readFileSync(path.join(folder, entry.name), 'utf8'));
      }
    }
  };
  walk(root, 0);
  const haystack = parts.join('\n');
  const esc = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return fs.readdirSync(dir).filter((id) => {
    if (haystack.includes(`atelier/${id}/`) || haystack.includes(`"${id}"`)) return true;
    return new RegExp(`\\b${esc(id)}\\b`).test(haystack);
  });
}

type Pt2 = [number, number];
type Polyline = { id?: string; kind: 'polygon' | 'line'; tags?: Record<string, string>; points: Pt2[] };

function rdpSimplify(points: Pt2[], tol: number): Pt2[] {
  if (tol <= 0 || points.length <= 2) return points;
  const [ax, ay] = points[0]!;
  const [bx, by] = points[points.length - 1]!;
  const dx = bx - ax;
  const dy = by - ay;
  const lenSq = dx * dx + dy * dy;
  let maxDist = -1;
  let idx = 0;
  for (let i = 1; i < points.length - 1; i++) {
    const [px, py] = points[i]!;
    const dist = lenSq === 0
      ? Math.hypot(px - ax, py - ay)
      : Math.abs(dy * px - dx * py + bx * ay - by * ax) / Math.sqrt(lenSq);
    if (dist > maxDist) { maxDist = dist; idx = i; }
  }
  if (maxDist > tol) {
    const left = rdpSimplify(points.slice(0, idx + 1), tol);
    const right = rdpSimplify(points.slice(idx), tol);
    return [...left.slice(0, -1), ...right];
  }
  return [points[0]!, points[points.length - 1]!];
}

export interface ProjectGeoResult {
  center: [number, number];
  size_m: number;
  tolerance_m: number;
  scale: number;
  count: number;
  points: number;
  polylines: Polyline[];
  wgsl: string;
}

/** Projects GeoJSON or Overpass JSON into local equirectangular metric polylines scaled to size_m. */
export function projectGeoData(
  input: unknown,
  opts: { center?: [number, number]; size_m?: number; tolerance_m?: number } = {},
): ProjectGeoResult {
  const size_m = opts.size_m ?? 20;
  const tolerance_m = opts.tolerance_m ?? 0;
  const raw: { id?: string; kind: 'polygon' | 'line'; tags?: Record<string, string>; coords: [number, number][] }[] = [];

  const pushCoords = (coords: unknown, kind: 'polygon' | 'line', id?: string, tags?: Record<string, string>) => {
    if (!Array.isArray(coords)) return;
    const pts: [number, number][] = [];
    for (const c of coords) {
      if (Array.isArray(c) && typeof c[0] === 'number' && typeof c[1] === 'number') pts.push([c[0], c[1]]);
    }
    if (pts.length >= 2) raw.push({ ...(id ? { id } : {}), kind, ...(tags ? { tags } : {}), coords: pts });
  };

  const visitGeom = (geom: Record<string, unknown> | null | undefined, id?: string, tags?: Record<string, string>) => {
    if (!geom || typeof geom !== 'object') return;
    const type = String(geom.type ?? '');
    const coords = geom.coordinates;
    if (type === 'LineString') pushCoords(coords, 'line', id, tags);
    else if (type === 'MultiLineString' && Array.isArray(coords)) coords.forEach((c) => pushCoords(c, 'line', id, tags));
    else if (type === 'Polygon' && Array.isArray(coords)) coords.forEach((ring) => pushCoords(ring, 'polygon', id, tags));
    else if (type === 'MultiPolygon' && Array.isArray(coords)) coords.forEach((poly) => Array.isArray(poly) && poly.forEach((ring) => pushCoords(ring, 'polygon', id, tags)));
  };

  const doc = (input && typeof input === 'object' ? input : {}) as Record<string, unknown>;
  if (doc.type === 'FeatureCollection' && Array.isArray(doc.features)) {
    for (const f of doc.features as Record<string, unknown>[]) {
      const id = typeof f.id === 'string' || typeof f.id === 'number' ? String(f.id) : undefined;
      const tags = f.properties && typeof f.properties === 'object' ? Object.fromEntries(Object.entries(f.properties as Record<string, unknown>).filter(([, v]) => typeof v === 'string').map(([k, v]) => [k, String(v)])) : undefined;
      visitGeom(f.geometry as Record<string, unknown>, id, tags);
    }
  } else if (doc.type === 'Feature') {
    const id = typeof doc.id === 'string' || typeof doc.id === 'number' ? String(doc.id) : undefined;
    const tags = doc.properties && typeof doc.properties === 'object' ? Object.fromEntries(Object.entries(doc.properties as Record<string, unknown>).filter(([, v]) => typeof v === 'string').map(([k, v]) => [k, String(v)])) : undefined;
    visitGeom(doc.geometry as Record<string, unknown>, id, tags);
  } else if (Array.isArray(doc.elements)) {
    for (const el of doc.elements as Record<string, unknown>[]) {
      if (!Array.isArray(el.geometry)) continue;
      const id = el.id !== undefined ? String(el.id) : undefined;
      const tags = el.tags && typeof el.tags === 'object' ? (el.tags as Record<string, string>) : undefined;
      const pts: [number, number][] = [];
      for (const p of el.geometry as Record<string, unknown>[]) {
        if (typeof p.lon === 'number' && typeof p.lat === 'number') pts.push([p.lon, p.lat]);
      }
      if (pts.length >= 2) {
        const closed = pts.length >= 4 && pts[0]![0] === pts.at(-1)![0] && pts[0]![1] === pts.at(-1)![1];
        raw.push({ ...(id ? { id } : {}), kind: closed ? 'polygon' : 'line', ...(tags ? { tags } : {}), coords: pts });
      }
    }
  } else {
    visitGeom(doc);
  }

  if (!raw.length) throw new Error('No supported LineString/Polygon/Overpass geometries found');

  let minLon = Infinity, maxLon = -Infinity, minLat = Infinity, maxLat = -Infinity;
  for (const r of raw) {
    for (const [lon, lat] of r.coords) {
      if (lon < minLon) minLon = lon;
      if (lon > maxLon) maxLon = lon;
      if (lat < minLat) minLat = lat;
      if (lat > maxLat) maxLat = lat;
    }
  }
  const center: [number, number] = opts.center ?? [(minLon + maxLon) / 2, (minLat + maxLat) / 2];
  const [lon0, lat0] = center;
  const cosLat = Math.cos((lat0 * Math.PI) / 180);
  const mPerDegLat = 111_320;
  const mPerDegLon = mPerDegLat * cosLat;

  let maxSpan = 0;
  const metric = raw.map((r) => {
    const pts: Pt2[] = r.coords.map(([lon, lat]) => {
      const x = (lon - lon0) * mPerDegLon;
      const y = (lat - lat0) * mPerDegLat;
      if (Math.abs(x) * 2 > maxSpan) maxSpan = Math.abs(x) * 2;
      if (Math.abs(y) * 2 > maxSpan) maxSpan = Math.abs(y) * 2;
      return [x, y];
    });
    return { ...r, pts };
  });
  const scale = maxSpan > 0 ? size_m / maxSpan : 1;
  const round3 = (n: number) => Math.round(n * 1000) / 1000;
  const polylines: Polyline[] = metric.map((r) => {
    const scaled: Pt2[] = r.pts.map(([x, y]) => [round3(x * scale), round3(y * scale)]);
    const simplified = tolerance_m > 0 ? rdpSimplify(scaled, tolerance_m) : scaled;
    return { ...(r.id ? { id: r.id } : {}), kind: r.kind, ...(r.tags ? { tags: r.tags } : {}), points: simplified };
  });

  const flatPts: Pt2[] = [];
  const ranges: [number, number][] = [];
  for (const pl of polylines) {
    ranges.push([flatPts.length, pl.points.length]);
    flatPts.push(...pl.points);
  }
  const wgsl = [
    `// Generated by project_geo (center=${lon0.toFixed(5)},${lat0.toFixed(5)}, size_m=${size_m})`,
    `const GEO_POLY_COUNT: u32 = ${polylines.length}u;`,
    `const GEO_POINT_COUNT: u32 = ${flatPts.length}u;`,
    `const GEO_RANGES: array<vec2u, ${polylines.length}> = array<vec2u, ${polylines.length}>(`,
    ranges.map(([s, n]) => `  vec2u(${s}u, ${n}u),`).join('\n'),
    `);`,
    `const GEO_POINTS: array<vec2f, ${flatPts.length}> = array<vec2f, ${flatPts.length}>(`,
    flatPts.map(([x, y]) => `  vec2f(${x}, ${y}),`).join('\n'),
    `);`,
    '',
  ].join('\n');

  return { center, size_m, tolerance_m, scale, count: polylines.length, points: flatPts.length, polylines, wgsl };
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

  server.tool('project_write', 'Write the files of a project: film.mdsl, the only source of the film, in the MDE language (get_skill "mde/film-mdsl"), then components, data, notes. Send all of them in one call; the answer says what is wrong in the film, with its line. film.json is made by the program: writing it is refused. To change a file, prefer edits: only the words that change. To bring a picture, a voice or data from this computer, give from.', {
    project,
    files: z.array(z.object({
      path: z.string().min(1).describe('In the project: film.mdsl, enseigne.tsx, donnees/ventes.json, medias/rue.jpg'),
      content: z.string().max(400_000).optional().describe('The whole file'),
      edits: z.array(z.object({ old: z.string().min(1), new: z.string() })).max(60).optional().describe('Exact text to replace, there once in the file'),
      from: z.string().optional().describe('Full path of a media or data file to copy'),
    })).min(1).max(40),
  }, ({ project, files }) => answer(async () => {
    const root = await folderOf(project);
    refuseWhatIsNotWritten(files.map((f) => f.path));
    const written = writeFiles(root, files);
    const tsErrors = await typecheckWrittenTs(root, written, repo);
    const film = await checkSource(root);
    if (tsErrors.length) {
      return [text({
        written,
        ts_errors: tsErrors,
        film: {
          ...film,
          ok: false,
          errors: [...tsErrors, ...((Array.isArray(film.errors) ? film.errors : []) as string[])],
        },
      })];
    }
    return [text({ written, film })];
  }));

  server.tool('project_read', 'Read a file of a project. A picture is returned as a picture, light enough to be looked at; full: true gives it whole, three times heavier, for a doubt on a detail.', { project, path: z.string().min(1), full: z.boolean().optional() }, ({ project, path: name, full }) => answer(async () => {
    if (isProgramFile(name)) {
      throw new Error(`${name} is generated by Motion Studio and must not be read. Read film.mdsl instead.`);
    }
    const file = fileIn(await folderOf(project), name);
    if (isProgramFile(file)) {
      throw new Error(`${name} is generated by Motion Studio and must not be read. Read film.mdsl instead.`);
    }
    if (PICTURE[path.extname(file).toLowerCase()]) {
      if (fs.statSync(file).size > 6_000_000) throw new Error(`${name}: picture too heavy to look at`);
      return [full ? picture(file) : await light(file)];
    }
    if (!TEXT.test(file)) throw new Error(`${name}: neither text nor picture`);
    const all = fs.readFileSync(file, 'utf8');
    return [{ type: 'text', text: all.length > MAX_TEXT ? `${all.slice(0, MAX_TEXT)}\n[cut: ${all.length} characters]` : all }];
  }));

  server.tool('project_preview', 'See the film before rendering it: checks film.mdsl, draws the moments you ask, and returns them as one light picture, one scene after the other, with the questions a director would ask. Fix everything you see in one project_write, then look again.', {
    project,
    at: z.array(z.number().min(0)).min(1).max(8).optional().describe('Seconds inside each scene; by default multiple moments per scene'),
    at_pct: z.array(z.number().min(0).max(100)).min(1).max(8).optional().describe('Percentage positions inside each scene (0 to 100)'),
    quality: z.enum(['fast', 'full']).optional().describe('fast (draft profile, default) or full (production profile)'),
    scenes: z.array(z.string().min(1)).optional().describe('Ids of the scenes to look at; all by default'),
    around: z.object({ scene: z.string().min(1), sec: z.number().min(0) }).optional().describe('To judge a movement: twelve pictures in a row, at the pace of the film, around this second of this scene'),
  }, ({ project, at, at_pct, quality, scenes, around }) => answer(async () => {
    const root = await folderOf(project);
    const film = await checkSource(root);
    if (film.ok !== true) return [text({ ok: false, film })];
    const previewDir = path.join(root, 'tmp', 'apercu');
    if (fs.existsSync(previewDir)) {
      for (const f of fs.readdirSync(previewDir)) {
        if (/\.(png|jpe?g)$/i.test(f)) fs.rmSync(path.join(previewDir, f), { force: true });
      }
    }
    const useMulti = !at && !around;
    if (around) { scenes = [around.scene]; at = strip(root, around.sec); }
    const profile = (quality ?? 'fast') === 'full' ? 'production' : 'draft';
    const { stdout } = await run(process.execPath, ['--experimental-strip-types', '--no-warnings', path.join(repo, 'scripts', 'render-artistique.mjs'),
      '--spec', path.join(root, 'film.json'), '--preview-only', '--preview-dir', previewDir, '--profile', profile,
      ...(process.env.MDE_CACHE_DIR ? ['--cache-dir', path.join(process.env.MDE_CACHE_DIR, '..', 'scenes-web')] : []),
      ...(useMulti ? ['--preview-multi'] : []),
      ...(at_pct?.length ? ['--preview-pct', at_pct.map((p) => Number(p.toFixed(2))).join(',')] : []),
      ...(at ? ['--preview-at', at.map((s) => Number(s.toFixed(4))).join(',')] : []), ...(scenes?.length ? ['--only-scenes', scenes.join(',')] : [])], { cwd: repo, timeout: PATIENCE, maxBuffer: 20e6 });
    const made = JSON.parse(stdout.trim().split(/\r?\n/).pop()!) as { sheet?: string; columns?: number; shots: { scene: string; t: number; file: string }[]; warnings?: string[] };
    if (!made.sheet) throw new Error('The preview made no picture');
    // The sound is checked with the pictures: what is off is said before the render, never after it.
    const sound = scenes?.length || around ? undefined : await filmSound(root).then((r) => ('notes' in r && Array.isArray(r.notes) && r.notes.length ? r.notes.map((n) => n.say) : undefined), () => undefined);
    return [text({ film, ...(sound ? { sound } : {}), columns: made.columns, shots: made.shots.map((s) => `${s.scene} ${s.t}s ${path.relative(root, s.file).replaceAll('\\', '/')}`), ...(made.warnings?.length ? { warnings: made.warnings } : {}) }), picture(made.sheet), { type: 'text', text: around ? 'Twelve pictures in a row. Does the movement read? A jump, a stop, an uneven gap between two pictures are corrected here.' : questionsFor(root) }];
  }));

  server.tool('project_geo', 'Project GeoJSON or Overpass JSON offline into local metric polylines (equirectangular cos(lat0)) scaled to size_m, with optional Ramer-Douglas-Peucker simplification, writing JSON and/or ready-to-use WGSL polyline arrays.', {
    project,
    input_path: z.string().min(1).optional().describe('Path inside the project to a GeoJSON or Overpass JSON file'),
    geojson: z.string().min(2).optional().describe('Raw GeoJSON or Overpass JSON string'),
    center: z.tuple([z.number(), z.number()]).optional().describe('[lon, lat] origin; defaults to bbox midpoint'),
    size_m: z.number().positive().optional().describe('Target max span in local units (default 20)'),
    tolerance_m: z.number().min(0).optional().describe('Ramer-Douglas-Peucker simplification tolerance in local units (default 0)'),
    out_json: z.string().min(1).optional().describe('Output JSON path inside the project'),
    out_wgsl: z.string().min(1).optional().describe('Output WGSL path inside the project'),
  }, ({ project, input_path, geojson, center, size_m, tolerance_m, out_json, out_wgsl }) => answer(async () => {
    const root = await folderOf(project);
    let rawText = geojson;
    if (!rawText && input_path) rawText = fs.readFileSync(fileIn(root, input_path), 'utf8');
    if (!rawText) throw new Error('Provide either input_path or geojson');
    const result = projectGeoData(JSON.parse(rawText), { center, size_m, tolerance_m });
    const written: string[] = [];
    if (out_json) {
      const target = fileIn(root, out_json);
      fs.mkdirSync(path.dirname(target), { recursive: true });
      fs.writeFileSync(target, JSON.stringify({ center: result.center, size_m: result.size_m, scale: result.scale, polylines: result.polylines }, null, 2));
      written.push(out_json);
    }
    if (out_wgsl) {
      const target = fileIn(root, out_wgsl);
      fs.mkdirSync(path.dirname(target), { recursive: true });
      fs.writeFileSync(target, result.wgsl);
      written.push(out_wgsl);
    }
    return [text({ ok: true, center: result.center, size_m: result.size_m, count: result.count, points: result.points, written })];
  }));
}
