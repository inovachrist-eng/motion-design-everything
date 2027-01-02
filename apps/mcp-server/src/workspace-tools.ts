/** The workspace: one project is one folder. The program keeps it, so the window and the AI always see the same films. */
import { execFile } from 'node:child_process';
import fs from 'node:fs';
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
import { findMsAudioBin, soundOf } from './sound.ts';
import { essentialFor, skillChapter } from './skills-loader.ts';

const runExecFile = promisify(execFile);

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
}
