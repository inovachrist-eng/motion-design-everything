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

  server.tool('project_create', 'Create a project folder in the workspace. Returns its id, the essential, the tastes of the person and what the atelier already has for this idea. Then get_skill "mde/methode" once, and write with project_write: film.mdsl (made with the project, still without a scene), media in medias/, narration in voix/voix.wav.', {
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

  server.tool('project_remarks', 'What the person thinks of the video, left on the picture itself: second, place (x and y from 0 to 1), scene, words. Without remark_id: those still to do (all with every true). With remark_id: write in answer, in their language and in one sentence, what you changed; done true closes it.', {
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

  server.tool('project_open', 'Put a project on the screen of the person, in its own tab of Motion Studio. Use it when they name another film than the one you work on. What is open stays open.', { id: ID }, ({ id }) => ask(`/api/films/${encodeURIComponent(id)}/show`, 'POST'));

  server.tool('project_render', 'Put a project in the render queue of Motion Studio. Returns at once: follow it with project_render_status. draft and preview are drawn at 24 images per second whatever film.mdsl says: judge a fast movement on production, or with project_preview around.', {
    id: ID, profile: z.enum(['draft', 'preview', 'production']).optional(),
  }, ({ id, profile }) => ask(`/api/films/${encodeURIComponent(id)}/renders`, 'POST', { profile: profile ?? null, priority: null }));

  server.tool('project_render_status', 'Follow a queued render, or cancel it. With wait_sec, answers only when it ends or when that time is over (wait_sec: 110 is recommended, capped at 150s to stay below MCP client timeouts). A finished one comes with twelve moments of the video in one picture.', {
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

  server.tool('project_share', 'Make a light copy of a finished video, to send by message or post: about the size asked, beside the original, which stays whole.', {
    id: ID, video: z.string().optional().describe('Name in sorties/, for instance v02.mp4. The latest by default'),
    megabytes: z.number().min(2).max(200).optional().describe('10 by default'),
  }, async ({ id, video, megabytes }) => {
    try { return reply(await shareCopy(await folderOf(id), video, megabytes ?? 10)); } catch (e) { return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true); }
  });

  server.tool('project_export', 'Take a finished film out of Motion Studio, into partage/ of the project: gif (loops, colours chosen from the whole film), mp4 (as it is, or under a size), projet (a zip of the whole project). Waits up to wait_sec and tells how far it is; call it again with export_id to go on waiting, or with cancel to stop. Never convert with a command of your own: this one is followed by the window, and stops cleanly.', {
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

  server.tool('check_sound', 'Check a sound without hearing it: loudness, peak, sub-bass level, low/high impact hits, silences, sync against film.json cues/cuts, an end cut short, and its shape as a row of digits (0 silent, 9 full), with what to correct and 5 key timestamps. For the music before the render, or for the finished video. Do not write a script for that.', {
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

  server.tool('remux_audio', 'Fast audio-only remux into an existing MP4 using FFmpeg stream copy (-c:v copy) so audio tweaks finish in ~1 second without re-rendering video frames.', {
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

  server.tool('preview_audio', 'Extract and inspect the audio track (or standalone WAV/MP3) without rendering video frames: returns LUFS, true peak, silences, low/high hits, and 5 key timestamps.', {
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

  server.tool('analyze_rhythm', 'Hear the tempo of a piece of music: beats per minute, the second of each beat, and the strongest hits. Put bpm in direction.bpm of film.mdsl: every component then receives temps, the beat of the film. bpm is null when no steady beat is heard.', {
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
}
