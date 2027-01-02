import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import type { Diagnostic } from '../../mde-core/src/diagnostics.ts';
import type { IrProject, IrSegment, IrSequence } from '../../mde-core/src/ir.ts';
import { loadProject, readPlans, sha256File, type Plans } from '../../mde-core/src/node/load-project.ts';
import { transcriptSchema } from '../../mde-core/src/schema.ts';
import type { CompileInput } from '../../mde-core/src/structure.ts';
import { nearestFrame, tickToSec } from '../../mde-core/src/ticks.ts';
import { openStage, previewFrameAt, type PreviewFrameResult, type Stage } from '../../mde-stage/src/node/render.ts';
import { mixSfx, sfxEvents, subtitlesOf } from './audio.ts';
import { SegmentCache } from './cache.ts';
import { ENCODER_VERSION, openEncoder, wrapH264 } from './encoder.ts';

/**
 * `quantizer`: Chrome draws and encodes by itself on the graphics chip, about four times faster and closer to
 * the source than capturing. Without such a chip, pictures are captured in JPEG 98 and encoded by x264.
 * The master always goes through lossless pictures and x264.
 */
export const PROFILES = {
  draft: { scale: 1 / 3, maxFps: 12, crf: 26, quantizer: 24, preset: 'ultrafast', capture: 'jpeg', blocking: false },
  preview: { scale: 2 / 3, maxFps: 60, crf: 20, quantizer: 24, preset: 'veryfast', capture: 'jpeg', blocking: true },
  production: { scale: 1, maxFps: 60, crf: 17, quantizer: 20, preset: 'veryfast', capture: 'jpeg', blocking: true },
  final: { scale: 1, maxFps: 60, crf: 14, quantizer: null, preset: 'medium', capture: 'png', blocking: true },
} as const;
export type RenderProfile = keyof typeof PROFILES;

/** Chrome grows a little with every picture; a new one is cheaper than running out of memory. */
const SEGMENTS_PER_BROWSER = 20;
/** Generous: measured films stay under 0.6 MB per second in 1080p. */
const BYTES_PER_SEC = 1.5e6;

export interface FilmInput { input: CompileInput; plans?: Record<string, Plans>; files: Record<string, string>; credits: Record<string, string> }
export function readFilm(projectFile: string): FilmInput {
  const input = loadProject(projectFile);
  const dir = path.dirname(path.resolve(projectFile));
  const files: Record<string, string> = {};
  const credits: Record<string, string> = {};
  const plans: Record<string, Plans> = {};
  for (const [id, a] of Object.entries((input.project as { assets?: Record<string, { src: string; plans?: string }> }).assets ?? {})) {
    files[id] = path.resolve(dir, a.src);
    const cut = a.plans ? readPlans(path.resolve(dir, a.plans)) : null;
    if (cut) plans[id] = cut;
    const credit = (input.assets?.[id]?.manifest as { attribution?: string } | undefined)?.attribution;
    if (credit) credits[id] = credit;
  }
  return { input, files, credits, plans };
}

export interface RenderOptions {
  audio: string;
  out: string;
  profile?: RenderProfile;
  cacheDir?: string;
  maxCacheMb?: number;
  sfx?: boolean;
  /** False: never use the graphics chip. */
  chip?: boolean;
  /** Called on the compiled film with a ready stage; an error in the result stops a "final" render. */
  inspect?: (stage: Stage, ir: IrProject) => Promise<Diagnostic[]>;
  onSegment?: (done: number, total: number, reused: boolean) => void;
}
export interface FilmStats { frames: number; seconds: number; segments: number; rendered: number; reused: number; sounds: number; clipped: number; chip: string | null; spent: Record<string, number>; elapsedSec: number; secPerFrame: number | null }
export interface FilmResult { ok: boolean; diagnostics: Diagnostic[]; ir: IrProject | null; stats?: FilmStats }

export interface LivePreviewOptions {
  /** Single timestamp in seconds to preview. */
  timeSec?: number;
  /** Multiple timestamps in seconds to preview in order. */
  timestampsSec?: number[];
  /** Render profile controlling scale and blocking rules (defaults to `'preview'`). */
  profile?: RenderProfile;
  /** Image format returned for each captured frame (defaults to `'jpeg'`). */
  format?: 'png' | 'jpeg';
  /** JPEG quality (1-100) when `format` is `'jpeg'`. */
  quality?: number;
  /** Cache directory for decoded video clips. */
  cacheDir?: string;
  /** Optional reusable stage; when passed, it is not closed automatically. */
  stage?: Stage;
  /** Optional precompiled IR to avoid recompiling when scrubbing. */
  ir?: IrProject;
  /** Optional last loaded sequence for skipping redundant reloads. */
  loadedSequence?: IrSequence | null;
}

export interface LivePreviewResult {
  ok: boolean;
  diagnostics: Diagnostic[];
  ir: IrProject | null;
  frames: PreviewFrameResult[];
  loadedSequence: IrSequence | null;
  reusedStage: boolean;
  spentMs: number;
}

/**
 * Compiles (unless `opts.ir` is provided) and captures preview frames at one or more
 * timestamps without running a full MP4 encode. Reuses the stage/sequence cache when given.
 */
export async function syncLivePreview(film: FilmInput, opts: LivePreviewOptions = {}): Promise<LivePreviewResult> {
  const t0 = performance.now();
  const profileName = opts.profile ?? 'preview';
  const profile = PROFILES[profileName];
  const format = opts.format ?? 'jpeg';
  const ownedStage = !opts.stage;
  const stage = opts.stage ?? await openStage({
    files: film.files,
    plans: film.plans ?? {},
    credits: film.credits,
    scale: profile.scale,
    capture: format,
    cacheDir: opts.cacheDir ?? path.join(process.env.MDE_CACHE_DIR ?? '.media-cache', 'mde8/clips'),
  });
  try {
    let ir: IrProject | null = opts.ir ?? null;
    let diagnostics: Diagnostic[] = [];
    let ok = true;
    if (!ir) {
      const compiled = await stage.compile(film.input);
      ir = compiled.ir;
      diagnostics = compiled.diagnostics;
      ok = compiled.ok;
    }
    if (!ir || (!ok && profile.blocking)) {
      return {
        ok: false,
        diagnostics,
        ir,
        frames: [],
        loadedSequence: opts.loadedSequence ?? null,
        reusedStage: !ownedStage,
        spentMs: Math.round((performance.now() - t0) * 100) / 100,
      };
    }
    const errors = diagnostics.filter((d) => d.severity === 'error').length;
    const banner = errors ? `BROUILLON : ${errors} erreur${errors > 1 ? 's' : ''} à corriger` : undefined;
    const requested = opts.timestampsSec?.length ? opts.timestampsSec : [opts.timeSec ?? 0];
    let loadedSequence: IrSequence | null = opts.loadedSequence ?? null;
    const frames: PreviewFrameResult[] = [];
    for (const timeSec of requested) {
      const frame = await previewFrameAt(stage, ir, timeSec, {
        format,
        quality: opts.quality,
        loadedSequence,
        banner,
      });
      loadedSequence = frame.sequence;
      frames.push(frame);
    }
    return {
      ok: true,
      diagnostics,
      ir,
      frames,
      loadedSequence,
      reusedStage: !ownedStage,
      spentMs: Math.round((performance.now() - t0) * 100) / 100,
    };
  } finally {
    if (ownedStage) await stage.close();
  }
}

export async function renderFilm(film: FilmInput, o: RenderOptions): Promise<FilmResult> {
  const t0 = performance.now();
  /** Where the time goes, in seconds. */
  const spent: Record<string, number> = {};
  const timed = async <T,>(step: string, work: () => T | Promise<T>): Promise<T> => {
    const start = performance.now();
    try { return await work(); } finally { spent[step] = Math.round(((spent[step] ?? 0) + (performance.now() - start) / 1000) * 100) / 100; }
  };
  const name = o.profile ?? 'production';
  const profile = PROFILES[name];
  const transcript = transcriptSchema.safeParse(film.input.transcript);
  if (transcript.success && transcript.data.audioSha256 !== sha256File(o.audio)) throw new Error('Cette narration n’est pas celle qui a été alignée : les images seraient décalées. Refaire l’alignement.');

  const cache = new SegmentCache(o.cacheDir ?? path.join(process.env.MDE_CACHE_DIR ?? '.media-cache', 'mde8/segments'));
  const out = path.resolve(o.out);
  const base = out.replace(/\.mp4$/i, '');
  const clips = path.join(path.dirname(cache.dir), 'clips');
  const started = Date.now();
  const options = { files: film.files, plans: film.plans ?? {}, credits: film.credits, scale: profile.scale, capture: profile.capture as 'png' | 'jpeg' | 'canvas', cacheDir: clips };
  let stage = await openStage(profile.quantizer !== null && o.chip !== false ? { ...options, capture: 'canvas' } : options);
  let chip: string | null = null;
  const temporary = [`${base}.mix.wav`, `${base}.list.txt`, `${base}.partial.mp4`];
  try {
    if (profile.quantizer !== null && o.chip !== false) {
      chip = await stage.chip();
      if (chip) options.capture = 'canvas';
      else { await stage.close(); stage = await openStage(options); }
    }
    const { ok, diagnostics, ir } = await timed('compile', () => stage.compile(film.input));
    if (!ir || (!ok && profile.blocking)) return { ok: false, diagnostics, ir };
    if (name === 'final') {
      const unverified = diagnostics.filter((d) => d.code === 'MDE8_MEDIA_UNVERIFIED');
      if (unverified.length) return { ok: false, diagnostics: diagnostics.map((d) => (unverified.includes(d) ? { ...d, severity: 'error' as const } : d)), ir };
      const seen = (await o.inspect?.(stage, ir)) ?? [];
      diagnostics.push(...seen);
      if (seen.some((d) => d.severity === 'error')) return { ok: false, diagnostics, ir };
    }
    const errors = diagnostics.filter((d) => d.severity === 'error').length;
    const banner = errors ? `BROUILLON : ${errors} erreur${errors > 1 ? 's' : ''} à corriger` : '';

    // Every picture kept has the same global number in all segments, so none is lost at a joint.
    const step = Math.max(1, Math.round(ir.fps.num / ir.fps.den / profile.maxFps));
    const fps = { num: ir.fps.num, den: ir.fps.den * step };
    const kept = (s: IrSegment) => Array.from({ length: s.endFrame - s.startFrame }, (_, i) => s.startFrame + i).filter((f) => f % step === 0);
    const ffmpeg = execFileSync('ffmpeg', ['-version'], { encoding: 'utf8' }).split('\n')[0];
    const digest = new Map<string, string>();
    const contentOf = (id: string) => { let d = digest.get(id); if (!d) digest.set(id, (d = [film.files[id]!, ...(film.plans?.[id] ? [...film.plans[id].plans.map((x) => x.file), ...Object.values(film.plans[id].decor)].map((f) => path.join(film.plans![id]!.dir, f)) : [])].map(sha256File).join())); return d; };
    const jobs: { seq: IrSequence; frames: number[]; key: string }[] = [];
    for (const seq of ir.sequences) for (const s of seq.segments) {
      const media = [...new Set([...seq.objects.filter((x) => x.register === 'media').map((x) => String(x.props.asset)), ...seq.stations.flatMap((x) => x.decor ?? [])])].sort().map((id) => [id, contentOf(id), film.credits[id]]);
      const frames = kept(s);
      if (!frames.length) continue;
      const key = SegmentCache.key({ picture: s.fingerprint, media, stage: stage.version, ffmpeg, encoder: ENCODER_VERSION, profile, chip, step, phase: (frames[0]! - s.startFrame), banner });
      cache.pin(key);
      jobs.push({ seq, frames, key });
    }
    const total = jobs.reduce((n, j) => n + j.frames.length, 0);

    const missing = jobs.map((j) => cache.find(j.key, j.frames.length) === null);
    const seconds = tickToSec(ir.totalTicks);
    fs.mkdirSync(path.dirname(out), { recursive: true });
    for (const dir of new Set([cache.dir, path.dirname(out)])) {
      const disk = fs.statfsSync(dir);
      const need = seconds * BYTES_PER_SEC * profile.scale ** 2 * 2 + 200e6;
      if (disk.bavail * disk.bsize < need) throw new Error(`Espace insuffisant dans ${dir} : ${Math.ceil(need / 1e9)} Go libres nécessaires.`);
    }

    const journal = `${base}.render.jsonl`;
    const log = (x: object) => fs.appendFileSync(journal, `${JSON.stringify({ at: new Date().toISOString(), ...x })}\n`);
    log({ event: 'start', profile: name, segments: jobs.length, toRender: missing.filter(Boolean).length });
    let loaded: IrSequence | null = null;
    let inBrowser = 0;
    let rendered = 0;
    let drawn = 0;
    for (const [i, j] of jobs.entries()) {
      // Two identical segments in one film are drawn once.
      const reused = !missing[i] || cache.find(j.key, j.frames.length) !== null;
      if (!reused) {
        if (inBrowser === SEGMENTS_PER_BROWSER) {
          await stage.close();
          stage = await openStage(options);
          loaded = null;
          inBrowser = 0;
        }
        if (loaded !== j.seq) {
          if (banner) await stage.banner(banner);
          await timed('load', () => stage.load(ir, j.seq));
          loaded = j.seq;
        }
        if (chip) {
          const h264 = await timed('draw', () => stage.encode(j.frames, fps.num / fps.den, profile.quantizer!));
          await timed('wrap', () => wrapH264(h264, cache.file(j.key), fps));
        } else await timed('draw', async () => {
          const encoder = openEncoder(cache.file(j.key), fps, profile);
          try { for (const f of j.frames) await encoder.write(await stage.frame(f)); } catch (e) { await encoder.abort(); throw e; }
          await encoder.end();
        });
        const written = await timed('verify', () => countFrames(cache.file(j.key)));
        if (written !== j.frames.length) throw new Error(`Segment ${i} : ${written} images écrites, ${j.frames.length} attendues.`);
        cache.commit(j.key, written);
        inBrowser += 1;
        rendered += 1;
        drawn += written;
      }
      log({ event: 'segment', index: i, key: j.key, reused });
      o.onSegment?.(i + 1, jobs.length, reused);
    }

    const events = o.sfx === false ? [] : sfxEvents(ir);
    const { clipped } = events.length ? await timed('sounds', () => mixSfx(o.audio, events, temporary[0]!)) : { clipped: 0 };
    fs.writeFileSync(temporary[1]!, jobs.map((j) => `file '${cache.file(j.key).replaceAll('\\', '/').replaceAll("'", "'\\''")}'`).join('\n'));
    await timed('assemble', () => execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'concat', '-safe', '0', '-i', temporary[1]!, '-i', events.length ? temporary[0]! : o.audio, '-map', '0:v', '-map', '1:a', '-c:v', 'copy', '-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart', temporary[2]!]));
    const frames = countFrames(temporary[2]!);
    if (frames !== total) throw new Error(`${frames} images dans le film, ${total} attendues : film refusé.`);
    await timed('verify', () => checkSync(temporary[2]!, fps));
    fs.renameSync(temporary[2]!, out);
    if (transcript.success) fs.writeFileSync(`${base}.srt`, subtitlesOf(transcript.data));
    cache.prune((o.maxCacheMb ?? 8000) * 1e6);
    pruneClips(clips, started, 4e9);
    const elapsed = (performance.now() - t0) / 1000;
    log({ event: 'done', rendered, reused: jobs.length - rendered, elapsedSec: elapsed });
    return { ok: true, diagnostics, ir, stats: { frames, seconds, segments: jobs.length, rendered, reused: jobs.length - rendered, sounds: events.length, clipped, chip, spent, elapsedSec: Math.round(elapsed * 10) / 10, secPerFrame: drawn ? Math.round((elapsed / drawn) * 1000) / 1000 : null } };
  } finally {
    await stage.close();
    for (const f of temporary) fs.rmSync(f, { force: true });
  }
}

/** Decoded clips are the heaviest leftovers. Those used by this film are kept, whatever their size. */
export function pruneClips(dir: string, usedSince: number, maxBytes: number): void {
  if (!fs.existsSync(dir)) return;
  const list = fs.readdirSync(dir, { withFileTypes: true }).filter((d) => d.isDirectory() && /^[0-9a-f]{20}(\.\d+\.partial)?$/.test(d.name)).map((d) => {
    const full = path.join(dir, d.name);
    return { full, at: fs.statSync(full).mtimeMs, size: fs.readdirSync(full).reduce((n, f) => n + fs.statSync(path.join(full, f)).size, 0) };
  }).sort((a, b) => a.at - b.at);
  let total = list.reduce((n, x) => n + x.size, 0);
  for (const x of list) {
    if (total <= maxBytes || x.at >= usedSince) break;
    fs.rmSync(x.full, { recursive: true, force: true });
    total -= x.size;
  }
}

export function countFrames(file: string): number {
  return Number(execFileSync('ffprobe', ['-v', 'error', '-select_streams', 'v', '-count_packets', '-show_entries', 'stream=nb_read_packets', '-of', 'csv=p=0', file], { encoding: 'utf8' }).trim().replace(/,$/, ''));
}

/** Every picture sits on its own instant, and sound and picture end together. */
export function checkSync(file: string, fps: { num: number; den: number }): number {
  const probe = (args: string[]) => execFileSync('ffprobe', ['-v', 'error', ...args, '-of', 'csv=p=0', file], { encoding: 'utf8', maxBuffer: 256 << 20 }).trim();
  const one = fps.den / fps.num;
  const times = probe(['-select_streams', 'v', '-show_entries', 'packet=pts_time']).split(/\s+/).map((x) => Number(x.replace(/,$/, ''))).sort((a, b) => a - b);
  for (const p of [0, 0.25, 0.5, 0.75, 1]) {
    const i = Math.round(p * (times.length - 1));
    if (Math.abs(times[i]! - times[0]! - i * one) > one) throw new Error(`Image ${i} décalée de ${(times[i]! - i * one).toFixed(3)} s : film refusé.`);
  }
  const [v, a] = ['v', 'a'].map((s) => Number(probe(['-select_streams', s, '-show_entries', 'stream=duration']).replace(/,$/, '')));
  const gap = Math.abs(v! - a!);
  if (gap > one + 0.001) throw new Error(`Son et image finissent à ${gap.toFixed(3)} s d’écart : film refusé.`);
  return gap;
}
