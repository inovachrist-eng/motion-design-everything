/** The workspace: one project is one folder. The program keeps it, so the window and the AI always see the same films. */
import { execFile } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';
import { xfadeStarts } from '../../../packages/artistique/src/son.ts';
import { known, NOTHING_NEAR } from './atelier-tools.ts';
import { apiRequest, compactJson } from './client.ts';
import { atelierItemsOf, fileIn, folderOf, refuseWhatIsNotWritten, shareCopy, sheetOf } from './project-files.ts';
import { analyseRhythm } from './rhythm.ts';
import { soundOf } from './sound.ts';
import { essentialFor, skillChapter } from './skills-loader.ts';

const runExecFile = promisify(execFile);

function pickNewestExisting(paths: string[]): string | null {
  let best: string | null = null;
  let bestMtime = -1;
  for (const candidate of paths) {
    if (!fs.existsSync(candidate)) continue;
    try {
      const mtime = fs.statSync(candidate).mtimeMs;
      if (mtime > bestMtime) {
        best = candidate;
        bestMtime = mtime;
      }
    } catch { /* skip unreadable binary candidate */ }
  }
  return best;
}

function findWorkspaceBin(envVar: string, outilFolder: string, binName: string): string | null {
  const exe = process.platform === 'win32' ? `${binName}.exe` : binName;
  const envPath = process.env[envVar];
  if (envPath && fs.existsSync(envPath)) return envPath;
  const bundled = path.join(SERVER_FOLDER, '..', 'outils', outilFolder, exe);
  if (fs.existsSync(bundled)) return bundled;
  const newestTarget = pickNewestExisting([
    path.join(SERVER_FOLDER, 'target', 'debug', exe),
    path.join(SERVER_FOLDER, 'target', 'release', exe),
  ]);
  if (newestTarget) return newestTarget;
  const pathEnv = process.env.PATH ?? '';
  for (const dir of pathEnv.split(path.delimiter)) {
    if (!dir) continue;
    const full = path.join(dir, exe);
    if (fs.existsSync(full)) return full;
  }
  return null;
}

/** Locates the native pure-Rust `ms-uv-atlas` binary if available (newest of debug/release). */
export const findMsUvAtlasBin = (): string | null =>
  findWorkspaceBin('MS_UV_ATLAS_BIN', 'uv-atlas', 'ms-uv-atlas');

/** Locates the native pure-Rust `ms-audio` binary if available (newest of debug/release). */
export const findMsAudioBin = (): string | null =>
  findWorkspaceBin('MDE_MS_AUDIO', 'audio', 'ms-audio');

export const findMsSceneProofBin = (): string | null =>
  findWorkspaceBin('MS_SCENE_PROOF_BIN', 'scene-proof', 'ms-scene-proof');

export const findMsProceduralWorldBin = (): string | null =>
  findWorkspaceBin('MS_PROCEDURAL_WORLD_BIN', 'procedural-world', 'ms-procedural-world');

export const findMsPhysicsBin = (): string | null =>
  findWorkspaceBin('MS_PHYSICS_BIN', 'physics', 'ms-physics');

export const findMdeLangBin = (): string | null =>
  findWorkspaceBin('MS_MDE_LANG_BIN', 'mde-lang', 'mde-lang');

async function runBinWithStdin(bin: string, args: string[], payload: string, timeoutMs = 60_000): Promise<string> {
  const { spawn } = await import('node:child_process');
  return new Promise<string>((resolve, reject) => {
    const child = spawn(bin, args, { stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    const timer = setTimeout(() => {
      child.kill();
      reject(new Error(`${path.basename(bin)} timed out after ${Math.round(timeoutMs / 1000)}s`));
    }, timeoutMs);
    child.stdout.on('data', (chunk: Buffer) => { stdout += chunk.toString('utf8'); });
    child.stderr.on('data', (chunk: Buffer) => { stderr += chunk.toString('utf8'); });
    child.on('error', (err) => {
      clearTimeout(timer);
      reject(err);
    });
    child.on('close', (code) => {
      clearTimeout(timer);
      if (code !== 0) {
        reject(new Error((stderr || stdout || `${path.basename(bin)} exited with code ${code}`).trim()));
      } else {
        resolve(stdout);
      }
    });
    child.stdin.end(payload, 'utf8');
  });
}

export interface SceneProofToolInput {
  mdsl?: string;
  mdslPath?: string;
  sceneId?: string;
  width?: number;
  height?: number;
  frames?: number;
  samplesPerPixel?: number;
  triangleCount?: number;
  seed?: number;
  shutterActive?: boolean;
  maxTriangles?: number;
  maxSamples?: number;
  maxFrames?: number;
  maxWork?: number;
}

export interface SceneProofToolResult {
  ok: boolean;
  schemaVersion: number;
  digestSha256: string;
  estimatedWork: number;
  violations: { code: string; message: string }[];
  warnings: string[];
}

interface RawSceneProofReport {
  ok: boolean;
  schema_version: number;
  digest_sha256: string;
  estimated_work: number;
  violations: { code: string; message: string }[];
  warnings: string[];
}

/** Verifies a scene proof budget via `ms-scene-proof` (optionally compiling MDSL via `mde-lang` first). */
export async function runSceneProof(input: SceneProofToolInput): Promise<SceneProofToolResult> {
  let derivedSceneId: string | undefined;
  let derivedSeed: number | undefined;
  let derivedSamples: number | undefined;
  let derivedShutter: boolean | undefined;
  let derivedTriangles: number | undefined;
  let derivedMaxTriangles: number | undefined;
  let derivedMaxSamples: number | undefined;
  let derivedMaxFrames: number | undefined;
  let compiledPayload: unknown;

  if (input.mdsl || input.mdslPath) {
    const langBin = findMdeLangBin();
    if (!langBin) {
      throw new Error('mde-lang binary not found. Build crates/ms-mde-lang or set MS_MDE_LANG_BIN.');
    }
    let tmpDir: string | undefined;
    let sourcePath: string;
    try {
      if (input.mdslPath) {
        sourcePath = path.resolve(input.mdslPath);
      } else {
        tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'ms-proof-mdsl-'));
        sourcePath = path.join(tmpDir, 'film.mdsl');
        fs.writeFileSync(sourcePath, input.mdsl ?? '', 'utf8');
      }
      const { stdout } = await runExecFile(langBin, ['compile', sourcePath, '--json'], {
        timeout: 30_000,
        maxBuffer: 20e6,
      });
      const film = JSON.parse(stdout) as {
        title?: string;
        scenes?: { id?: string; layers?: { use?: string; props?: Record<string, unknown> }[] }[];
      };
      compiledPayload = film;
      const firstScene = film.scenes?.[0];
      if (firstScene?.id) derivedSceneId = firstScene.id;
      else if (film.title) derivedSceneId = film.title;
      const layer3d = firstScene?.layers?.find((l) => l.use === 'scene-3d' || l.use === 'scene-hdr');
      const props = layer3d?.props;
      if (props && typeof props === 'object') {
        const proof = props.proof as Record<string, unknown> | undefined;
        if (proof && typeof proof === 'object') {
          if (typeof proof.seed === 'number') derivedSeed = proof.seed;
          if (typeof proof.samples === 'number') derivedSamples = proof.samples;
          if (typeof proof.max_triangles === 'number') derivedMaxTriangles = proof.max_triangles;
          if (typeof proof.max_samples === 'number') derivedMaxSamples = proof.max_samples;
          if (typeof proof.max_frames === 'number') derivedMaxFrames = proof.max_frames;
        }
        if (typeof props.shutter_angle === 'number' && props.shutter_angle > 0) derivedShutter = true;
        if (Array.isArray(props.objets)) derivedTriangles = props.objets.length;
      }
    } finally {
      if (tmpDir) fs.rmSync(tmpDir, { recursive: true, force: true });
    }
  }

  const proofBin = findMsSceneProofBin();
  if (!proofBin) {
    throw new Error('ms-scene-proof binary not found. Build crates/ms-scene-proof or set MS_SCENE_PROOF_BIN.');
  }

  const spec: Record<string, unknown> = {
    scene_id: input.sceneId ?? derivedSceneId ?? 'untitled',
    width: input.width ?? 1280,
    height: input.height ?? 720,
    frames: input.frames ?? 1,
    samples_per_pixel: input.samplesPerPixel ?? derivedSamples ?? 16,
    triangle_count: input.triangleCount ?? derivedTriangles ?? 0,
    seed: input.seed ?? derivedSeed ?? 0,
    shutter_active: input.shutterActive ?? derivedShutter ?? false,
    ...(compiledPayload !== undefined ? { payload_json: compiledPayload } : {}),
  };

  const budget: Record<string, unknown> = {};
  if ((input.maxFrames ?? derivedMaxFrames) !== undefined) budget.max_frames = input.maxFrames ?? derivedMaxFrames;
  if ((input.maxTriangles ?? derivedMaxTriangles) !== undefined) budget.max_triangles = input.maxTriangles ?? derivedMaxTriangles;
  if ((input.maxSamples ?? derivedMaxSamples) !== undefined) budget.max_samples = input.maxSamples ?? derivedMaxSamples;
  if (input.maxWork !== undefined) budget.max_work = input.maxWork;

  const payload = JSON.stringify(Object.keys(budget).length > 0 ? { spec, budget } : { spec });
  const raw = await runBinWithStdin(proofBin, [], payload);
  const parsed = JSON.parse(raw) as RawSceneProofReport;
  return {
    ok: parsed.ok,
    schemaVersion: parsed.schema_version,
    digestSha256: parsed.digest_sha256,
    estimatedWork: parsed.estimated_work,
    violations: parsed.violations ?? [],
    warnings: parsed.warnings ?? [],
  };
}

/** Lists deterministic procedural fields, SDF primitives, sea/shore solvers, and BSDF presets via `ms-procedural-world --list`. */
export async function runListProceduralPrimitives(): Promise<Record<string, unknown>> {
  const bin = findMsProceduralWorldBin();
  if (!bin) {
    throw new Error('ms-procedural-world binary not found. Build crates/ms-procedural-world or set MS_PROCEDURAL_WORLD_BIN.');
  }
  const { stdout } = await runExecFile(bin, ['--list'], { timeout: 30_000, maxBuffer: 10e6 });
  return JSON.parse(stdout) as Record<string, unknown>;
}

export interface PhysicsBudgetToolInput {
  cloth?: Record<string, unknown> | null;
  strand?: Record<string, unknown> | null;
  fluid?: Record<string, unknown> | null;
  frames?: number;
  fps?: number;
  maxMemoryMb?: number;
  maxCpuMs?: number;
}

/** Estimates deterministic memory and CPU budgets for cloth, strand, and fluid simulations via `ms-physics --budget`. */
export async function runValidatePhysicsBudget(input: PhysicsBudgetToolInput): Promise<Record<string, unknown>> {
  const bin = findMsPhysicsBin();
  if (!bin) {
    throw new Error('ms-physics binary not found. Build crates/ms-physics or set MS_PHYSICS_BIN.');
  }
  const payload = JSON.stringify({
    cloth: input.cloth ?? null,
    strand: input.strand ?? null,
    fluid: input.fluid ?? null,
    frames: input.frames ?? 1,
    fps: input.fps ?? 24,
    max_memory_mb: input.maxMemoryMb ?? 512,
    max_cpu_ms: input.maxCpuMs ?? 60_000,
  });
  const raw = await runBinWithStdin(bin, ['--budget'], payload);
  return JSON.parse(raw) as Record<string, unknown>;
}

export interface UvAtlasToolInput {
  positions: [number, number, number][];
  indices: number[];
  normals?: [number, number, number][];
  preset?: 'balanced' | 'fewer-islands' | 'low-stretch' | 'compact';
  marginPx?: number;
  resolution?: number;
  frontAxis?: string;
  weldPositions?: boolean;
  outputPath?: string;
}

export interface UvAtlasCompactResult {
  chartCount: number;
  fillRate: number;
  maxStretch: number;
  flippedTriangles: number;
  seamLength: number;
  runtimeMs: number;
  uvCount: number;
  faceCount: number;
  warnings: string[];
  outputPath?: string;
}

interface RawUvAtlasOutput {
  uvs: [number, number][];
  face_uvs: [number, number, number][];
  atlas_charts: unknown[];
  atlas_stats: {
    chart_count: number;
    fill_rate: number;
    max_stretch: number;
    flipped_triangles: number;
    seam_length: number;
    runtime_ms: number;
    warnings: string[];
  };
}

/** Runs the native `ms-uv-atlas` binary over stdin/stdout and returns compact metrics. */
export async function runUvAtlas(input: UvAtlasToolInput): Promise<UvAtlasCompactResult> {
  const bin = findMsUvAtlasBin();
  if (!bin) {
    throw new Error('ms-uv-atlas binary not found. Build crates/ms-uv-atlas or set MS_UV_ATLAS_BIN.');
  }
  const args: string[] = [];
  if (input.preset) args.push('--preset', input.preset);
  if (input.marginPx !== undefined) args.push('--margin', String(input.marginPx));
  if (input.resolution !== undefined) args.push('--resolution', String(input.resolution));
  if (input.frontAxis) args.push('--front', input.frontAxis);
  if (input.weldPositions === false) args.push('--no-weld');

  const payload = JSON.stringify({
    positions: input.positions,
    indices: input.indices,
    ...(input.normals ? { normals: input.normals } : {}),
  });

  const { spawn } = await import('node:child_process');
  const raw = await new Promise<string>((resolve, reject) => {
    const child = spawn(bin, args, { stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    const timer = setTimeout(() => {
      child.kill();
      reject(new Error('ms-uv-atlas timed out after 120s'));
    }, 120_000);
    child.stdout.on('data', (chunk: Buffer) => { stdout += chunk.toString('utf8'); });
    child.stderr.on('data', (chunk: Buffer) => { stderr += chunk.toString('utf8'); });
    child.on('error', (err) => {
      clearTimeout(timer);
      reject(err);
    });
    child.on('close', (code) => {
      clearTimeout(timer);
      if (code !== 0) {
        reject(new Error((stderr || stdout || `ms-uv-atlas exited with code ${code}`).trim()));
      } else {
        resolve(stdout);
      }
    });
    child.stdin.end(payload, 'utf8');
  });

  const parsed = JSON.parse(raw) as RawUvAtlasOutput;
  if (input.outputPath) {
    const outAbs = path.resolve(input.outputPath);
    fs.mkdirSync(path.dirname(outAbs), { recursive: true });
    fs.writeFileSync(outAbs, raw, 'utf8');
  }
  const s = parsed.atlas_stats;
  return {
    chartCount: s.chart_count,
    fillRate: s.fill_rate,
    maxStretch: s.max_stretch,
    flippedTriangles: s.flipped_triangles,
    seamLength: s.seam_length,
    runtimeMs: s.runtime_ms,
    uvCount: parsed.uvs.length,
    faceCount: parsed.face_uvs.length,
    warnings: s.warnings ?? [],
    ...(input.outputPath ? { outputPath: path.resolve(input.outputPath) } : {}),
  };
}

export const reply = (x: unknown, isError = false) => ({ content: [{ type: 'text' as const, text: compactJson(x) }], isError });
export const ask = async (path: string, method = 'GET', body?: unknown) => {
  try {
    return reply(await apiRequest(path, { method, ...(body === undefined ? {} : { body: JSON.stringify(body) }) }));
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    const closed = /fetch failed|aborted/i.test(message);
    return reply({ ok: false, error: closed ? 'Motion Studio is not running. Start it, then try again.' : message }, true);
  }
};

/** What the person chose in the window, as an AI can follow it. */
export async function wishesOf(): Promise<{ answer_in?: string; quality?: string; save_tokens?: string }> {
  const p = await apiRequest<{ language: string; profile: string; ai_saving: boolean }>('/api/preferences');
  return {
    answer_in: p.language === 'en' ? 'English' : 'French', quality: p.profile,
    ...(p.ai_saving ? { save_tokens: 'The person asked to spare tokens: one small preview after each group of corrections, no file read twice, short answers. Never skip the last look at the whole video.' } : {}),
  };
}

const SERVER_FOLDER = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const sameFolder = (a: string, b: string) => path.relative(path.resolve(a), path.resolve(b)) === '';

/** Every tool of a project takes the same thing: an AI that knows only the folder is not sent back. */
const ID = z.string().min(1).describe('Id of the project, or full path of its folder');

export type PresetKind = 'brands' | 'fonts' | 'pbr' | 'hdri' | 'audio';
export interface StudioPresetsResult {
  kind: PresetKind;
  count: number;
  total: number;
  items: Record<string, unknown>[];
}

/** Queries Brand Packs (`/api/brands`) or curated assets (`/api/catalog`) as compact JSON. */
export async function fetchStudioPresets(
  opts: { kind: PresetKind; query?: string; limit?: number },
  request: typeof apiRequest = apiRequest,
): Promise<StudioPresetsResult> {
  const safeLimit = Math.min(Math.max(1, opts.limit ?? 8), 20);
  const q = opts.query?.trim().toLowerCase() ?? '';
  if (opts.kind === 'brands') {
    const all = await request<Array<Record<string, unknown>>>('/api/brands');
    const filtered = q
      ? all.filter((b) =>
          [b.id, b.name, b.theme, b.description, b.motion]
            .some((v) => typeof v === 'string' && v.toLowerCase().includes(q)),
        )
      : all;
    const items = filtered.slice(0, safeLimit).map((b) => ({
      id: b.id,
      name: b.name,
      theme: b.theme,
      palette: b.palette,
      typography: b.typography,
      motion: b.motion,
    }));
    return { kind: 'brands', count: items.length, total: filtered.length, items };
  }
  const qs = new URLSearchParams({
    kind: opts.kind,
    ...(q ? { q } : {}),
    limit: String(safeLimit),
  });
  const raw = await request<unknown>(`/api/catalog?${qs.toString()}`);
  const list = Array.isArray(raw)
    ? raw
    : raw && typeof raw === 'object' && Array.isArray((raw as { items?: unknown[] }).items)
      ? (raw as { items: unknown[] }).items
      : [];
  const filtered = q
    ? list.filter((it) => JSON.stringify(it).toLowerCase().includes(q))
    : list;
  const items = filtered.slice(0, safeLimit).map((it) => {
    if (!it || typeof it !== 'object' || Array.isArray(it)) return { value: it };
    const out: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(it as Record<string, unknown>)) {
      if (v !== null && v !== undefined && v !== '') out[k] = v;
    }
    return out;
  });
  return { kind: opts.kind, count: items.length, total: filtered.length, items };
}

export function registerWorkspaceTools(server: McpServer): void {
  server.tool('workspace', 'Read the folder where projects live, the version and the folder of the program that answers; or change that folder by giving a full path. The folder is created when missing; existing projects are never moved.', {
    path: z.string().min(1).optional().describe('Full path of the new workspace. Leave out to read the current one.'),
  }, async ({ path: chosen }) => {
    const got = await (chosen ? ask('/api/film-workspace', 'PUT', { path: chosen }) : ask('/api/film-workspace'));
    if (got.isError) return got;
    // Two copies of the program may be on the disk: this says which one answers, and where this server runs from.
    const program = await apiRequest<{ version: string; engine_folder: string; data_folder: string }>('/api/system')
      .then((s) => ({ version: s.version, engine: s.engine_folder, data: s.data_folder, address: process.env.MOTION_STUDIO_API_URL ?? 'http://127.0.0.1:4789' }), () => null);
    return reply({ ...JSON.parse(got.content[0]!.text) as object, program, this_server: SERVER_FOLDER, ...(program && !sameFolder(program.engine, SERVER_FOLDER) ? { warning: 'This server and the program that answers are two copies of Motion Studio. Connect again from the Settings page of its window.' } : {}) });
  });

  server.tool('project_create', 'Create a project folder with empty film.mdsl. Returns id, tastes, and matching atelier items. Then call get_skill "mde/methode" once and write files via project_write.', {
    title: z.string().min(1).max(120),
    idea: z.string().max(4000).optional().describe('What the user asked for, in their words. Kept in VISION.md.'),
  }, async ({ title, idea }) => {
    const made = await ask('/api/films', 'POST', { title, idea });
    if (made.isError) return made;
    // The project starts from what the former ones left. A memory that cannot be read does not stop it.
    const atelier = await known(`${title} ${idea ?? ''}`).catch(() => []);
    const film = JSON.parse(made.content[0]!.text) as { path: string };
    const wishes = await wishesOf().catch(() => ({}));
    return { content: [...reply({ ...film, ...wishes, atelier: atelier.length ? atelier : NOTHING_NEAR }).content, { type: 'text' as const, text: essentialFor(path.dirname(film.path)) }] };
  });

  server.tool('project_list', 'List the projects of the person, newest first, with their id, folder and finished videos.', {}, () => ask('/api/films'));

  server.tool('project_remarks', 'Read or resolve pinned viewer remarks (second, x/y, scene, text). Without remark_id: open remarks (every: true for all). With remark_id: set answer and done.', {
    id: ID, every: z.boolean().optional(), remark_id: z.string().min(1).optional(), answer: z.string().max(1000).optional(), done: z.boolean().optional(),
  }, async ({ id, every, remark_id, answer, done }) => {
    const at = `/api/films/${encodeURIComponent(id)}/remarks`;
    if (remark_id) return ask(`${at}/${encodeURIComponent(remark_id)}`, 'PATCH', { answer: answer ?? null, done: done ?? null });
    const got = await ask(`/api/films/${encodeURIComponent(id)}`);
    if (got.isError) return got;
    const { remarks } = JSON.parse(got.content[0]!.text) as { remarks: { done: boolean }[] };
    return reply(every ? remarks : remarks.filter((r) => !r.done));
  });

  server.tool('project_get', 'Read one project: full path, scenes, files, renders and the remarks of the person.', {
    id: ID,
    include_files: z.boolean().optional().describe('Include atelier/* file entries (default false; collapsed into atelier_file_count)'),
  }, async ({ id, include_files }) => {
    const showFiles = include_files === true;
    const qs = showFiles ? '?include_files=true' : '?include_files=false';
    const got = await ask(`/api/films/${encodeURIComponent(id)}${qs}`);
    if (got.isError || showFiles) return got;
    try {
      const data = JSON.parse(got.content[0]!.text) as Record<string, unknown>;
      if (Array.isArray(data.files)) {
        const isAtelier = (f: unknown) => {
          const p = typeof f === 'string' ? f : typeof (f as { path?: unknown })?.path === 'string' ? String((f as { path: string }).path) : '';
          return /^atelier[\\/]/i.test(p);
        };
        const atelierCount = data.files.filter(isAtelier).length;
        if (atelierCount > 0) {
          data.files = data.files.filter((f) => !isAtelier(f));
          data.atelier_file_count = atelierCount;
        }
      }
      return reply(data);
    } catch {
      return got;
    }
  });

  server.tool('project_open', 'Open a project in its own tab in the Motion Studio window.', { id: ID }, ({ id }) => ask(`/api/films/${encodeURIComponent(id)}/show`, 'POST'));

  server.tool('project_render', 'Queue a render; follow with project_render_status. draft/preview run at 24 fps (use production or preview around to judge fast motion).', {
    id: ID, profile: z.enum(['draft', 'preview', 'production']).optional(),
  }, ({ id, profile }) => ask(`/api/films/${encodeURIComponent(id)}/renders`, 'POST', { profile: profile ?? null, priority: null }));

  server.tool('project_render_status', 'Check or cancel a queued render. wait_sec (recommended 110, max 150) blocks until completion; done returns a 12-frame contact sheet.', {
    render_id: z.string().min(1), cancel: z.boolean().optional(), wait_sec: z.number().int().min(0).max(150).optional().describe('Up to 150s; wait_sec: 110 is recommended'),
  }, async ({ render_id, cancel, wait_sec }) => {
    const at = `/api/renders/${encodeURIComponent(render_id)}`;
    if (cancel) return ask(`${at}/cancel`, 'POST');
    const until = Date.now() + (wait_sec ?? 0) * 1000;
    for (;;) {
      const got = await ask(at);
      if (got.isError) return got;
      const { render } = JSON.parse(got.content[0]!.text) as {
        render: {
          id?: string; status: string; film_id: string; output_name: string; progress: number;
          step?: string; scene?: string; frame_index?: number; avg_ms_per_frame?: number;
          eta_sec?: number; started_at?: string | null; error: string | null;
        };
      };
      if (render.status === 'done') {
        const root = await folderOf(render.film_id);
        const video = path.join(root, 'sorties', render.output_name);
        const seen = await sheetOf(video).catch(() => undefined);
        const ratedFile = path.join(root, 'tmp', 'atelier-feedback.json');
        const rated = new Set<string>(fs.existsSync(ratedFile) ? (() => { try { return JSON.parse(fs.readFileSync(ratedFile, 'utf8')) as string[]; } catch { return []; } })() : []);
        const used = atelierItemsOf(root).filter((id) => !rated.has(id));
        return {
          content: [
            ...reply({
              id: render.id ?? render_id,
              status: 'done',
              progress: render.progress ?? 100,
              output_name: render.output_name,
              video,
              ...(used.length ? { to_do: `Send one batched atelier_feedback call with items: [${used.map((u) => `{ id: "${u}", good: true/false, project: "${render.film_id}" }`).join(', ')}]` } : {}),
            }).content,
            ...(seen ? [seen] : []),
            { type: 'text' as const, text: skillChapter('Deliver') },
          ],
        };
      }
      const computedEta =
        typeof render.eta_sec === 'number'
          ? render.eta_sec
          : render.status === 'running' && render.progress > 0 && render.progress < 100 && render.started_at
            ? (() => {
                const elapsedSec = (Date.now() - Date.parse(render.started_at)) / 1000;
                return Number.isFinite(elapsedSec) && elapsedSec > 0
                  ? Math.max(0, Math.round((elapsedSec * (100 - render.progress)) / render.progress))
                  : undefined;
              })()
            : undefined;
      const compact = {
        id: render.id ?? render_id,
        status: render.status,
        progress: render.progress,
        ...(render.scene ? { scene: render.scene } : render.step ? { scene: render.step } : {}),
        ...(typeof render.frame_index === 'number' ? { frame_index: render.frame_index } : {}),
        ...(typeof render.avg_ms_per_frame === 'number' ? { avg_ms_per_frame: render.avg_ms_per_frame } : {}),
        ...(typeof computedEta === 'number' ? { eta_sec: computedEta } : {}),
        ...(render.output_name ? { output_name: render.output_name } : {}),
        ...(render.error ? { error: render.error } : {}),
      };
      if (['failed', 'cancelled'].includes(render.status)) return reply(compact, render.status === 'failed');
      if (Date.now() >= until) return reply(compact);
      await new Promise((r) => setTimeout(r, 1500));
    }
  });

  server.tool('project_share', 'Create a compressed sharing copy beside the original MP4 in partage/.', {
    id: ID, video: z.string().optional().describe('Name in sorties/, for instance v02.mp4. The latest by default'),
    megabytes: z.number().min(2).max(200).optional().describe('10 by default'),
  }, async ({ id, video, megabytes }) => {
    try { return reply(await shareCopy(await folderOf(id), video, megabytes ?? 10)); } catch (e) { return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true); }
  });

  server.tool('project_export', 'Export a finished film into partage/: gif, mp4 (optional target MB), or projet (zip). Polls up to wait_sec; resume with export_id or stop with cancel.', {
    id: ID, kind: z.enum(['gif', 'mp4', 'projet']).optional().describe('gif by default'),
    video: z.string().optional().describe('Name in sorties/, for instance v02.mp4. The latest by default'),
    width: z.number().int().min(120).max(3840).optional().describe('Of a GIF, in points: 800 by default, never wider than the video'),
    fps: z.number().int().min(1).max(60).optional().describe('Of a GIF: 15 by default'),
    megabytes: z.number().min(1).max(2000).optional().describe('Of an MP4: the size it must fit in'),
    export_id: z.string().min(1).optional(), cancel: z.boolean().optional(), wait_sec: z.number().int().min(0).max(150).optional().describe('40 by default; up to 150s (wait_sec: 110 recommended)'),
  }, async ({ id, kind, video, width, fps, megabytes, export_id, cancel, wait_sec }) => {
    if (cancel && export_id) return ask(`/api/exports/${encodeURIComponent(export_id)}/cancel`, 'POST');
    let now = export_id;
    if (!now) {
      const made = await ask(`/api/films/${encodeURIComponent(id)}/exports`, 'POST', { kind: kind ?? 'gif', video: video ?? null, width: width ?? null, fps: fps ?? null, megabytes: megabytes ?? null });
      if (made.isError) return made;
      now = (JSON.parse(made.content[0]!.text) as { id: string }).id;
    }
    const until = Date.now() + (wait_sec ?? 40) * 1000;
    for (;;) {
      const got = await ask(`/api/exports/${encodeURIComponent(now)}`);
      if (got.isError) return got;
      const x = JSON.parse(got.content[0]!.text) as { status: string; progress: number; output: string; size_bytes: number; error: string | null };
      if (x.status === 'done') return reply({ status: 'done', file: x.output, megabytes: Math.round(x.size_bytes / 1e5) / 10 });
      if (['failed', 'cancelled'].includes(x.status)) return reply({ status: x.status, error: x.error }, x.status === 'failed');
      if (Date.now() >= until) return reply({ status: x.status, progress: x.progress, export_id: now });
      await new Promise((r) => setTimeout(r, 1000));
    }
  });

  server.tool('check_sound', 'Inspect audio without listening: LUFS, peak, sub-bass, low/high hits, silences, cue/cut sync, clipping end, amplitude strip, and 5 key timestamps.', {
    project: z.string().min(1).describe('Id of the project, or full path of its folder'), path: z.string().min(1).describe('In the project: voix/musique.wav or sorties/v01.mp4'),
  }, async ({ project, path: name }) => {
    try {
      const root = await folderOf(project);
      const target = fileIn(root, name);
      const cues: number[] = [];
      const filmFile = path.join(root, 'film.json');
      if (fs.existsSync(filmFile)) {
        try {
          const spec = JSON.parse(fs.readFileSync(filmFile, 'utf8')) as {
            audio?: { cues?: { atSec?: number; at?: number }[] };
            cues?: { atSec?: number; at?: number }[];
            direction?: { defaultTransition?: { type?: string; duration?: number } };
            scenes?: { durationSec?: number; minDuration?: number; transition?: { type?: string; duration?: number }; cues?: { atSec?: number; at?: number }[] }[];
          };
          for (const c of [...(spec.cues ?? []), ...(spec.audio?.cues ?? [])]) {
            const t = typeof c.atSec === 'number' ? c.atSec : typeof c.at === 'number' ? c.at : null;
            if (t !== null && Number.isFinite(t)) cues.push(Math.round(t * 100) / 100);
          }
          const scenes = spec.scenes ?? [];
          if (scenes.length) {
            const defaultTr = spec.direction?.defaultTransition ?? { type: 'dissolve', duration: 0.4 };
            const starts = xfadeStarts(
              scenes.map((s) => ({
                durationSec: typeof s.durationSec === 'number' && s.durationSec > 0 ? s.durationSec : (typeof s.minDuration === 'number' && s.minDuration > 0 ? s.minDuration : 4),
                transition: s.transition ?? defaultTr,
              })),
            );
            scenes.forEach((s, idx) => {
              const start = starts[idx] ?? 0;
              if (idx > 0 && start > 0) cues.push(Math.round(start * 100) / 100);
              for (const c of s.cues ?? []) {
                const t = typeof c.atSec === 'number' ? c.atSec : typeof c.at === 'number' ? c.at : null;
                if (t !== null && Number.isFinite(t)) cues.push(Math.round((start + t) * 100) / 100);
              }
            });
          }
        } catch { /* ignore unreadable film.json */ }
      }
      return reply(await soundOf(target, cues.length ? { cues: [...new Set(cues)].sort((a, b) => a - b) } : undefined));
    } catch (e) { return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true); }
  });

  server.tool('remux_audio', 'Swap audio into an existing MP4 via FFmpeg -c:v copy (~1s, no video re-render).', {
    project: z.string().min(1).describe('Id of the project, or full path of its folder'),
    video: z.string().min(1).describe('Existing MP4 inside the project, e.g. sorties/v01.mp4'),
    audio: z.string().min(1).describe('Mixed audio file (WAV/AAC/MP3) inside the project'),
    out: z.string().min(1).describe('Output MP4 path inside the project, e.g. sorties/v01-remux.mp4'),
  }, async ({ project, video, audio, out }) => {
    try {
      const root = await folderOf(project);
      if (!/\.mp4$/i.test(out.trim())) throw new Error(`out must be an .mp4 file (not ${out}).`);
      refuseWhatIsNotWritten([out]);
      const videoAbs = fileIn(root, video);
      const audioAbs = fileIn(root, audio);
      const outAbs = fileIn(root, out);
      if (path.resolve(videoAbs) === path.resolve(outAbs)) {
        throw new Error('out must be a different file from video.');
      }
      fs.mkdirSync(path.dirname(outAbs), { recursive: true });
      const started = Date.now();
      await runExecFile('ffmpeg', [
        '-y', '-hide_banner', '-loglevel', 'error',
        '-i', videoAbs,
        '-i', audioAbs,
        '-map', '0:v:0',
        '-map', '1:a:0',
        '-c:v', 'copy',
        '-c:a', 'aac',
        '-b:a', '192k',
        '-shortest',
        '-movflags', '+faststart',
        outAbs,
      ], { timeout: 60_000 });
      const elapsed_ms = Date.now() - started;
      const bytes = fs.statSync(outAbs).size;
      return reply({ ok: true, out, bytes, elapsed_ms, video_copied: true });
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('preview_audio', 'Inspect audio/video track without rendering frames: LUFS, true peak, silences, hits, 5 timestamps.', {
    project: z.string().min(1).describe('Id of the project, or full path of its folder'),
    path: z.string().min(1).describe('Audio or video file inside the project, e.g. voix/mix.wav or sorties/v01.mp4'),
  }, async ({ project, path: name }) => {
    try {
      const root = await folderOf(project);
      const target = fileIn(root, name);
      const started = Date.now();
      const heard = await soundOf(target);
      return reply({ ok: true, path: name, elapsed_ms: Date.now() - started, ...heard });
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('analyze_rhythm', 'Detect BPM, beats, and strong hits of a music track for direction.bpm in film.mdsl (null if no steady beat).', {
    project: z.string().min(1).describe('Id of the project, or full path of its folder'), path: z.string().min(1).describe('In the project: voix/musique.wav'),
  }, async ({ project, path: name }) => {
    try { return reply(await analyseRhythm(fileIn(await folderOf(project), name))); } catch (e) { return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true); }
  });

  server.tool('analyze_fft', 'Compute a per-frame log-spaced FFT spectrum of an audio file using ms-audio and write it to donnees/audio-fft.json (or a custom out path inside the project).', {
    id: ID,
    src: z.string().min(1).describe('Audio file relative to the project folder, e.g. voix/musique.wav'),
    fps: z.number().min(1).max(240).optional().describe('Frames per second (default 30)'),
    bands: z.number().int().min(1).max(512).optional().describe('Number of log-spaced frequency bands (default 64)'),
    out: z.string().min(1).optional().describe('Output JSON path relative to the project folder (default donnees/audio-fft.json)'),
  }, async ({ id, src, fps, bands, out }) => {
    try {
      const outRel = out ?? 'donnees/audio-fft.json';
      // The spectrum is data: it never takes the place of the film, of its promises or of what the program makes.
      if (!/\.json$/i.test(outRel.trim())) throw new Error(`out must be a .json file in the project, such as donnees/audio-fft.json (not ${outRel}).`);
      refuseWhatIsNotWritten([outRel]);
      const bin = findMsAudioBin();
      if (!bin) return reply({ ok: false, error: 'ms-audio binary not found. Build crates/ms-audio or set MDE_MS_AUDIO.' }, true);
      const root = await folderOf(id);
      const inputPath = fileIn(root, src);
      const outputPath = fileIn(root, outRel);
      fs.mkdirSync(path.dirname(outputPath), { recursive: true });
      const args = ['fft', inputPath, '--fps', String(fps ?? 30), '--bands', String(bands ?? 64), '--out', outputPath];
      const { stdout } = await runExecFile(bin, args, { timeout: 120_000, maxBuffer: 50e6 });
      const summary = JSON.parse(stdout) as { ok: boolean; out: string; frames: number; bands: number; fps: number; duration_sec: number; elapsed_ms: number };
      return reply({
        ok: true,
        out: outRel,
        frames: summary.frames,
        bands: summary.bands,
        fps: summary.fps,
        duration_sec: summary.duration_sec,
        elapsed_ms: summary.elapsed_ms,
      });
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('studio_presets', 'Query Brand Packs (/api/brands) or curated assets (/api/catalog) as compact JSON.', {
    kind: z.enum(['brands', 'fonts', 'pbr', 'hdri', 'audio']),
    query: z.string().max(120).optional(),
    limit: z.number().int().min(1).max(20).optional().describe('Default 8, max 20'),
  }, async ({ kind, query, limit }) => {
    try {
      return reply(await fetchStudioPresets({ kind, query, limit }));
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      const closed = /fetch failed|aborted/i.test(message);
      return reply({ ok: false, kind, error: closed ? 'Motion Studio is not running. Start it, then try again.' : message }, true);
    }
  });

  server.tool('verify_ai_edit', 'Validate and sanitize an AI edit plan (cuts, shots, animations, sound effects, <=70% cut ratio, overlaps, silence snapping, known icons/effects, secret redaction). Returns { ok, plan, warnings, errors, cut_ratio, removed_duration, kept_duration }.', {
    plan: z.object({
      cuts: z.array(z.object({ start: z.number(), end: z.number(), reason: z.string().optional() })).optional(),
      shots: z.array(z.object({
        id: z.string().min(1),
        start: z.number(),
        end: z.number(),
        label: z.string().optional(),
        icon: z.string().optional(),
        effect: z.string().optional(),
      })).optional(),
      animations: z.array(z.object({
        id: z.string().min(1),
        kind: z.string().min(1),
        start: z.number(),
        end: z.number(),
        target: z.string().optional(),
        params: z.record(z.unknown()).optional(),
      })).optional(),
      sound_effects: z.array(z.object({
        at: z.number(),
        name: z.string().min(1),
        gain_db: z.number().optional(),
      })).optional(),
      notes: z.string().optional(),
    }),
    total_duration: z.number().positive().describe('Total duration of the source media in seconds'),
    max_cut_ratio: z.number().min(0.05).max(1).optional().describe('Max allowed cut ratio (default 0.70)'),
    silences: z.array(z.tuple([z.number(), z.number()])).optional().describe('Detected silence intervals [start, end] in seconds for edge snapping'),
    silence_snap_tolerance: z.number().min(0).max(2).optional().describe('Edge snap tolerance in seconds (default 0.15)'),
    known_icons: z.array(z.string()).optional(),
    known_effects: z.array(z.string()).optional(),
    known_animations: z.array(z.string()).optional(),
  }, async (input) => {
    const result = verifyAiEditPlan(input);
    return reply(result, !result.ok);
  });

  server.tool('detect_silences', 'Run the native Rust ms-audio silences binary on a project media file and return speech segments, silence intervals, and duration gain.', {
    id: ID,
    src: z.string().min(1).describe('Media file path relative to the project folder, e.g. medias/rush.mp4 or voix/voice.wav'),
    threshold_db: z.number().min(-90).max(0).optional().describe('Silence threshold in dBFS (optional)'),
    min_silence: z.number().min(0.05).max(10).optional().describe('Minimum silence duration in seconds (optional)'),
  }, async ({ id, src, threshold_db, min_silence }) => {
    try {
      const bin = findMsAudioBin();
      if (!bin) {
        return reply({ ok: false, error: 'ms-audio binary not found. Build crates/ms-audio or set MDE_MS_AUDIO.' }, true);
      }
      const root = await folderOf(id);
      const inputPath = fileIn(root, src);
      const args = ['silences', inputPath];
      if (threshold_db !== undefined) args.push('--threshold-db', String(threshold_db));
      if (min_silence !== undefined) args.push('--min-silence', String(min_silence));
      const { stdout } = await runExecFile(bin, args, { timeout: 120_000, maxBuffer: 50e6 });
      const parsed = JSON.parse(stdout) as Record<string, unknown>;
      return reply({ ok: true, src, ...parsed });
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('project_media', 'List or import clips into a project medias/ folder (indexed in SQLite via local API when running, with direct folder fallback).', {
    id: ID,
    action: z.enum(['list', 'import']).default('list'),
    source_path: z.string().min(1).optional().describe('Absolute path of a local media file to import when action is "import"'),
    source_kind: z.string().min(1).max(32).optional(),
  }, async ({ id, action, source_path, source_kind }) => {
    try {
      if (action === 'import') {
        if (!source_path) return reply({ ok: false, error: 'source_path is required when action is "import"' }, true);
        const viaApi = await apiRequest<Record<string, unknown>>(`/api/films/${encodeURIComponent(id)}/media`, {
          method: 'POST',
          body: JSON.stringify({ source_path, source_kind }),
        }).catch(() => null);
        if (viaApi) return reply(viaApi);
        const root = await folderOf(id);
        const mediasDir = path.join(root, 'medias');
        fs.mkdirSync(mediasDir, { recursive: true });
        if (!fs.existsSync(source_path)) return reply({ ok: false, error: `Source file not found: ${source_path}` }, true);
        const base = path.basename(source_path);
        const dest = path.join(mediasDir, base);
        fs.copyFileSync(source_path, dest);
        const stat = fs.statSync(dest);
        return reply({ ok: true, fallback: 'fs', item: { filename: base, rel_path: `medias/${base}`, size_bytes: stat.size } });
      }
      const viaApi = await apiRequest<Record<string, unknown>>(`/api/films/${encodeURIComponent(id)}/media`).catch(() => null);
      if (viaApi) return reply(viaApi);
      const root = await folderOf(id);
      const mediasDir = path.join(root, 'medias');
      const files = fs.existsSync(mediasDir)
        ? fs.readdirSync(mediasDir).filter((f) => fs.statSync(path.join(mediasDir, f)).isFile()).map((f) => ({
            filename: f,
            rel_path: `medias/${f}`,
            size_bytes: fs.statSync(path.join(mediasDir, f)).size,
          }))
        : [];
      return reply({ ok: true, fallback: 'fs', id, files });
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('project_apply_cuts', 'Apply and persist montage cuts or detected silence ranges to montage_cuts.json for a project.', {
    id: ID,
    duration_sec: z.number().positive(),
    cuts: z.array(z.object({
      start_sec: z.number().min(0),
      end_sec: z.number().min(0),
      reason: z.string().optional(),
      active: z.boolean().optional(),
    })).optional(),
    silences: z.array(z.tuple([z.number(), z.number()])).optional(),
    margin_sec: z.number().min(0).max(2).optional(),
  }, async ({ id, duration_sec, cuts, silences, margin_sec }) => {
    try {
      const viaApi = await apiRequest<Record<string, unknown>>(`/api/films/${encodeURIComponent(id)}/cuts`, {
        method: 'POST',
        body: JSON.stringify({ duration_sec, cuts: cuts ?? [], silences: silences ?? [], margin_sec }),
      }).catch(() => null);
      if (viaApi) return reply(viaApi);
      const root = await folderOf(id);
      const allCuts = [
        ...(cuts ?? []).map((c) => ({ start_sec: c.start_sec, end_sec: c.end_sec, reason: c.reason ?? '', active: c.active ?? true })),
        ...(silences ?? []).filter(([a, b]) => b > a).map(([a, b]) => ({ start_sec: a, end_sec: b, reason: 'silence', active: true })),
      ].filter((c) => c.active && c.end_sec > c.start_sec).sort((a, b) => a.start_sec - b.start_sec);
      const removed = Math.min(duration_sec, allCuts.reduce((s, c) => s + (c.end_sec - c.start_sec), 0));
      const kept_duration = Math.max(0, Math.round((duration_sec - removed) * 1000) / 1000);
      const outPath = path.join(root, 'montage_cuts.json');
      const payload = { source_duration_sec: duration_sec, montage_duration_sec: kept_duration, cuts: allCuts };
      fs.writeFileSync(outPath, `${JSON.stringify(payload, null, 2)}\n`, 'utf8');
      return reply({ ok: true, fallback: 'fs', saved_path: outPath, kept_duration, removed_duration: Math.round(removed * 1000) / 1000, cut_count: allCuts.length });
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('sound_synth', 'Generate one of the 8 procedural 48 kHz SFX (pop, tic, boum, souffle, basse, impact, ding, declic) into <project>/sons/<filename>.wav using native ms-audio sfx (with pure-TS fallback).', {
    project: ID,
    name: z.enum(['pop', 'tic', 'boum', 'souffle', 'basse', 'impact', 'ding', 'declic']),
    pitch: z.number().min(0.4).max(2.5).optional(),
    filename: z.string().min(1).max(60).optional(),
  }, async ({ project, name, pitch, filename }) => {
    try {
      const root = await folderOf(project);
      const sonsDir = path.join(root, 'sons');
      fs.mkdirSync(sonsDir, { recursive: true });
      const safeName = (filename ?? name).replace(/[^a-z0-9_-]/gi, '-').replace(/\.wav$/i, '') || name;
      const outPath = path.join(sonsDir, `${safeName}.wav`);
      const safePitch = pitch ?? 1.0;
      const bin = findMsAudioBin();
      if (bin) {
        try {
          const { stdout } = await runExecFile(bin, ['sfx', name, outPath, '--pitch', String(safePitch)], { timeout: 30_000 });
          const parsed = JSON.parse(stdout) as Record<string, unknown>;
          return reply({ ok: true, engine: 'ms-audio', cue: `cue 1s ./sons/${safeName}.wav`, ...parsed });
        } catch { /* fall back to TS synth when binary lacks sfx subcommand */ }
      }
      const { ensureSfxLibrary } = await import('../../../packages/artistique/src/sfx.ts');
      const lib = ensureSfxLibrary(sonsDir);
      const generated = lib[name];
      if (generated && generated !== outPath) fs.copyFileSync(generated, outPath);
      const size = fs.statSync(outPath).size;
      return reply({
        ok: true,
        engine: 'ts-fallback',
        name,
        out: outPath,
        size_bytes: size,
        pitch: safePitch,
        cue: `cue 1s ./sons/${safeName}.wav`,
      });
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('uv_atlas', 'Generate a UV atlas for a triangle mesh via native ms-uv-atlas; returns compact metrics and optionally writes full JSON.', {
    positions: z.array(z.tuple([z.number(), z.number(), z.number()])).min(3),
    indices: z.array(z.number().int().min(0)).min(3),
    normals: z.array(z.tuple([z.number(), z.number(), z.number()])).optional(),
    preset: z.enum(['balanced', 'fewer-islands', 'low-stretch', 'compact']).optional(),
    marginPx: z.number().int().min(0).optional(),
    resolution: z.number().int().min(1).optional(),
    frontAxis: z.string().min(1).optional(),
    weldPositions: z.boolean().optional(),
    outputPath: z.string().min(1).optional(),
  }, async (input) => {
    try {
      return reply(await runUvAtlas(input));
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('mde_verify_scene_proof', 'Verify deterministic scene proof budgets and canonical SHA-256 digest via native ms-scene-proof (compiles optional mdsl/mdslPath via mde-lang first).', {
    mdsl: z.string().optional(),
    mdslPath: z.string().min(1).optional(),
    sceneId: z.string().optional(),
    width: z.number().int().min(0).optional(),
    height: z.number().int().min(0).optional(),
    frames: z.number().int().min(0).optional(),
    samplesPerPixel: z.number().int().min(0).optional(),
    triangleCount: z.number().int().min(0).optional(),
    seed: z.number().int().min(0).optional(),
    shutterActive: z.boolean().optional(),
    maxTriangles: z.number().int().min(0).optional(),
    maxSamples: z.number().int().min(0).optional(),
    maxFrames: z.number().int().min(0).optional(),
    maxWork: z.number().int().min(0).optional(),
  }, async (input) => {
    try {
      return reply(await runSceneProof(input));
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('mde_list_procedural_primitives', 'List deterministic procedural fields, SDF primitives, heightmap tools, sea/shore solvers, and BSDF presets via native ms-procedural-world.', {}, async () => {
    try {
      return reply(await runListProceduralPrimitives());
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('mde_validate_physics_budget', 'Estimate deterministic memory and CPU budgets for cloth, strand, and grid fluid simulations via native ms-physics.', {
    cloth: z.record(z.unknown()).nullable().optional(),
    strand: z.record(z.unknown()).nullable().optional(),
    fluid: z.record(z.unknown()).nullable().optional(),
    frames: z.number().int().min(1).optional(),
    fps: z.number().positive().optional(),
    maxMemoryMb: z.number().positive().optional(),
    maxCpuMs: z.number().positive().optional(),
  }, async (input) => {
    try {
      return reply(await runValidatePhysicsBudget(input));
    } catch (e) {
      return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true);
    }
  });

  server.tool('studio_state', 'Read or persist the Studio view state (active tab, selected project/item, active style, preview mode) via the local API.', {
    action: z.enum(['get', 'set']).default('get'),
    state: z.object({
      active_tab: z.string().optional(),
      selected_item_id: z.string().nullable().optional(),
      selected_project_id: z.string().nullable().optional(),
      active_style_id: z.string().nullable().optional(),
      preview_mode: z.enum(['auto', 'proxy', 'hd']).optional(),
      show_details: z.boolean().optional(),
      last_study_path: z.string().nullable().optional(),
      updated_at_ms: z.number().optional(),
    }).optional(),
  }, async ({ action, state }) => {
    if (action === 'set') {
      return ask('/api/studio/state', 'PUT', {
        active_tab: state?.active_tab ?? 'objets',
        selected_item_id: state?.selected_item_id ?? null,
        selected_project_id: state?.selected_project_id ?? null,
        active_style_id: state?.active_style_id ?? null,
        preview_mode: state?.preview_mode ?? 'auto',
        show_details: state?.show_details ?? false,
        last_study_path: state?.last_study_path ?? null,
        updated_at_ms: state?.updated_at_ms ?? Date.now(),
      });
    }
    return ask('/api/studio/state');
  });

  server.tool('session_hotspots', 'Fetch resource-hungry functions, subsystem breakdown, CPU/RAM/VRAM peaks, and log diagnostics for a session (latest session by default) via the local API.', {
    session_id: z.string().min(1).optional().describe('Session ID; defaults to the most recent session from GET /api/sessions'),
    scope: z.enum(['all', 'app', 'system']).optional().describe('Hotspot scope (default: all)'),
  }, async ({ session_id, scope }) => {
    const chosenScope = scope ?? 'all';
    const formatApiError = (err: unknown): string => {
      const message = err instanceof Error ? err.message : String(err);
      return /fetch failed|aborted/i.test(message)
        ? 'Motion Studio is not running. Start it, then try again.'
        : message;
    };
    try {
      let id = session_id?.trim();
      if (!id) {
        const list = await apiRequest<{ session_id?: string; id?: string }[]>('/api/sessions');
        const first = Array.isArray(list) ? list[0] : undefined;
        id = first?.session_id ?? first?.id;
        if (!id) {
          return reply({ ok: false, error: 'No sessions found.' }, true);
        }
      }
      const encodedId = encodeURIComponent(id);
      const [hotspots, diagnostics] = await Promise.all([
        apiRequest<Record<string, unknown>>(`/api/sessions/${encodedId}/hotspots?scope=${encodeURIComponent(chosenScope)}`),
        apiRequest<Record<string, unknown>>(`/api/sessions/${encodedId}/diagnostics`),
      ]);
      return reply({ ok: true, session_id: id, scope: chosenScope, hotspots, diagnostics });
    } catch (e) {
      return reply({ ok: false, error: formatApiError(e) }, true);
    }
  });
}

export interface EditPlanIssue {
  severity: 'warning' | 'error';
  code: string;
  message: string;
  path?: string;
}

export interface VerifyAiEditInput {
  plan: {
    cuts?: { start: number; end: number; reason?: string }[];
    shots?: { id: string; start: number; end: number; label?: string; icon?: string; effect?: string }[];
    animations?: { id: string; kind: string; start: number; end: number; target?: string; params?: Record<string, unknown> }[];
    sound_effects?: { at: number; name: string; gain_db?: number }[];
    notes?: string;
  };
  total_duration: number;
  max_cut_ratio?: number;
  silences?: [number, number][];
  silence_snap_tolerance?: number;
  known_icons?: string[];
  known_effects?: string[];
  known_animations?: string[];
}

export interface VerifyAiEditResult {
  ok: boolean;
  plan: {
    cuts: { start: number; end: number; reason?: string }[];
    shots: { id: string; start: number; end: number; label?: string; icon?: string; effect?: string }[];
    animations: { id: string; kind: string; start: number; end: number; target?: string; params?: Record<string, unknown> }[];
    sound_effects: { at: number; name: string; gain_db?: number }[];
    notes?: string;
  };
  warnings: EditPlanIssue[];
  errors: EditPlanIssue[];
  cut_ratio: number;
  removed_duration: number;
  kept_duration: number;
}

const round3 = (n: number) => Math.round(n * 1000) / 1000;
const redactText = (text: string): string =>
  text
    .replace(/\b(?:sk|pk|rk|ghp|gho|xox[a-z]|AIza|AKIA|ya29)[-_.]?[\w-]{12,}/g, '•••')
    .replace(/\b[\w.+-]+@[\w-]+\.[\w.-]+\b/g, '•••')
    .replace(/\b[A-Fa-f0-9]{32,}\b/g, '•••');

function snapEdge(t: number, silences: [number, number][], tol: number, isStart: boolean): { t: number; snapped: boolean } {
  if (tol <= 0 || !silences.length) return { t, snapped: false };
  let best = t;
  let bestDist = tol;
  let snapped = false;
  for (const [s, e] of silences) {
    const edge = isStart ? s : e;
    const dist = Math.abs(edge - t);
    if (dist > 0.001 && dist <= bestDist) {
      best = edge;
      bestDist = dist;
      snapped = true;
    }
  }
  return { t: best, snapped };
}

/** Pure validator/sanitizer for AI edit plans matching `crates/ms-agents/src/verify.rs`. */
export function verifyAiEditPlan(input: VerifyAiEditInput): VerifyAiEditResult {
  const warnings: EditPlanIssue[] = [];
  const errors: EditPlanIssue[] = [];
  const total = Number.isFinite(input.total_duration) && input.total_duration > 0 ? input.total_duration : 0;
  const maxRatio = typeof input.max_cut_ratio === 'number' && Number.isFinite(input.max_cut_ratio) && input.max_cut_ratio > 0
    ? Math.min(1, input.max_cut_ratio)
    : 0.70;
  const silences = input.silences ?? [];
  const snapTol = input.silence_snap_tolerance ?? 0.15;
  const clamp = (v: number) => {
    const n = Number.isFinite(v) ? v : 0;
    return total > 0 ? Math.min(total, Math.max(0, n)) : Math.max(0, n);
  };

  // 1. Cuts
  const rawCuts: { start: number; end: number; reason?: string }[] = [];
  (input.plan.cuts ?? []).forEach((cut, idx) => {
    let s = clamp(cut.start);
    let e = clamp(cut.end);
    const sSnap = snapEdge(s, silences, snapTol, true);
    if (sSnap.snapped) {
      s = sSnap.t;
      warnings.push({ severity: 'warning', code: 'CUT_SNAPPED_SILENCE', message: `cut[${idx}].start snapped to ${round3(s)}s`, path: `cuts[${idx}].start` });
    }
    const eSnap = snapEdge(e, silences, snapTol, false);
    if (eSnap.snapped) {
      e = eSnap.t;
      warnings.push({ severity: 'warning', code: 'CUT_SNAPPED_SILENCE', message: `cut[${idx}].end snapped to ${round3(e)}s`, path: `cuts[${idx}].end` });
    }
    if (e <= s + 0.001) {
      warnings.push({ severity: 'warning', code: 'INVALID_CUT_DROPPED', message: `cut[${idx}] dropped (${round3(s)}s..${round3(e)}s)`, path: `cuts[${idx}]` });
      return;
    }
    rawCuts.push({ start: round3(s), end: round3(e), ...(cut.reason ? { reason: redactText(cut.reason) } : {}) });
  });
  rawCuts.sort((a, b) => a.start - b.start || a.end - b.end);
  const cuts: { start: number; end: number; reason?: string }[] = [];
  for (const c of rawCuts) {
    const prev = cuts[cuts.length - 1];
    if (prev && c.start <= prev.end) {
      warnings.push({ severity: 'warning', code: 'CUT_OVERLAP_MERGED', message: `merged overlapping cuts (${prev.start}s..${prev.end}s) and (${c.start}s..${c.end}s)`, path: 'cuts' });
      prev.end = Math.max(prev.end, c.end);
      if (!prev.reason && c.reason) prev.reason = c.reason;
      continue;
    }
    cuts.push(c);
  }

  const removed_duration = round3(cuts.reduce((sum, c) => sum + (c.end - c.start), 0));
  const kept_duration = total > 0 ? round3(Math.max(0, total - removed_duration)) : 0;
  const cut_ratio = total > 0 ? Math.round(Math.min(1, removed_duration / total) * 10000) / 10000 : 0;
  if (total > 0 && cut_ratio > maxRatio) {
    errors.push({
      severity: 'error',
      code: 'OVER_CUT_RATIO',
      message: `edit cuts ${(cut_ratio * 100).toFixed(1)}% of source duration (${removed_duration}s / ${total}s), exceeding ${(maxRatio * 100).toFixed(1)}%`,
      path: 'cuts',
    });
  }

  // 2. Shots
  const knownIcons = new Set((input.known_icons ?? []).map((x) => x.toLowerCase()));
  const knownEffects = new Set((input.known_effects ?? []).map((x) => x.toLowerCase()));
  const rawShots: { id: string; start: number; end: number; label?: string; icon?: string; effect?: string }[] = [];
  (input.plan.shots ?? []).forEach((shot, idx) => {
    const s = round3(clamp(shot.start));
    const e = round3(clamp(shot.end));
    if (e <= s + 0.001) {
      warnings.push({ severity: 'warning', code: 'INVALID_SHOT_DROPPED', message: `shot '${shot.id}' dropped (${s}s..${e}s)`, path: `shots[${idx}]` });
      return;
    }
    let icon = shot.icon;
    if (icon && knownIcons.size > 0 && !knownIcons.has(icon.toLowerCase())) {
      warnings.push({ severity: 'warning', code: 'UNKNOWN_ICON', message: `shot '${shot.id}' references unknown icon '${icon}'`, path: `shots[${idx}].icon` });
      icon = undefined;
    }
    let effect = shot.effect;
    if (effect && knownEffects.size > 0 && !knownEffects.has(effect.toLowerCase())) {
      warnings.push({ severity: 'warning', code: 'UNKNOWN_EFFECT', message: `shot '${shot.id}' references unknown effect '${effect}'`, path: `shots[${idx}].effect` });
      effect = undefined;
    }
    rawShots.push({
      id: shot.id,
      start: s,
      end: e,
      ...(shot.label ? { label: redactText(shot.label) } : {}),
      ...(icon ? { icon } : {}),
      ...(effect ? { effect } : {}),
    });
  });
  rawShots.sort((a, b) => a.start - b.start || a.end - b.end);
  const shots: typeof rawShots = [];
  for (const shot of rawShots) {
    const prev = shots[shots.length - 1];
    if (prev && shot.start < prev.end) {
      const nextStart = round3(prev.end);
      if (shot.end <= nextStart + 0.001) {
        warnings.push({ severity: 'warning', code: 'SHOT_OVERLAP_DROPPED', message: `shot '${shot.id}' fully overlapped '${prev.id}'`, path: 'shots' });
        continue;
      }
      warnings.push({ severity: 'warning', code: 'SHOT_OVERLAP_TRIMMED', message: `shot '${shot.id}' start trimmed to ${nextStart}s`, path: 'shots' });
      shot.start = nextStart;
    }
    shots.push(shot);
  }

  // 3. Animations
  const knownAnims = new Set((input.known_animations ?? []).map((x) => x.toLowerCase()));
  const rawAnims: { id: string; kind: string; start: number; end: number; target?: string; params?: Record<string, unknown> }[] = [];
  (input.plan.animations ?? []).forEach((anim, idx) => {
    const s = round3(clamp(anim.start));
    const e = round3(clamp(anim.end));
    if (e <= s + 0.001) {
      warnings.push({ severity: 'warning', code: 'INVALID_ANIMATION_DROPPED', message: `animation '${anim.id}' dropped`, path: `animations[${idx}]` });
      return;
    }
    if (knownAnims.size > 0 && !knownAnims.has(anim.kind.toLowerCase())) {
      warnings.push({ severity: 'warning', code: 'UNKNOWN_ANIMATION', message: `animation '${anim.id}' uses unknown kind '${anim.kind}'`, path: `animations[${idx}].kind` });
      return;
    }
    rawAnims.push({ id: anim.id, kind: anim.kind, start: s, end: e, ...(anim.target ? { target: anim.target } : {}), ...(anim.params ? { params: anim.params } : {}) });
  });
  rawAnims.sort((a, b) => a.start - b.start || a.end - b.end);
  const animations: typeof rawAnims = [];
  for (const anim of rawAnims) {
    const prev = animations[animations.length - 1];
    if (prev && anim.start < prev.end) {
      const nextStart = round3(prev.end);
      if (anim.end <= nextStart + 0.001) {
        warnings.push({ severity: 'warning', code: 'ANIMATION_OVERLAP_DROPPED', message: `animation '${anim.id}' fully overlapped '${prev.id}'`, path: 'animations' });
        continue;
      }
      warnings.push({ severity: 'warning', code: 'ANIMATION_OVERLAP_TRIMMED', message: `animation '${anim.id}' start trimmed to ${nextStart}s`, path: 'animations' });
      anim.start = nextStart;
    }
    animations.push(anim);
  }

  // 4. Sound effects
  const sound_effects = (input.plan.sound_effects ?? []).map((cue, idx) => {
    const at = round3(clamp(cue.at));
    if (total > 0 && (cue.at < 0 || cue.at > total)) {
      warnings.push({ severity: 'warning', code: 'SFX_CLAMPED', message: `sound_effects[${idx}] timestamp clamped to ${at}s`, path: `sound_effects[${idx}].at` });
    }
    let gain_db = cue.gain_db;
    if (typeof gain_db === 'number') {
      const clamped = Math.min(6, Math.max(-48, gain_db));
      if (Math.abs(clamped - gain_db) > 0.001) {
        warnings.push({ severity: 'warning', code: 'SFX_GAIN_CLAMPED', message: `sound_effects[${idx}] gain clamped to ${clamped} dB`, path: `sound_effects[${idx}].gain_db` });
      }
      gain_db = clamped;
    }
    return { at, name: cue.name.trim(), ...(gain_db !== undefined ? { gain_db } : {}) };
  }).sort((a, b) => a.at - b.at);

  return {
    ok: errors.length === 0,
    plan: {
      cuts,
      shots,
      animations,
      sound_effects,
      ...(input.plan.notes ? { notes: redactText(input.plan.notes) } : {}),
    },
    warnings,
    errors,
    cut_ratio,
    removed_duration,
    kept_duration,
  };
}
