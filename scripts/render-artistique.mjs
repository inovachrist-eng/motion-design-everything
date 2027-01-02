#!/usr/bin/env node
/**
 * Motion Studio V5 Adaptive Chunked Renderer for @motion-studio/artistique: draws a film.mdsl.
 * - Hardware-aware adaptive concurrency (on <=4 threads or <=9GB RAM: 2 workers when 2.5 GB are free, else 1),
 *   capped FFmpeg `-threads`, and BELOW_NORMAL child priority so the host OS stays responsive.
 * - Profiles: `--profile draft|preview|production`, `--only-scenes id1,id2`, `--preview-only`.
 * - Ephemeral OS temp Chrome profiles + LRU cache pruning (`--max-cache-mb 400`).
 * - Frame-exact Audio/Voice/Scene synchronization: captures `msedge-tts` Word/Sentence boundaries,
 *   voice-driven scene durations, zero-drift `aresample=async=1:first_pts=0`, and dynamic
 *   `sidechaincompress` music ducking.
 */
import crypto from 'node:crypto';
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { compile as compileTailwind } from 'tailwindcss';
import { compileSceneHtml, getDimensions } from '../packages/artistique/src/compiler.ts';
import { resolveExternalTokensAndVision } from '../packages/artistique/src/contracts.ts';
import { resolveMdeProject } from '../packages/artistique/src/resolver.ts';
import { highlightBlockWithShiki } from '../packages/artistique/src/shiki.ts';
import { collectSceneSfxEvents, resolveCueSound } from '../packages/artistique/src/sfx.ts';
import { creditFor, genreOf, soundCredits, transcriptWords, writeCredits, xfadeStarts } from '../packages/artistique/src/son.ts';
import { validateMdeStrict } from '../packages/artistique/src/validate.ts';
import { validateMdeProjectMultilevel } from '../packages/artistique/src/validator-v7.ts';
import { Engine3d, engine3dMark, filesOf, findEngine3d, HOW_TO_GET, withCode, withFiles } from '../packages/artistique/src/moteur-3d.ts';
import { alike, DIRECT_FLAG, directInput, directScript, TIDY_EVERY } from '../packages/artistique/src/direct-picture.ts';
import { scene3dOf } from '../packages/artistique/src/scene-use.ts';
import { drawingFlags, findChrome } from '../packages/mde-stage/src/node/chrome.ts';
import { loadFilmSpec } from '../packages/mde-native/src/index.ts';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

/** A cut has no length: the next scene starts on its own first picture. */
const transitionSec = (tr) => (tr.type === 'cut' ? 0 : Math.min(0.6, Math.max(0.2, Number(tr.duration ?? 0.4))));

/** `power` is the share of the computer the person leaves to a render: discret, normal or maximum. */
export function computeAdaptiveConfig(freeRamGb = os.freemem() / 1024 ** 3, power = 'normal') {
  const logicalCores = Math.max(1, os.availableParallelism ? os.availableParallelism() : os.cpus().length);
  const totalRamGb = os.totalmem() / 1024 ** 3;
  // A second scene at once costs about 500 MB and shortens the render, even on two cores: measured. Only when that memory is free now.
  const small = logicalCores <= 4 || totalRamGb <= 9;
  const roomForTwo = power === 'maximum' ? 1.5 : 2.5;
  const usual = small ? (logicalCores >= 4 && freeRamGb >= roomForTwo ? 2 : 1) : Math.min(power === 'maximum' ? 4 : 3, Math.floor(logicalCores / 2));
  const defaultConcurrency = power === 'discret' ? 1 : usual;
  const ffmpegThreads = Math.max(1, Math.min(2, Math.floor(logicalCores / 2)));
  return { logicalCores, totalRamGb: Number(totalRamGb.toFixed(1)), defaultConcurrency, ffmpegThreads };
}

export function buildVideoEncoderArgs(encoder, profile, ffThreads) {
  switch (encoder) {
    case 'h264_qsv':
      return ['-c:v', 'h264_qsv', '-preset', 'medium', '-global_quality', String(Number(profile.crf) - (profile.preferHw ? 0 : 2))];
    case 'h264_nvenc':
      return ['-c:v', 'h264_nvenc', '-preset', 'p4', '-cq', profile.crf];
    case 'h264_amf':
      return ['-c:v', 'h264_amf', '-quality', 'balanced', '-qp_i', profile.crf, '-qp_p', profile.crf];
    case 'libx264':
    default:
      return ['-c:v', 'libx264', '-preset', profile.preset, '-crf', profile.crf, '-threads', String(ffThreads)];
  }
}

export function detectBestVideoEncoder(preferred = 'auto', candidates = ['h264_nvenc', 'h264_qsv', 'h264_amf']) {
  const map = { qsv: 'h264_qsv', nvenc: 'h264_nvenc', amf: 'h264_amf', x264: 'libx264' };
  if (preferred !== 'auto' && map[preferred]) return map[preferred];
  for (const candidate of candidates) {
    const res = spawnSync(
      'ffmpeg',
      ['-v', 'error', '-f', 'lavfi', '-i', 'color=c=black:s=128x128:d=0.05', '-c:v', candidate, '-f', 'null', '-'],
      { encoding: 'utf8', timeout: 10_000 },
    );
    if (res.status === 0) return candidate;
  }
  return 'libx264';
}

function lowerPriority(pid) {
  if (!pid) return;
  try {
    os.setPriority(pid, os.constants.priority.PRIORITY_BELOW_NORMAL);
  } catch {
    // ignore if unsupported
  }
}

/**
 * Drops the oldest cache files above `maxMb`. Files whose stem is in `pinnedStems`
 * belong to the current render and are never removed, even if that exceeds the cap.
 */
export function pruneCacheLru(cacheDir, maxMb, pinnedStems = new Set()) {
  if (!fs.existsSync(cacheDir) || maxMb <= 0) return;
  const maxBytes = maxMb * 1024 * 1024;
  const entries = fs
    .readdirSync(cacheDir, { withFileTypes: true })
    .filter((d) => d.isFile() && /^(scene-|batch-|vbatch-|tts-|concat-|film-)/.test(d.name))
    .map((d) => {
      const full = path.join(cacheDir, d.name);
      const st = fs.statSync(full);
      return { full, stem: d.name.split('.')[0], size: st.size, mtimeMs: st.mtimeMs };
    })
    .sort((a, b) => a.mtimeMs - b.mtimeMs);

  let total = entries.reduce((acc, e) => acc + e.size, 0);
  for (const e of entries) {
    if (total <= maxBytes) break;
    if (pinnedStems.has(e.stem)) continue;
    try {
      fs.unlinkSync(e.full);
      total -= e.size;
    } catch {
      // ignore
    }
  }
}

/**
 * Computes a deterministic 16-char SHA-256 key covering every input that affects the final MP4.
 * Used to skip FFmpeg assembly and mastering completely when nothing in the film changed.
 */
export function computeWholeFilmCacheKey(input) {
  return crypto.createHash('sha256').update(JSON.stringify({ version: 'wf1', ...input })).digest('hex').slice(0, 16);
}

function isCutTransitionEntry(tr) {
  if (!tr) return true;
  if (typeof tr === 'string') return tr.trim().toLowerCase() === 'cut';
  return tr.type === 'cut' || transitionSec(tr) === 0;
}

/**
 * Partitions consecutive `cut` scenes (no xfade transition between them) into fast
 * `-c copy` concat batches while preserving exact `xfade` joins at dissolve/transition boundaries.
 *
 * `transitions` (optional) holds the incoming transition for each scene index (string or `{ type, duration }`);
 * when omitted, reads `sceneJobs[i]?.scene?.transition`.
 *
 * Returns `Array<{ mode: 'copy' | 'xfade', jobs: Array<any>, startIndex: number }>`.
 */
export function planConcatGroups(sceneJobs, transitions) {
  if (!Array.isArray(sceneJobs) || sceneJobs.length === 0) return [];
  if (sceneJobs.length === 1) {
    return [{ mode: 'copy', jobs: [sceneJobs[0]], startIndex: 0 }];
  }

  const groups = [];
  const incomingTr = (i) =>
    Array.isArray(transitions) ? transitions[i] : sceneJobs[i]?.scene?.transition;

  let current = { mode: 'copy', jobs: [sceneJobs[0]], startIndex: 0 };
  for (let i = 1; i < sceneJobs.length; i++) {
    const tr = incomingTr(i);
    if (isCutTransitionEntry(tr)) {
      if (current.mode === 'copy') {
        current.jobs.push(sceneJobs[i]);
      } else {
        groups.push(current);
        current = { mode: 'copy', jobs: [sceneJobs[i]], startIndex: i };
      }
    } else if (current.mode === 'xfade') {
      current.jobs.push(sceneJobs[i]);
    } else if (current.jobs.length === 1) {
      current.mode = 'xfade';
      current.jobs.push(sceneJobs[i]);
    } else {
      const anchor = current.jobs.pop();
      groups.push(current);
      current = { mode: 'xfade', jobs: [anchor, sceneJobs[i]], startIndex: i - 1 };
    }
  }
  groups.push(current);
  return groups;
}

function getCheckpointPath(cacheDir, filmKey) {
  return path.join(cacheDir, `checkpoint-${filmKey}.json`);
}

/**
 * Loads a per-scene resume checkpoint for `filmKey`.
 * Guards against mismatched `filmKey`, corrupt JSON, and stale/deleted/empty scene MP4s.
 */
export function loadRenderCheckpoint(cacheDir, filmKey) {
  const empty = { filmKey, completedScenes: {}, updatedAt: null };
  if (!cacheDir || !filmKey) return empty;
  const cpPath = getCheckpointPath(cacheDir, filmKey);
  if (!fs.existsSync(cpPath)) return empty;
  try {
    const parsed = JSON.parse(fs.readFileSync(cpPath, 'utf8'));
    if (!parsed || typeof parsed !== 'object' || parsed.filmKey !== filmKey) return empty;
    const raw = parsed.completedScenes;
    if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return empty;
    const valid = {};
    for (const [sceneKey, entry] of Object.entries(raw)) {
      if (!entry || typeof entry !== 'object') continue;
      const mp4Path = entry.mp4Path;
      if (typeof mp4Path !== 'string' || !mp4Path) continue;
      try {
        if (fs.statSync(mp4Path).size > 0) valid[sceneKey] = entry;
      } catch {
        // Skip deleted or unreadable scene MP4.
      }
    }
    return {
      filmKey,
      completedScenes: valid,
      updatedAt: typeof parsed.updatedAt === 'string' ? parsed.updatedAt : null,
    };
  } catch {
    return empty;
  }
}

/**
 * Persists completed scene MP4s for `filmKey` atomically to `checkpoint-<filmKey>.json`.
 */
export function saveRenderCheckpoint(cacheDir, filmKey, completedScenes = {}) {
  fs.mkdirSync(cacheDir, { recursive: true });
  const cpPath = getCheckpointPath(cacheDir, filmKey);
  const tmpPath = `${cpPath}.tmp`;
  const payload = {
    version: 1,
    filmKey,
    updatedAt: new Date().toISOString(),
    completedScenes,
  };
  fs.writeFileSync(tmpPath, JSON.stringify(payload, null, 2), 'utf8');
  renameWhenFree(tmpPath, cpPath);
  return cpPath;
}

/**
 * Deletes `checkpoint-<filmKey>.json` once final film assembly succeeds.
 */
export function clearRenderCheckpoint(cacheDir, filmKey) {
  if (!cacheDir || !filmKey) return false;
  const cpPath = getCheckpointPath(cacheDir, filmKey);
  if (!fs.existsSync(cpPath)) return false;
  fs.rmSync(cpPath, { force: true });
  return true;
}

/**
 * Renames a finished file. On Windows an antivirus or a file explorer may hold it for a moment: wait for it,
 * rather than lose a whole render for a tenth of a second.
 */
export function renameWhenFree(from, to, patienceMs = 15_000, rename = fs.renameSync) {
  for (const until = Date.now() + patienceMs; ;) {
    try { rename(from, to); return; } catch (e) {
      if (!['EBUSY', 'EPERM', 'EACCES'].includes(e.code) || Date.now() >= until) throw e;
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 100);
    }
  }
}

/**
 * The next scene for a worker. Two scenes of the 3D engine at once take five times longer than one (measured: 51 s against 9 s):
 * while one is drawn, the other worker takes a scene of the page. Nothing when only such scenes are left.
 */
export function nextScene(queue, engineBusy, usesEngine) {
  const at = engineBusy ? queue.findIndex((j) => !usesEngine(j)) : 0;
  return at < 0 ? undefined : queue.splice(at, 1)[0];
}

/**
 * Runs FFmpeg into a temporary file, then renames it. A failure throws and leaves no
 * partial output behind, so a broken merge can neither ship nor be reused from cache.
 */
export function runFfmpegAtomic(args, outPath, label) {
  const tmpPath = `${outPath}.tmp.mp4`;
  const res = spawnSync('ffmpeg', [...args, tmpPath], { encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 });
  if (res.status !== 0 || !fs.existsSync(tmpPath) || fs.statSync(tmpPath).size === 0) {
    fs.rmSync(tmpPath, { force: true });
    throw new Error(`FFmpeg ${label} failed: ${(res.stderr || res.error?.message || 'no output').slice(-600)}`);
  }
  renameWhenFree(tmpPath, outPath);
}

/**
 * Auto-sizes LRU cache ceiling for long renders (10–30 min) when no explicit `--max-cache-mb` is given.
 */
export function computeAdaptiveCacheMb(totalDurationSec, explicitMaxMb) {
  if (typeof explicitMaxMb === 'number' && Number.isFinite(explicitMaxMb) && explicitMaxMb > 0) {
    return explicitMaxMb;
  }
  const dur = Math.max(0, Number(totalDurationSec || 0));
  return Math.max(400, Math.min(4096, Math.ceil(dur * 1.4)));
}

const PROFILES = {
  draft: { scale: 0.6667, fps: 24, preset: 'ultrafast', crf: '24', jpegQuality: 86, optimizeForSpeed: true, preferHw: true },
  preview: { scale: 1.0, fps: 24, preset: 'veryfast', crf: '20', jpegQuality: 92, optimizeForSpeed: false, preferHw: false },
  production: { scale: 1.0, fps: 30, preset: 'fast', crf: '17', jpegQuality: 96, optimizeForSpeed: false, preferHw: false },
};

/**
 * Pure FFmpeg audio-plan builder for a single scene.
 * Supports `voiceover`, `silent`, `clip-audio`, and ducked `voiceover + clipAudio` with per-scene lead-in.
 */
export function buildSceneAudioPlan(opts) {
  const mode = opts.narrationMode || 'voiceover';
  const durStr = Number(opts.durationSec || 4).toFixed(4);
  const leadInMs = Math.max(0, Math.round(Number(opts.leadInSec ?? 0.35) * 1000));
  const clipStart = Math.max(0, Number(opts.clipTrimStart ?? 0)).toFixed(3);
  const clipVol = Number(opts.clipVolume ?? (mode === 'clip-audio' ? 1.0 : 0.25)).toFixed(2);
  const fadeIn = Math.max(0, Number(opts.clipFadeIn ?? 0.2)).toFixed(2);
  const fadeOut = Math.max(0, Number(opts.clipFadeOut ?? 0.25)).toFixed(2);
  const fadeOutStart = Math.max(0, Number(opts.durationSec || 4) - Number(fadeOut)).toFixed(2);

  const inputs = [];
  const chains = [];
  const hasVoice = mode === 'voiceover' && Boolean(opts.voicePath);
  const hasClip = Boolean(opts.clipAudioPath);
  const hasSfx = Boolean(opts.sfxPath);

  if (mode === 'silent') {
    inputs.push('-f', 'lavfi', '-t', durStr, '-i', 'anullsrc=r=48000:cl=stereo');
    let lastLabel = '[1:a]';
    if (hasSfx) {
      inputs.push('-i', opts.sfxPath);
      chains.push(`[2:a]volume=0.20,apad=whole_dur=${durStr}[s]`);
      chains.push(`[1:a][s]amix=inputs=2:duration=first:normalize=0,atrim=0:${durStr},asetpts=PTS-STARTPTS,aresample=async=1:first_pts=0[aout]`);
      lastLabel = '[aout]';
    } else {
      chains.push(`[1:a]atrim=0:${durStr},asetpts=PTS-STARTPTS,aresample=async=1:first_pts=0[aout]`);
      lastLabel = '[aout]';
    }
    return { inputs, filterComplex: chains.join(';'), outLabel: lastLabel };
  }

  if (mode === 'clip-audio' && hasClip) {
    inputs.push('-i', opts.clipAudioPath);
    chains.push(
      `[1:a]atrim=start=${clipStart}:duration=${durStr},asetpts=PTS-STARTPTS,volume=${clipVol},afade=t=in:st=0:d=${fadeIn},afade=t=out:st=${fadeOutStart}:d=${fadeOut},apad=whole_dur=${durStr}[c]`,
    );
    if (hasSfx) {
      inputs.push('-i', opts.sfxPath);
      chains.push(`[2:a]volume=0.20,apad=whole_dur=${durStr}[s]`);
      chains.push(`[c][s]amix=inputs=2:duration=first:normalize=0,atrim=0:${durStr},asetpts=PTS-STARTPTS,aresample=async=1:first_pts=0[aout]`);
    } else {
      chains.push(`[c]atrim=0:${durStr},asetpts=PTS-STARTPTS,aresample=async=1:first_pts=0[aout]`);
    }
    return { inputs, filterComplex: chains.join(';'), outLabel: '[aout]' };
  }

  if (hasVoice && hasClip) {
    inputs.push('-i', opts.voicePath);
    inputs.push('-i', opts.clipAudioPath);
    chains.push(`[1:a]adelay=${leadInMs}|${leadInMs},apad=whole_dur=${durStr},asplit=2[vm][vsc]`);
    chains.push(`[2:a]atrim=start=${clipStart}:duration=${durStr},asetpts=PTS-STARTPTS,volume=${clipVol},afade=t=in:st=0:d=${fadeIn},afade=t=out:st=${fadeOutStart}:d=${fadeOut},apad=whole_dur=${durStr}[cin]`);
    chains.push(`[cin][vsc]sidechaincompress=threshold=0.02:ratio=5:attack=40:release=300[cduck]`);
    if (hasSfx) {
      inputs.push('-i', opts.sfxPath);
      chains.push(`[3:a]volume=0.20,apad=whole_dur=${durStr}[s]`);
      chains.push(`[vm][cduck][s]amix=inputs=3:duration=first:normalize=0,atrim=0:${durStr},asetpts=PTS-STARTPTS,aresample=async=1:first_pts=0[aout]`);
    } else {
      chains.push(`[vm][cduck]amix=inputs=2:duration=first:normalize=0,atrim=0:${durStr},asetpts=PTS-STARTPTS,aresample=async=1:first_pts=0[aout]`);
    }
    return { inputs, filterComplex: chains.join(';'), outLabel: '[aout]' };
  }

  // Standard voiceover only (or clip-audio fallback when clip file missing)
  if (hasVoice) {
    inputs.push('-i', opts.voicePath);
    if (hasSfx) {
      inputs.push('-i', opts.sfxPath);
      chains.push(`[1:a]adelay=${leadInMs}|${leadInMs},apad=whole_dur=${durStr}[v]`);
      chains.push(`[2:a]volume=0.20,apad=whole_dur=${durStr}[s]`);
      chains.push(`[v][s]amix=inputs=2:duration=first:normalize=0,atrim=0:${durStr},asetpts=PTS-STARTPTS,aresample=async=1:first_pts=0[aout]`);
    } else {
      chains.push(`[1:a]adelay=${leadInMs}|${leadInMs},apad=whole_dur=${durStr},atrim=0:${durStr},asetpts=PTS-STARTPTS,aresample=async=1:first_pts=0[aout]`);
    }
    return { inputs, filterComplex: chains.join(';'), outLabel: '[aout]' };
  }

  inputs.push('-f', 'lavfi', '-t', durStr, '-i', 'anullsrc=r=48000:cl=stereo');
  chains.push(`[1:a]atrim=0:${durStr},asetpts=PTS-STARTPTS,aresample=async=1:first_pts=0[aout]`);
  return { inputs, filterComplex: chains.join(';'), outLabel: '[aout]' };
}

/**
 * Pure FFmpeg filter builder for act-scoped background soundbeds with smooth fade-in/out & ducking.
 * Supports optional `fadeIn`/`fadeOut` (falling back to `fadeSec`), `start`/`end` seconds (overriding or
 * refining `fromScene`/`toScene`), and `loop` (boolean, default `true`).
 * `sceneTimings`: Array<{ id: string; startSec: number; durationSec: number }>.
 */
function resolveSoundbedWindow(sb, byId) {
  if (!sb?.src) return null;
  const from = sb.fromScene ? byId.get(sb.fromScene) : undefined;
  const to = sb.toScene ? byId.get(sb.toScene) : undefined;
  const hasStart = typeof sb.start === 'number' && Number.isFinite(sb.start);
  const hasEnd = typeof sb.end === 'number' && Number.isFinite(sb.end);
  if (!hasStart && !from) return null;
  if (!hasEnd && !to) return null;
  const startSec = Math.max(0, hasStart ? sb.start : from.startSec);
  const rawEnd = hasEnd ? sb.end : to.startSec + to.durationSec;
  const endSec = Math.max(startSec + 0.5, rawEnd);
  const baseFade = Math.max(0.2, sb.fadeSec ?? 1.2);
  const fadeIn = Math.max(0, sb.fadeIn ?? baseFade);
  const fadeOut = Math.max(0, sb.fadeOut ?? baseFade);
  return {
    src: sb.src,
    startSec,
    durationSec: endSec - startSec,
    volume: sb.volume ?? 0.14,
    fadeIn,
    fadeOut,
    loop: sb.loop !== false,
  };
}

export function buildSoundbedsFilterComplex(soundbeds, sceneTimings) {
  if (!Array.isArray(soundbeds) || soundbeds.length === 0 || !Array.isArray(sceneTimings) || sceneTimings.length === 0) {
    return null;
  }
  const byId = new Map(sceneTimings.map((s) => [s.id, s]));
  const valid = soundbeds.map((sb) => resolveSoundbedWindow(sb, byId)).filter(Boolean);
  if (valid.length === 0) return null;

  const inputs = [];
  const chains = ['[0:a]asplit=2[sb_main][sb_sc]'];
  const bedLabels = [];
  valid.forEach((b, i) => {
    const inIdx = 1 + i;
    if (b.loop) inputs.push('-stream_loop', '-1', '-i', b.src);
    else inputs.push('-i', b.src);
    const delayMs = Math.round(b.startSec * 1000);
    const fadeOutSt = Math.max(0, b.durationSec - b.fadeOut).toFixed(2);
    const dStr = b.durationSec.toFixed(3);
    chains.push(
      `[${inIdx}:a]atrim=0:${dStr},asetpts=PTS-STARTPTS,volume=${b.volume},afade=t=in:st=0:d=${b.fadeIn.toFixed(2)},afade=t=out:st=${fadeOutSt}:d=${b.fadeOut.toFixed(2)},adelay=${delayMs}|${delayMs}[bed${i}]`,
    );
    bedLabels.push(`[bed${i}]`);
  });

  if (bedLabels.length === 1) {
    chains.push(`${bedLabels[0]}[sb_sc]sidechaincompress=threshold=0.02:ratio=5:attack=40:release=350[sb_duck]`);
  } else {
    chains.push(`${bedLabels.join('')}amix=inputs=${bedLabels.length}:duration=longest:normalize=0[sb_sum]`);
    chains.push(`[sb_sum][sb_sc]sidechaincompress=threshold=0.02:ratio=5:attack=40:release=350[sb_duck]`);
  }
  chains.push(`[sb_main][sb_duck]amix=inputs=2:duration=first:normalize=0[aout]`);

  return { inputs, filterComplex: chains.join(';') };
}

/**
 * Pure FFmpeg filter builder for merging a batch of scene clips with `concat`/`xfade`.
 * Normalizes every input stream to `fps=${fps},settb=1/${fps}` and re-pins `settb=1/${fps}` after
 * every `concat` node before any subsequent `xfade` to prevent timebase mismatch crashes.
 */
export function buildXfadeBatchFilter({
  jobs,
  fps,
  xfadeMap = {},
  camToXfade = {},
  defaultTransition = { type: 'dissolve', duration: 0.4 },
  hasAudio = true,
}) {
  const filters = [];
  for (let i = 0; i < jobs.length; i++) {
    filters.push(`[${i}:v]fps=${fps},settb=1/${fps}[nv${i}]`);
    if (hasAudio) filters.push(`[${i}:a]aresample=async=1:first_pts=0[na${i}]`);
  }
  let offset = Number(jobs[0]?.exactDurationSec || 0);
  let prevV = 'nv0';
  let prevA = 'na0';
  let allCuts = true;

  for (let i = 1; i < jobs.length; i++) {
    const j = jobs[i];
    const outV = i === jobs.length - 1 ? 'vout' : `v${i}`;
    const outA = i === jobs.length - 1 ? 'aout' : `a${i}`;
    if (hasAudio) {
      const tr = j.scene?.transition || defaultTransition || { type: 'dissolve', duration: 0.4 };
      const trName = xfadeMap[tr.type] || 'fade';
      const trDur = transitionSec(tr);
      if (trDur === 0) {
        filters.push(`[${prevV}][${prevA}][nv${i}][na${i}]concat=n=2:v=1:a=1[${outV}_c][${outA}]`);
        filters.push(`[${outV}_c]settb=1/${fps}[${outV}]`);
        prevV = outV;
        prevA = outA;
        offset += Number(j.exactDurationSec || 0);
        continue;
      }
      allCuts = false;
      const xfadeOffset = Math.max(0.1, offset - trDur);
      filters.push(
        `[${prevV}][nv${i}]xfade=transition=${trName}:duration=${trDur.toFixed(2)}:offset=${xfadeOffset.toFixed(4)}[${outV}]`,
      );
      filters.push(`[${prevA}][na${i}]acrossfade=d=${trDur.toFixed(2)}:c1=tri:c2=tri[${outA}]`);
      prevV = outV;
      prevA = outA;
      offset = xfadeOffset + Number(j.exactDurationSec || 0);
    } else {
      const trType = j.scene?.transition?.type;
      const prevOverlapFrames = Number(jobs[i - 1]?.overlapOutFrames || 0);
      if (trType === 'cut' || prevOverlapFrames <= 0) {
        filters.push(`[${prevV}][nv${i}]concat=n=2:v=1:a=0,settb=1/${fps}[${outV}]`);
        prevV = outV;
        offset += Number(j.exactDurationSec || 0);
        continue;
      }
      allCuts = false;
      const trName =
        (trType && xfadeMap[trType]) ||
        camToXfade[j.scene?.cameraMove] ||
        'smoothleft';
      const trDur = prevOverlapFrames / fps;
      const xfadeOffset = Math.max(0.04, offset - trDur);
      filters.push(
        `[${prevV}][nv${i}]xfade=transition=${trName}:duration=${trDur.toFixed(4)}:offset=${xfadeOffset.toFixed(4)}[${outV}]`,
      );
      prevV = outV;
      offset = xfadeOffset + Number(j.exactDurationSec || 0);
    }
  }

  const exactBatchDur = offset.toFixed(4);
  if (hasAudio) {
    filters.push(`[${prevA}]aresample=async=1:first_pts=0,apad=whole_dur=${exactBatchDur},atrim=0:${exactBatchDur}[aexact]`);
  }
  return { filterComplex: filters.join(';'), exactBatchDur, allCuts };
}

/**
 * Pure FFmpeg mastering audio-filter builder with optional two-pass loudnorm (safely clamped),
 * 4x-oversampled -2.0 dBFS brickwall limiter (`aresample=192000,alimiter=limit=0.794,...`) so
 * post-AAC true peak stays strictly <= -1.0 dBTP, and smooth global end fade-out.
 */
export function buildLoudnessFilter({ targetLufs = -16, measured = null, durationSec = 0, fadeOutSec = 0.4 } = {}) {
  const parts = [];
  const target = Math.max(-24, Math.min(-10, Number(targetLufs ?? -16)));
  if (measured && Number.isFinite(Number(measured.input_i))) {
    const mi = Number(measured.input_i);
    const mtp = Number(measured.input_tp);
    const mlra = Number(measured.input_lra);
    const mth = Number(measured.input_thresh);
    const off = Number(measured.target_offset);
    if (
      mi >= -99 && mi <= 0 &&
      Number.isFinite(mtp) && mtp >= -99 && mtp <= 99 &&
      Number.isFinite(mlra) && mlra >= 0 && mlra <= 99 &&
      Number.isFinite(mth) && mth >= -99 && mth <= 0 &&
      Number.isFinite(off)
    ) {
      const norm = `loudnorm=I=${target}:TP=-1.5:LRA=11`;
      parts.push(
        `${norm}:measured_I=${mi}:measured_TP=${mtp}:measured_LRA=${mlra}:measured_thresh=${mth}:offset=${off}:linear=true`,
      );
    } else {
      // Out-of-range measured_I (e.g. > 0 on clipped hot audio) crashes FFmpeg 2-pass loudnorm.
      parts.push(`loudnorm=I=${target}:TP=-1.5:LRA=11`);
    }
  }
  const fadeD = Math.max(0, Number(fadeOutSec ?? 0.4));
  if (fadeD > 0 && Number(durationSec) > 0) {
    parts.push(`afade=t=out:st=${Math.max(0, Number(durationSec) - fadeD).toFixed(3)}:d=${fadeD.toFixed(3)}:curve=exp`);
  }
  parts.push('aresample=192000');
  parts.push('alimiter=limit=0.794:level=disabled:attack=2:release=40');
  parts.push('aresample=48000');
  return parts.join(',');
}

/**
 * Computes deduplicated preview timestamps for a scene.
 * If `previewAt` is non-empty, uses those explicit seconds (up to 12 frames so `around` strips stay intact).
 * Otherwise merges `previewPct` (default 15,30,50,70,90 for 3D / 15,50,85 for 2D) with cue `atSec` (max 6).
 */
export function buildPreviewShotTimes({ durationSec, is3d = false, previewAt = [], previewPct = [], cues = [] }) {
  const dur = Math.max(0.1, Number(durationSec || 4));
  if (previewAt.length > 0) {
    return previewAt
      .map(Number)
      .filter((t) => Number.isFinite(t) && t >= 0 && t < dur)
      .sort((a, b) => a - b)
      .slice(0, 12);
  }
  const pcts = previewPct.length > 0 ? previewPct : is3d ? [15, 30, 50, 70, 90] : [15, 50, 85];
  const merged = [
    ...pcts.map((p) => (Math.max(0, Math.min(100, Number(p))) / 100) * dur),
    ...(Array.isArray(cues) ? cues.map((c) => Number(c?.atSec)) : []),
  ]
    .filter((t) => Number.isFinite(t) && t >= 0 && t < dur)
    .sort((a, b) => a - b);
  const deduped = [];
  for (const t of merged) {
    if (deduped.length === 0 || t - deduped[deduped.length - 1] > 0.12) {
      deduped.push(t);
    }
  }
  return deduped.slice(0, 6);
}

/**
 * Parses integrated loudness (LUFS) from FFmpeg `ebur128` stderr output.
 */
export function parseEbur128Lufs(stderr) {
  const matches = [...String(stderr || '').matchAll(/\bI:\s*(-?\d+(?:\.\d+)?)\s*LUFS/g)];
  if (!matches.length) return null;
  const val = Number(matches[matches.length - 1][1]);
  return Number.isFinite(val) ? val : null;
}

/**
 * Builds the whole-film FFmpeg audio mix graph so `audioTrack`/`soundtrack`, `music`, `soundbeds`, and `cues` coexist cleanly.
 */
export function buildWholeFilmAudioMixPlan({
  mainAudioInputIdx = 0,
  padMain = false,
  musicPath = '',
  musicVolume = 0.11,
  soundbeds = [],
  sceneTimings = [],
  sfxEvents = [],
  nextInputIdx = 1,
}) {
  const inputs = [];
  const chains = [];
  let inCursor = nextInputIdx;
  const hasMusic = Boolean(musicPath);
  const hasBeds = Array.isArray(soundbeds) && soundbeds.length > 0 && Array.isArray(sceneTimings) && sceneTimings.length > 0;
  const byId = new Map(sceneTimings.map((s) => [s.id, s]));
  const validBeds = hasBeds
    ? soundbeds.map((sb) => resolveSoundbedWindow(sb, byId)).filter(Boolean)
    : [];
  const validSfx = sfxEvents.filter((ev) => ev.file);

  const mainLabel = padMain ? 'wf_main_pad' : `${mainAudioInputIdx}:a`;
  if (padMain) chains.push(`[${mainAudioInputIdx}:a]apad[wf_main_pad]`);

  const needsDuck = hasMusic || validBeds.length > 0;
  const mixLabels = [];
  let scCount = 0;
  if (needsDuck) {
    scCount = (hasMusic ? 1 : 0) + (validBeds.length > 0 ? 1 : 0);
    chains.push(`[${mainLabel}]asplit=${1 + scCount}[wf_main]${Array.from({ length: scCount }, (_, i) => `[wf_sc${i}]`).join('')}`);
    mixLabels.push('[wf_main]');
  } else {
    mixLabels.push(`[${mainLabel}]`);
  }

  let scIdx = 0;
  if (hasMusic) {
    const idx = inCursor++;
    inputs.push('-stream_loop', '-1', '-i', musicPath);
    chains.push(`[${idx}:a]volume=${musicVolume},afade=t=in:st=0:d=1.5[wf_mus_in]`);
    chains.push(`[wf_mus_in][wf_sc${scIdx++}]sidechaincompress=threshold=0.02:ratio=6:attack=40:release=350[wf_mus]`);
    mixLabels.push('[wf_mus]');
  }

  if (validBeds.length > 0) {
    const bedLabels = [];
    validBeds.forEach((b, i) => {
      const idx = inCursor++;
      if (b.loop) inputs.push('-stream_loop', '-1', '-i', b.src);
      else inputs.push('-i', b.src);
      const delayMs = Math.round(b.startSec * 1000);
      const fadeOutSt = Math.max(0, b.durationSec - b.fadeOut).toFixed(2);
      const dStr = b.durationSec.toFixed(3);
      chains.push(
        `[${idx}:a]atrim=0:${dStr},asetpts=PTS-STARTPTS,volume=${b.volume},afade=t=in:st=0:d=${b.fadeIn.toFixed(2)},afade=t=out:st=${fadeOutSt}:d=${b.fadeOut.toFixed(2)},adelay=${delayMs}|${delayMs}[wf_bed${i}]`,
      );
      bedLabels.push(`[wf_bed${i}]`);
    });
    if (bedLabels.length === 1) {
      chains.push(`${bedLabels[0]}[wf_sc${scIdx++}]sidechaincompress=threshold=0.02:ratio=5:attack=40:release=350[wf_beds]`);
    } else {
      chains.push(`${bedLabels.join('')}amix=inputs=${bedLabels.length}:duration=longest:normalize=0[wf_bed_sum]`);
      chains.push(`[wf_bed_sum][wf_sc${scIdx++}]sidechaincompress=threshold=0.02:ratio=5:attack=40:release=350[wf_beds]`);
    }
    mixLabels.push('[wf_beds]');
  }

  const byFile = new Map();
  for (const ev of validSfx) {
    if (!byFile.has(ev.file)) byFile.set(ev.file, []);
    byFile.get(ev.file).push(ev);
  }
  let sfxCounter = 0;
  for (const [file, events] of byFile.entries()) {
    const idx = inCursor++;
    inputs.push('-i', file);
    if (events.length === 1) {
      const ev = events[0];
      const ms = Math.max(0, Math.round(ev.timeSec * 1000));
      const pitch = typeof ev.pitch === 'number' && Math.abs(ev.pitch - 1) > 1e-3
        ? `asetrate=48000*${Math.max(0.4, Math.min(2.5, ev.pitch)).toFixed(4)},aresample=48000,`
        : '';
      const vol = typeof ev.volume === 'number' && ev.volume >= 0
        ? `volume=${ev.volume.toFixed(4)}`
        : `volume=${ev.volumeDb.toFixed(2)}dB`;
      chains.push(`[${idx}:a]aresample=48000,${pitch}adelay=${ms}|${ms},${vol}[wf_sfx${sfxCounter}]`);
      mixLabels.push(`[wf_sfx${sfxCounter++}]`);
    } else {
      const splitLabels = events.map((_, i) => `[wf_sraw${sfxCounter + i}]`);
      chains.push(`[${idx}:a]aresample=48000,asplit=${events.length}${splitLabels.join('')}`);
      events.forEach((ev, i) => {
        const ms = Math.max(0, Math.round(ev.timeSec * 1000));
        const pitch = typeof ev.pitch === 'number' && Math.abs(ev.pitch - 1) > 1e-3
          ? `asetrate=48000*${Math.max(0.4, Math.min(2.5, ev.pitch)).toFixed(4)},aresample=48000,`
          : '';
        const vol = typeof ev.volume === 'number' && ev.volume >= 0
          ? `volume=${ev.volume.toFixed(4)}`
          : `volume=${ev.volumeDb.toFixed(2)}dB`;
        chains.push(`[wf_sraw${sfxCounter + i}]${pitch}adelay=${ms}|${ms},${vol}[wf_sfx${sfxCounter + i}]`);
        mixLabels.push(`[wf_sfx${sfxCounter + i}]`);
      });
      sfxCounter += events.length;
    }
  }

  if (mixLabels.length === 1) {
    return null;
  }
  chains.push(`${mixLabels.join('')}amix=inputs=${mixLabels.length}:duration=first:normalize=0[aout]`);
  return { inputs, filterComplex: chains.join(';') };
}

/** Locates the pure-Rust `ms-audio` binary when built or packaged. */
function findMsAudioBin() {
  const exe = process.platform === 'win32' ? 'ms-audio.exe' : 'ms-audio';
  const candidates = [
    process.env.MDE_MS_AUDIO,
    path.join(ROOT, '..', 'outils', 'audio', exe),
    path.join(ROOT, 'target', 'release', exe),
    path.join(ROOT, 'target', 'debug', exe),
  ].filter(Boolean);
  return candidates.find((p) => fs.existsSync(p)) ?? null;
}

const MS2D_HEX_COLOR = /^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/;
const MS2D_LAYER_KINDS = new Set(['text', 'shape', 'mask', 'image', 'group']);
const MS2D_SHAPES = new Set(['rect', 'circle', 'line', 'path']);
const MS2D_MASK_SHAPES = new Set(['rect', 'circle']);
const MS2D_SPLIT_MODES = new Set(['word', 'char']);
const MS2D_ANIM_PROPS = new Set(['x', 'y', 'scale', 'rotate', 'opacity']);
const MS2D_UNSUPPORTED_SCENE_FIELDS = [
  'customHtml', 'customHtmlRef', 'use', 'code', 'codeDiff', 'flowDiagram',
  'cycleLoop', 'timelineRail', 'comparisonArena', 'chart', 'chartRef',
  'collage', 'features', 'stats', 'cta', 'quote', 'browserUrl', 'mediaRef',
  'composition', 'effects', 'shaders', 'shader', 'filter', 'filters',
  'camera', 'cameraMove', 'motionBlur',
];
const MS2D_UNSUPPORTED_LAYOUTS = new Set([
  'spatial-3d', 'spatial-world', 'isometric-voxel', 'video-overlay-card',
]);
const MS2D_UNSUPPORTED_LAYER_FIELDS = [
  'use', 'tsx', 'html', 'component', 'shader', 'shaders',
  'effect', 'effects', 'filter', 'filters', 'blur', 'shadow', 'blendMode',
];

function isFiniteNum(v) {
  return typeof v === 'number' && Number.isFinite(v);
}

function numOr(v, fallback) {
  return isFiniteNum(v) ? v : fallback;
}

function hasUnsupportedField(obj, fields) {
  return fields.some((k) => {
    const v = obj[k];
    if (v === undefined || v === null || v === false || v === '' || v === 'none' || v === 'off') return false;
    if (Array.isArray(v)) return v.length > 0;
    return true;
  });
}

function extractMs2dBackground(bg) {
  if (bg === undefined || bg === null) return { valid: true, value: null };
  if (typeof bg === 'string') {
    return MS2D_HEX_COLOR.test(bg.trim())
      ? { valid: true, value: bg.trim() }
      : { valid: false, value: null };
  }
  if (typeof bg === 'object' && !Array.isArray(bg)) {
    const keys = Object.keys(bg);
    if (bg.type === 'solid' && typeof bg.color === 'string' && MS2D_HEX_COLOR.test(bg.color.trim())
      && keys.every((k) => k === 'type' || k === 'color')) {
      return { valid: true, value: bg.color.trim() };
    }
  }
  return { valid: false, value: null };
}

function isValidMs2dAnimTrack(track) {
  if (!track || typeof track !== 'object' || Array.isArray(track)) return false;
  if (!isFiniteNum(track.from) || !isFiniteNum(track.to)) return false;
  const start = track.start_sec ?? track.startSec;
  const dur = track.duration_sec ?? track.durationSec;
  if (start !== undefined && start !== null && !isFiniteNum(start)) return false;
  if (dur !== undefined && dur !== null && !isFiniteNum(dur)) return false;
  if (track.easing !== undefined && track.easing !== null && typeof track.easing !== 'string') return false;
  return true;
}

function isValidMs2dAnim(anim) {
  if (anim === undefined || anim === null) return true;
  if (typeof anim !== 'object' || Array.isArray(anim)) return false;
  for (const [k, v] of Object.entries(anim)) {
    if (!MS2D_ANIM_PROPS.has(k)) return false;
    if (v !== undefined && v !== null && !isValidMs2dAnimTrack(v)) return false;
  }
  return true;
}

function mapMs2dAnimTrack(track) {
  if (!track || typeof track !== 'object' || Array.isArray(track)) return null;
  const out = {
    from: numOr(track.from, 0),
    to: numOr(track.to, 0),
    start_sec: numOr(track.start_sec ?? track.startSec, 0),
    duration_sec: numOr(track.duration_sec ?? track.durationSec, 1),
    easing: typeof track.easing === 'string' && track.easing.trim() ? track.easing.trim() : 'linear',
  };
  return out;
}

function mapMs2dAnim(anim) {
  if (!anim || typeof anim !== 'object' || Array.isArray(anim)) return null;
  const out = {};
  let hasAny = false;
  for (const prop of MS2D_ANIM_PROPS) {
    const mapped = mapMs2dAnimTrack(anim[prop]);
    if (mapped) {
      out[prop] = mapped;
      hasAny = true;
    }
  }
  return hasAny ? out : null;
}

function isValidMs2dLayer(layer) {
  if (!layer || typeof layer !== 'object' || Array.isArray(layer)) return false;
  if (hasUnsupportedField(layer, MS2D_UNSUPPORTED_LAYER_FIELDS)) return false;
  const kind = typeof layer.kind === 'string' ? layer.kind.trim().toLowerCase() : '';
  if (!MS2D_LAYER_KINDS.has(kind)) return false;

  const optNums = [
    layer.x, layer.y, layer.width, layer.height, layer.radius,
    layer.corner_radius, layer.cornerRadius, layer.stagger_sec, layer.staggerSec,
    layer.opacity, layer.scale, layer.rotate, layer.size, layer.weight,
    layer.stroke_width, layer.strokeWidth, layer.max_width, layer.maxWidth,
    layer.from, layer.to, layer.de, layer.a,
  ];
  if (optNums.some((v) => v !== undefined && v !== null && !isFiniteNum(v))) return false;
  if (!isValidMs2dAnim(layer.anim)) return false;

  if (kind === 'group') {
    if (layer.children !== undefined && layer.children !== null) {
      if (!Array.isArray(layer.children)) return false;
      if (!layer.children.every(isValidMs2dLayer)) return false;
    }
    return true;
  }

  if (kind === 'text') {
    if (typeof layer.content !== 'string') return false;
    if (layer.color !== undefined && layer.color !== null
      && (typeof layer.color !== 'string' || !MS2D_HEX_COLOR.test(layer.color.trim()))) {
      return false;
    }
    if (layer.split !== undefined && layer.split !== null) {
      if (typeof layer.split !== 'string' || !MS2D_SPLIT_MODES.has(layer.split.trim().toLowerCase())) {
        return false;
      }
    }
    return true;
  }

  if (kind === 'shape') {
    const shape = typeof layer.shape === 'string' ? layer.shape.trim().toLowerCase() : '';
    if (!MS2D_SHAPES.has(shape)) return false;
    for (const c of [layer.fill, layer.stroke]) {
      if (c !== undefined && c !== null && (typeof c !== 'string' || !MS2D_HEX_COLOR.test(c.trim()))) {
        return false;
      }
    }
    if (layer.d !== undefined && layer.d !== null && typeof layer.d !== 'string') return false;
    if (layer.points !== undefined && layer.points !== null) {
      if (!Array.isArray(layer.points)) return false;
      if (!layer.points.every((pt) => Array.isArray(pt) && pt.length === 2 && isFiniteNum(pt[0]) && isFiniteNum(pt[1]))) {
        return false;
      }
    }
    return true;
  }

  if (kind === 'mask') {
    const shape = typeof layer.shape === 'string' ? layer.shape.trim().toLowerCase() : '';
    if (!MS2D_MASK_SHAPES.has(shape)) return false;
    if (layer.children !== undefined && layer.children !== null) {
      if (!Array.isArray(layer.children)) return false;
      if (!layer.children.every(isValidMs2dLayer)) return false;
    }
    return true;
  }

  if (kind === 'image') {
    const rawPath = layer.path ?? layer.src;
    if (typeof rawPath !== 'string') return false;
    const trimmed = rawPath.trim();
    if (!trimmed || /^(https?:|data:|\$assets\.)/i.test(trimmed)) return false;
    if (!trimmed.toLowerCase().endsWith('.png')) return false;
    return true;
  }

  return false;
}

/**
 * Returns `true` ONLY when a scene uses strictly declarative `ms-2d` primitives
 * (`text`, `shape`, `mask`, `image`) with no custom TSX/HTML/React components,
 * no 3D/HDR, and no unsupported effects or shaders.
 */
export function canRenderScenePureRust2D(scene) {
  if (!scene || typeof scene !== 'object' || Array.isArray(scene)) return false;
  if (scene3dOf(scene)) return false;
  if (scene.layout && MS2D_UNSUPPORTED_LAYOUTS.has(scene.layout)) return false;
  if (hasUnsupportedField(scene, MS2D_UNSUPPORTED_SCENE_FIELDS)) return false;
  if (!extractMs2dBackground(scene.background).valid) return false;
  if (!Array.isArray(scene.layers) || scene.layers.length === 0) return false;
  return scene.layers.every(isValidMs2dLayer);
}

function mapMs2dLayer(layer, t) {
  const fromRaw = layer.from ?? layer.de;
  const toRaw = layer.to ?? layer.a;
  const from = isFiniteNum(fromRaw) ? fromRaw : null;
  const to = isFiniteNum(toRaw) ? toRaw : null;
  if (isFiniteNum(t)) {
    if (from !== null && t < from) return null;
    if (to !== null && t > to) return null;
  }
  const kind = String(layer.kind || '').trim().toLowerCase();
  if (kind === 'group') {
    const staggerSec = numOr(layer.stagger_sec ?? layer.staggerSec, 0);
    // Preserve exact sibling indices when staggered so `ms-2d` applies `idx * stagger_sec` faithfully.
    const childTime = staggerSec !== 0 ? undefined : t;
    const children = Array.isArray(layer.children)
      ? layer.children.map((child) => mapMs2dLayer(child, childTime)).filter(Boolean)
      : [];
    const out = {
      kind: 'group',
      x: numOr(layer.x, 0),
      y: numOr(layer.y, 0),
      scale: numOr(layer.scale, 1),
      rotate: numOr(layer.rotate, 0),
      opacity: numOr(layer.opacity, 1),
      from,
      to,
      stagger_sec: staggerSec,
      children,
    };
    const anim = mapMs2dAnim(layer.anim);
    if (anim) out.anim = anim;
    return out;
  }
  if (kind === 'text') {
    const out = {
      kind: 'text',
      content: String(layer.content ?? ''),
      x: numOr(layer.x, 0),
      y: numOr(layer.y, 0),
      size: numOr(layer.size, 48),
      color: typeof layer.color === 'string' ? layer.color.trim() : '#ffffff',
      weight: Math.round(numOr(layer.weight, 400)),
      font: typeof layer.font === 'string' ? layer.font : null,
      align: typeof layer.align === 'string' ? layer.align : null,
      opacity: numOr(layer.opacity, 1),
      from,
      to,
      scale: numOr(layer.scale, 1),
      rotate: numOr(layer.rotate, 0),
      max_width: isFiniteNum(layer.max_width ?? layer.maxWidth) ? (layer.max_width ?? layer.maxWidth) : null,
    };
    if (typeof layer.split === 'string' && layer.split.trim()) {
      out.split = layer.split.trim().toLowerCase();
    }
    const staggerRaw = layer.stagger_sec ?? layer.staggerSec;
    if (isFiniteNum(staggerRaw)) out.stagger_sec = staggerRaw;
    const anim = mapMs2dAnim(layer.anim);
    if (anim) out.anim = anim;
    return out;
  }
  if (kind === 'shape') {
    const out = {
      kind: 'shape',
      shape: String(layer.shape || 'rect').trim().toLowerCase(),
      x: numOr(layer.x, 0),
      y: numOr(layer.y, 0),
      width: numOr(layer.width, 0),
      height: numOr(layer.height, 0),
      radius: numOr(layer.radius, 0),
      fill: typeof layer.fill === 'string' ? layer.fill.trim() : null,
      stroke: typeof layer.stroke === 'string' ? layer.stroke.trim() : null,
      stroke_width: numOr(layer.stroke_width ?? layer.strokeWidth, 2),
      opacity: numOr(layer.opacity, 1),
      from,
      to,
      rotate: numOr(layer.rotate, 0),
      scale: numOr(layer.scale, 1),
      points: Array.isArray(layer.points) ? layer.points.map((pt) => [numOr(pt?.[0], 0), numOr(pt?.[1], 0)]) : [],
    };
    const cornerRaw = layer.corner_radius ?? layer.cornerRadius;
    if (isFiniteNum(cornerRaw)) out.corner_radius = cornerRaw;
    if (typeof layer.d === 'string' && layer.d.trim()) out.d = layer.d.trim();
    const anim = mapMs2dAnim(layer.anim);
    if (anim) out.anim = anim;
    return out;
  }
  if (kind === 'mask') {
    const children = Array.isArray(layer.children)
      ? layer.children.map((child) => mapMs2dLayer(child, t)).filter(Boolean)
      : [];
    return {
      kind: 'mask',
      shape: String(layer.shape || 'rect').trim().toLowerCase(),
      x: numOr(layer.x, 0),
      y: numOr(layer.y, 0),
      width: numOr(layer.width, 0),
      height: numOr(layer.height, 0),
      radius: numOr(layer.radius, 0),
      from,
      to,
      children,
    };
  }
  if (kind === 'image') {
    const out = {
      kind: 'image',
      path: String(layer.path ?? layer.src ?? '').trim(),
      x: numOr(layer.x, 0),
      y: numOr(layer.y, 0),
      width: numOr(layer.width, 0),
      height: numOr(layer.height, 0),
      opacity: numOr(layer.opacity, 1),
      rotate: numOr(layer.rotate, 0),
      scale: numOr(layer.scale, 1),
      flip_x: Boolean(layer.flip_x ?? layer.flipX),
      from,
      to,
    };
    const anim = mapMs2dAnim(layer.anim);
    if (anim) out.anim = anim;
    return out;
  }
  return null;
}

/**
 * Produces a valid `Scene2D` JSON object matching `crates/ms-2d/src/spec.rs`
 * with `[from, to]` time-window filtering applied when `t` is finite.
 */
export function buildMs2dFrameSpec(scene, t, dims = {}) {
  const width = Math.max(1, Math.round(numOr(dims?.width ?? scene?.width, 1920)));
  const height = Math.max(1, Math.round(numOr(dims?.height ?? scene?.height, 1080)));
  const bg = extractMs2dBackground(scene?.background).value;
  const rawLayers = Array.isArray(scene?.layers) ? scene.layers : [];
  const layers = rawLayers.map((layer) => mapMs2dLayer(layer, t)).filter(Boolean);
  return { width, height, background: bg, layers };
}

/** Locates the pure-Rust `ms-2d` binary when built or packaged. */
export function findMs2dBinary(root = ROOT) {
  const exe = process.platform === 'win32' ? 'ms-2d.exe' : 'ms-2d';
  const envVal = String(process.env.MDE_MS_2D || '').trim();
  const envCandidate = envVal && !['0', 'false', 'off', 'no'].includes(envVal.toLowerCase()) ? envVal : '';
  const candidates = [
    envCandidate,
    path.join(root, '..', 'outils', 'ms-2d', exe),
    path.join(root, '..', 'outils', '2d', exe),
    path.join(root, 'target', 'release', exe),
    path.join(root, 'target', 'debug', exe),
  ].filter(Boolean);
  return candidates.find((p) => fs.existsSync(p)) ?? null;
}

function isMs2dFastPathDisabled() {
  const disableFlag = String(process.env.MDE_DISABLE_MS2D || '').trim().toLowerCase();
  const binFlag = String(process.env.MDE_MS_2D || '').trim().toLowerCase();
  return ['1', 'true', 'yes', 'on'].includes(disableFlag)
    || ['0', 'false', 'off', 'no'].includes(binFlag);
}

function resolveMs2dImagePaths(frameSpec, baseDir) {
  for (const layer of frameSpec.layers) {
    if (layer.kind === 'image' && layer.path && !path.isAbsolute(layer.path)) {
      layer.path = path.resolve(baseDir, layer.path);
    } else if ((layer.kind === 'mask' || layer.kind === 'group') && Array.isArray(layer.children)) {
      resolveMs2dImagePaths({ layers: layer.children }, baseDir);
    }
  }
  return frameSpec;
}

/**
 * Whole-film final loudness mastering pass (target LUFS, true peak <= -1.0 dBTP after AAC).
 * Prefers pure-Rust `ms-audio master` (4x oversampled brickwall limiter + post-AAC true-peak check),
 * falling back cleanly to FFmpeg two-pass loudnorm + alimiter when `ms-audio` is unavailable.
 */
function applyFinalLoudnessMastering(outMp4, targetLufs, ffThreads, fadeOutSec = 0.3) {
  const target = Math.max(-24, Math.min(-10, Number(targetLufs ?? -16)));
  const fade = Math.max(0, Number(fadeOutSec ?? 0.3));
  const msAudio = findMsAudioBin();
  if (msAudio) {
    const preWav = `${outMp4}.premaster.wav`;
    const postWav = `${outMp4}.master.wav`;
    const tmpOut = `${outMp4}.master.mp4`;
    try {
      const ext = spawnSync('ffmpeg', ['-y', '-loglevel', 'error', '-threads', ffThreads, '-i', outMp4, '-vn', '-ac', '2', '-ar', '48000', '-c:a', 'pcm_s24le', preWav], { encoding: 'utf8' });
      if (ext.status === 0 && fs.existsSync(preWav) && fs.statSync(preWav).size > 44) {
        const mst = spawnSync(msAudio, ['master', preWav, postWav, '--lufs', String(target), '--tp', '-1.5', '--fade-out', fade.toFixed(3)], { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 });
        if (mst.status === 0 && fs.existsSync(postWav) && fs.statSync(postWav).size > 44) {
          let meta = {};
          try { meta = JSON.parse(String(mst.stdout || '{}').trim()); } catch { meta = {}; }
          const probe = spawnSync('ffprobe', ['-v', 'error', '-select_streams', 'v:0', '-show_entries', 'stream=duration', '-of', 'csv=p=0', outMp4], { encoding: 'utf8' });
          const duration = Number(String(probe.stdout || '').trim()) || 0;
          const mux = spawnSync('ffmpeg', [
            '-y', '-loglevel', 'error', '-threads', ffThreads,
            '-i', outMp4, '-i', postWav,
            '-map', '0:v:0', '-map', '1:a:0',
            '-c:v', 'copy',
            ...(duration ? ['-t', duration.toFixed(3)] : []),
            '-c:a', 'aac', '-b:a', '192k', '-ar', '48000', '-ac', '2',
            '-movflags', '+faststart',
            tmpOut,
          ], { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 });
          if (mux.status === 0 && fs.existsSync(tmpOut) && fs.statSync(tmpOut).size > 0) {
            renameWhenFree(tmpOut, outMp4);
            let postAacTruePeakDb = null;
            const check = spawnSync(msAudio, ['analyze', outMp4], { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 });
            if (check.status === 0) {
              try { postAacTruePeakDb = JSON.parse(String(check.stdout || '{}').trim()).true_peak_db ?? null; } catch { postAacTruePeakDb = null; }
            }
            return {
              applied: true,
              engine: 'ms-audio',
              measuredLufs: meta.before_lufs ?? null,
              afterLufs: meta.after_lufs ?? null,
              targetLufs: target,
              gainDb: meta.applied_gain_db ?? 0,
              postAacTruePeakDb,
            };
          }
        }
      }
    } catch {
      // Fall through cleanly to FFmpeg loudnorm fallback.
    } finally {
      for (const f of [preWav, postWav, tmpOut]) {
        try { fs.rmSync(f, { force: true }); } catch { /* ignore */ }
      }
    }
  }
  // Two passes of loudnorm: the film is measured, then brought to the target in a straight line, true peaks
  // kept under −1.5 dBTP via both loudnorm and alimiter so AAC encoding stays safely below −1.0 dBTP.
  const norm = `loudnorm=I=${target}:TP=-1.5:LRA=11`;
  const first = spawnSync('ffmpeg', ['-hide_banner', '-nostats', '-threads', ffThreads, '-i', outMp4, '-vn', '-af', `${norm}:print_format=json`, '-f', 'null', '-'], {
    encoding: 'utf8',
    maxBuffer: 16 * 1024 * 1024,
  });
  const log = String(first.stderr || '');
  const json = /\{[^{}]*"input_i"[^{}]*\}/.exec(log.slice(log.lastIndexOf('Parsed_loudnorm')));
  let m = null;
  try { m = json ? JSON.parse(json[0]) : null; } catch { m = null; }
  const measured = m ? Number(m.input_i) : null;
  if (measured === null || !Number.isFinite(measured) || measured <= -60) return { applied: false, measuredLufs: measured, targetLufs: target };
  if (Math.abs(target - measured) < 0.2 && Number(m.input_tp) <= -1.5) return { applied: false, measuredLufs: measured, targetLufs: target, gainDb: 0 };
  // The pictures set the length: the sound ends with them.
  const probe = spawnSync('ffprobe', ['-v', 'error', '-select_streams', 'v:0', '-show_entries', 'stream=duration', '-of', 'csv=p=0', outMp4], { encoding: 'utf8' });
  const duration = Number(String(probe.stdout || '').trim()) || 0;
  const tmpOut = `${outMp4}.master.mp4`;
  const af = buildLoudnessFilter({ targetLufs: target, measured: m, durationSec: duration, fadeOutSec });
  const res = spawnSync(
    'ffmpeg',
    [
      '-y', '-threads', ffThreads,
      '-i', outMp4,
      '-map', '0:v:0', '-map', '0:a:0',
      '-c:v', 'copy',
      '-af', af,
      ...(duration ? ['-t', duration.toFixed(3)] : []),
      '-c:a', 'aac', '-b:a', '192k', '-ar', '48000', '-ac', '2',
      '-movflags', '+faststart',
      tmpOut,
    ],
    { encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 },
  );
  if (res.status !== 0 || !fs.existsSync(tmpOut) || fs.statSync(tmpOut).size === 0) {
    fs.rmSync(tmpOut, { force: true });
    throw new Error(`FFmpeg loudness mastering failed: ${(res.stderr || '').slice(-500)}`);
  }
  renameWhenFree(tmpOut, outMp4);
  return { applied: true, measuredLufs: measured, targetLufs: target, gainDb: Number((target - measured).toFixed(2)) };
}

async function main() {
  const phaseMarks = [performance.now()];
  const captureDetail = { chromeBootSec: 0, pageReadySec: 0 }; // summed over workers
  /** Where the time of the pictures goes, scene by scene, in milliseconds. */
  const clock = [];
  // To measure: only so many pictures of each scene, taken from its middle, and no film at the end.
  const BENCH_PICTURES = Number(arg('bench-pictures', '0'));
  // `--pictures photo` : the page is photographed, as before.
  const DIRECT = !process.argv.includes('--preview-only') && arg('pictures', 'direct') !== 'photo';
  const SPEC_PATH = arg('spec');
  const OUT_MP4 = arg('out');
  const PROFILE_NAME = arg('profile', 'production');
  const profile = PROFILES[PROFILE_NAME] || PROFILES.production;
  const PREVIEW_ONLY = process.argv.includes('--preview-only');
  // --preview-at 1.5,4 : these seconds of each scene, to look at the moments that matter before a render.
  const PREVIEW_AT = arg('preview-at').split(',').filter(Boolean).map(Number);
  if (PREVIEW_AT.some((t) => !(t >= 0))) throw new Error('--preview-at expects seconds, for example 1.5,4');
  // --preview-pct 15,50,90 : percentage points of each scene when --preview-at is empty.
  const PREVIEW_PCT = arg('preview-pct').split(',').filter(Boolean).map(Number);
  if (PREVIEW_PCT.some((p) => !(p >= 0 && p <= 100))) throw new Error('--preview-pct expects percentages 0..100, for example 15,50,90');
  const PREVIEW_MULTI = process.argv.includes('--preview-multi') || PREVIEW_AT.length > 0 || PREVIEW_PCT.length > 0;
  const ONLY_SCENES_RAW = arg('only-scenes', '');
  const ONLY_SCENES = ONLY_SCENES_RAW
    ? new Set(ONLY_SCENES_RAW.split(',').map((s) => s.trim()).filter(Boolean))
    : null;
  const CACHE_DIR = arg('cache-dir', path.join(ROOT, '.artistique-cache'));
  const hasExplicitCacheMb = process.argv.includes('--max-cache-mb');
  const MAX_CACHE_MB = Number(arg('max-cache-mb', '400'));
  const PREVIEW_DIR = arg(
    'preview-dir',
    path.join(path.dirname(OUT_MP4 || SPEC_PATH || '.'), 'preview'),
  );
  const BEAT_PATH_ARG = arg('beat', '');
  const AUDIO_TRACK_ARG = arg('audio-track', '');
  const CHROME = arg(
    'chrome',
    findChrome(),
  );
  // 0: the browser chooses a free port and says it. A fixed one could belong to another render, or to a browser left behind.
  const BASE_PORT = Number(arg('port', '0'));
  const POWER = process.env.MDE_POWER || 'normal';
  const adaptive = computeAdaptiveConfig(undefined, POWER);
  const CONCURRENCY = Math.max(
    1,
    // With raw pictures the graphics card is the busy one: on a small PC two scenes at once take as long as one after the other (47 s and 47 s, measured), or longer beside the 3D engine.
    Math.min(4, Number(arg('concurrency', String(DIRECT && adaptive.logicalCores <= 4 ? 1 : adaptive.defaultConcurrency)))),
  );
  const FF_THREADS = String(adaptive.ffmpegThreads);
  const encoderArg = arg('encoder', 'auto');
  const VIDEO_ENCODER =
    // For a finished film, only Intel's encoder was compared to libx264, picture against picture. The others stay for drafts.
    // Pictures to look at need no encoder: not looking for one saves half a second.
    process.argv.includes('--preview-only') ? 'libx264' : encoderArg === 'auto' && !profile.preferHw ? detectBestVideoEncoder('auto', ['h264_qsv']) : detectBestVideoEncoder(encoderArg);
  const GPU_TIER = arg('gpu-tier', adaptive.logicalCores <= 4 || adaptive.totalRamGb <= 9 ? 'low' : 'balanced');
  const SFX_DIR = path.join(ROOT, 'packages', 'mde-render', 'sfx');
  /** Cues that cannot be placed (a word the voice never says, a beat without bpm): said once at the end. */
  const soundProblems = [];
  const GSAP_PATH = path.join(ROOT, 'node_modules', 'gsap', 'dist', 'gsap.min.js');

  if (!SPEC_PATH || (!OUT_MP4 && !PREVIEW_ONLY)) {
    console.error(
      'Usage: node --experimental-strip-types scripts/render-artistique.mjs --spec <film.mdsl> --out <video.mp4> [--profile draft|preview|production] [--preview-only] [--only-scenes id1,id2]',
    );
    process.exit(2);
  }

  fs.mkdirSync(CACHE_DIR, { recursive: true });
  fs.mkdirSync(PREVIEW_DIR, { recursive: true });
  if (OUT_MP4) fs.mkdirSync(path.dirname(OUT_MP4), { recursive: true });

  const ALLOW_INVALID = process.argv.includes('--allow-invalid');
  const RESUME = process.argv.includes('--resume');
  // film.mdsl, compiled by the MDE language; the program gives the file it already made from it.
  let rawSpec;
  try {
    rawSpec = loadFilmSpec(SPEC_PATH, ROOT);
  } catch (e) {
    console.error(e.message);
    process.exit(1);
  }
  const specDir = path.dirname(path.resolve(SPEC_PATH));

  // Gate 0 (ZERO side effects): static multilevel validation BEFORE any Playwright/Chrome/FFmpeg call
  if (!ALLOW_INVALID) {
    const { vision, tokens } = resolveExternalTokensAndVision(rawSpec, specDir);
    let audioBlueprint;
    const bpRef = rawSpec.audioBlueprintRef || vision?.audioBlueprintRef;
    if (bpRef) {
      const bpPath = path.isAbsolute(bpRef) ? bpRef : path.resolve(specDir, bpRef);
      if (fs.existsSync(bpPath)) {
        try { audioBlueprint = JSON.parse(fs.readFileSync(bpPath, 'utf8')); } catch { audioBlueprint = undefined; }
      }
    }
    const multiReport = validateMdeProjectMultilevel(rawSpec, {
      file: path.basename(SPEC_PATH),
      baseDir: specDir,
      repoRoot: ROOT,
      vision,
      tokens,
      audioBlueprint,
      strictV7: rawSpec.$schema === 'mde/v7',
      checkFilesOnDisk: true,
    });
    if (!multiReport.ok) {
      console.error('MULTILEVEL STATIC VALIDATION FAILED — aborting before Playwright/Chrome/FFmpeg (or pass --allow-invalid):');
      console.error(JSON.stringify(multiReport, null, 2));
      process.exit(1);
    }
  }

  const { spec, resolvedAssets } = resolveMdeProject(rawSpec, {
    baseDir: specDir,
    repoRoot: ROOT,
  });
  const estimatedTotalSec = (spec.scenes || []).reduce((acc, s) => acc + Number(s.durationSec || s.minDuration || 5), 0);
  const EFFECTIVE_CACHE_MB = computeAdaptiveCacheMb(estimatedTotalSec, hasExplicitCacheMb ? MAX_CACHE_MB : undefined);

  if (!ALLOW_INVALID && rawSpec.$schema !== 'mde/v7') {
    const strictReport = validateMdeStrict(spec, { baseDir: specDir });
    if (!strictReport.ok) {
      console.error('STRICT MDE VALIDATION FAILED — fix errors before rendering (or pass --allow-invalid):');
      console.error(JSON.stringify(strictReport, null, 2));
      process.exit(1);
    }
  }

  const format = spec.format || '16:9';
  const theme = spec.theme || 'light-editorial';
  const fps = PROFILE_NAME === 'production' ? Number(spec.fps || profile.fps) : profile.fps;
  const syncMode = spec.direction?.syncMode || (spec.$schema === 'mde/v5' ? 'voice' : 'fixed');
  const captionsEnabled = spec.direction?.captions === true;
  const hideFooter = spec.direction?.hideFooter !== false;
  const voiceObj = typeof spec.voice === 'string' ? { id: spec.voice } : spec.voice || {};
  const voice = voiceObj.id || voiceObj.voice || 'fr-FR-HenriNeural';
  const voiceRate = spec.voiceRate || voiceObj.rate || '+4%';
  const BEAT_PATH = BEAT_PATH_ARG || spec.music?.path || '';
  const AUDIO_TRACK = AUDIO_TRACK_ARG || spec.direction?.audioTrack || '';
  if (AUDIO_TRACK && !fs.existsSync(AUDIO_TRACK)) {
    console.error(`[audio] FATAL: Declared audioTrack not found on disk: ${AUDIO_TRACK}`);
    console.error('[audio] Refusing silent fallback to TTS. Verify direction.audioTrack or --audio-track.');
    process.exit(1);
  }
  const HAS_MASTER_AUDIO = Boolean(AUDIO_TRACK && fs.existsSync(AUDIO_TRACK));
  let MASTER_RMS_ENVELOPE = [];
  if (HAS_MASTER_AUDIO && !(PREVIEW_ONLY && spec.direction?.soundtrack)) {
    const mDur = probeDurationSec(AUDIO_TRACK);
    console.log(`[audio] Master track active: ${AUDIO_TRACK} (${mDur.toFixed(2)}s)`);
    // Streaming PCM RMS extraction (O(1) RAM, handles 60+ min documentaries with zero 64MB ENOBUFS cap)
    MASTER_RMS_ENVELOPE = await new Promise((resolve) => {
      try {
        const samplesPerFrame = Math.max(1, Math.round(4800 / fps));
        const ffPcm = spawn('ffmpeg', ['-v', 'error', '-i', AUDIO_TRACK, '-ac', '1', '-ar', '4800', '-f', 'f32le', 'pipe:1']);
        lowerPriority(ffPcm.pid);
        let leftover = Buffer.alloc(0);
        let frameSumSq = 0;
        let frameCount = 0;
        const rawRms = [];
        ffPcm.stdout.on('data', (chunk) => {
          const buf = leftover.length ? Buffer.concat([leftover, chunk]) : chunk;
          const usableBytes = buf.length - (buf.length % 4);
          for (let off = 0; off < usableBytes; off += 4) {
            const v = buf.readFloatLE(off);
            frameSumSq += v * v;
            frameCount += 1;
            if (frameCount >= samplesPerFrame) {
              rawRms.push(Math.sqrt(frameSumSq / frameCount));
              frameSumSq = 0;
              frameCount = 0;
            }
          }
          leftover = usableBytes < buf.length ? buf.subarray(usableBytes) : Buffer.alloc(0);
        });
        ffPcm.on('error', () => resolve([]));
        ffPcm.on('close', () => {
          if (frameCount > 0) rawRms.push(Math.sqrt(frameSumSq / frameCount));
          if (!rawRms.length) return resolve([]);
          const sorted = [...rawRms].sort((a, b) => a - b);
          const p98 = Math.max(0.05, sorted[Math.floor(sorted.length * 0.98)] || 0.25);
          resolve(rawRms.map((r) => Number(Math.min(1, r / p98).toFixed(3))));
        });
      } catch {
        resolve([]);
      }
    });
    if (MASTER_RMS_ENVELOPE.length) {
      console.log(`[audio] Streaming RMS lip-sync envelope extracted: ${MASTER_RMS_ENVELOPE.length} frames @ ${fps}fps`);
    }
  }
  const BEAT_VOL = spec.music?.volume ?? 0.11;

  const baseDims = getDimensions(format);
  const even = (n) => (n % 2 === 0 ? n : n + 1);
  const width = even(Math.round(baseDims.width * profile.scale));
  const height = even(Math.round(baseDims.height * profile.scale));

  const VOICE_LEAD_IN = 0.35;
  const VOICE_TAIL = 0.55;

  function sha256(str) {
    return crypto.createHash('sha256').update(str).digest('hex').slice(0, 16);
  }

  function probeDurationSec(filePath) {
    const res = spawnSync(
      'ffprobe',
      ['-v', 'error', '-show_entries', 'format=duration', '-of', 'default=noprint_wrappers=1:nokey=1', filePath],
      { encoding: 'utf8' },
    );
    const val = parseFloat((res.stdout || '').trim());
    return Number.isFinite(val) && val > 0 ? val : 4;
  }

  function synthesizeSceneAudio(text, sceneId, leadInSec = VOICE_LEAD_IN, voiceOverride, rateOverride) {
    const useVoice = voiceOverride || voice;
    const useRate = rateOverride || voiceRate;
    const audioHash = sha256(`v5|${text}|${useVoice}|${useRate}`);
    const audioPath = path.join(CACHE_DIR, `tts-${audioHash}.mp3`);
    const timingPath = path.join(CACHE_DIR, `tts-${audioHash}.timing.json`);
    if (!fs.existsSync(audioPath) || fs.statSync(audioPath).size < 512 || !fs.existsSync(timingPath)) {
      const res = spawnSync(
        process.execPath,
        [
          path.join(ROOT, 'scripts', 'tts-local.mjs'),
          '--text',
          text,
          '--voice',
          useVoice,
          '--rate',
          useRate,
          '--out',
          audioPath,
          '--timing-out',
          timingPath,
        ],
        { encoding: 'utf8', timeout: 60_000 },
      );
      if (res.status !== 0 || !fs.existsSync(audioPath)) {
        throw new Error(`TTS failed for scene ${sceneId}: ${res.stderr || res.stdout}`);
      }
    }
    const durationSec = probeDurationSec(audioPath);
    let timing = { durationSec, sentences: [], words: [] };
    if (fs.existsSync(timingPath)) {
      try {
        timing = JSON.parse(fs.readFileSync(timingPath, 'utf8'));
      } catch {
        // fallback empty timing
      }
    }
    // Offset cues by scene leadInSec so captions & visual beats align with adelay
    const shiftedTiming = {
      durationSec,
      sentences: (timing.sentences || []).map((s) => ({
        text: s.text,
        startSec: Number((s.startSec + leadInSec).toFixed(3)),
        endSec: Number((s.endSec + leadInSec).toFixed(3)),
      })),
      words: (timing.words || []).map((w) => ({
        text: w.text,
        startSec: Number((w.startSec + leadInSec).toFixed(3)),
        endSec: Number((w.endSec + leadInSec).toFixed(3)),
      })),
    };
    return { audioPath, audioHash, durationSec, timing: shiftedTiming };
  }

  function synthesizeDialogueAudio(turns, sceneId, leadInSec = VOICE_LEAD_IN) {
    const segPaths = [];
    const mergedSentences = [];
    const mergedWords = [];
    let cursor = leadInSec;
    const hashParts = [];

    turns.forEach((turn, i) => {
      const charVoice = spec.characters?.[turn.speaker]?.voice;
      const charRate = spec.characters?.[turn.speaker]?.voiceRate;
      const seg = synthesizeSceneAudio(
        turn.text,
        `${sceneId}-t${i}`,
        0,
        turn.voice || charVoice || voice,
        turn.rate || charRate || voiceRate,
      );
      hashParts.push(seg.audioHash);
      segPaths.push({ path: seg.audioPath, pauseSec: Number(turn.pauseAfterSec ?? 0.25) });
      for (const s of seg.timing.sentences) {
        mergedSentences.push({
          text: s.text,
          startSec: Number((s.startSec + cursor).toFixed(3)),
          endSec: Number((s.endSec + cursor).toFixed(3)),
        });
      }
      for (const w of seg.timing.words) {
        mergedWords.push({
          text: w.text,
          startSec: Number((w.startSec + cursor).toFixed(3)),
          endSec: Number((w.endSec + cursor).toFixed(3)),
        });
      }
      cursor += seg.durationSec + Number(turn.pauseAfterSec ?? 0.25);
    });

    const dlgHash = sha256(`dlg|${hashParts.join('|')}`);
    const outPath = path.join(CACHE_DIR, `tts-${dlgHash}.mp3`);
    if (!fs.existsSync(outPath) || fs.statSync(outPath).size < 512) {
      const inputs = [];
      const chains = [];
      const concatLabels = [];
      segPaths.forEach((seg, i) => {
        inputs.push('-i', seg.path);
        const padDur = seg.pauseSec > 0 ? `,apad=pad_dur=${seg.pauseSec.toFixed(2)}` : '';
        chains.push(`[${i}:a]aresample=48000,aformat=channel_layouts=stereo${padDur}[d${i}]`);
        concatLabels.push(`[d${i}]`);
      });
      chains.push(`${concatLabels.join('')}concat=n=${segPaths.length}:v=0:a=1[dout]`);
      const res = spawnSync(
        'ffmpeg',
        ['-y', ...inputs, '-filter_complex', chains.join(';'), '-map', '[dout]', '-c:a', 'libmp3lame', '-b:a', '128k', outPath],
        { encoding: 'utf8', timeout: 60_000 },
      );
      if (res.status !== 0 || !fs.existsSync(outPath)) {
        throw new Error(`Dialogue concat failed for ${sceneId}: ${res.stderr?.slice(-400)}`);
      }
    }
    const durationSec = probeDurationSec(outPath);
    return { audioPath: outPath, audioHash: dlgHash, durationSec, timing: { durationSec, sentences: mergedSentences, words: mergedWords } };
  }

  async function createTailwindBuilder() {
    return compileTailwind('@import "tailwindcss";', {
      async loadStylesheet(id, base) {
        if (id === 'tailwindcss') {
          const p = path.join(ROOT, 'node_modules', 'tailwindcss', 'index.css');
          return { path: p, base: path.dirname(p), content: fs.readFileSync(p, 'utf8') };
        }
        const p = path.resolve(base, id);
        return { path: p, base: path.dirname(p), content: fs.readFileSync(p, 'utf8') };
      },
    });
  }
  function buildTailwindForHtml(compiled, html) {
    const candidates = new Set();
    for (const m of html.matchAll(/class="([^"]+)"/g)) {
      for (const cls of m[1].split(/\s+/)) {
        if (cls) candidates.add(cls);
      }
    }
    return compiled.build([...candidates]);
  }

  const activeScenes = spec.scenes
    .map((scene, idx) => ({ scene, idx }))
    .filter(({ scene }) => !ONLY_SCENES || ONLY_SCENES.has(scene.id) || (scene.key && ONLY_SCENES.has(scene.key)));

  // Precompute exact V_BATCH_SIZE=16 cut-snapped batch boundaries so overlapOutFrames matches mergeVideoBatchWithXfade 1:1
  const V_BATCH_SIZE = 16;
  const batchTailPositions = new Set();
  for (let bi = 0; bi < activeScenes.length; ) {
    let bend = Math.min(activeScenes.length, bi + V_BATCH_SIZE);
    if (bend < activeScenes.length) {
      for (let k = bend; k > bi + 4; k--) {
        if (activeScenes[k].scene.transition?.type === 'cut') {
          bend = k;
          break;
        }
      }
    }
    batchTailPositions.add(bend - 1);
    bi = bend;
  }

  // 1. Frame-exact timeline durations (ZERO xfade overlap padding on "cut" transitions -> fixes +5.04s A/V drift!)
  const prepared = activeScenes.map(({ scene, idx }, pos) => {
    if (HAS_MASTER_AUDIO) {
      const baseDur = Number(scene.durationSec || scene.minDuration || 4);
      const nominalFrames = Math.max(1, Math.round(baseDur * fps));
      const nextScene = pos < activeScenes.length - 1 ? activeScenes[pos + 1].scene : null;
      const isBatchTail = batchTailPositions.has(pos);
      const nextTr = nextScene?.transition || spec.direction?.defaultTransition;
      const nextTrDur = nextTr && nextTr.type !== 'cut' ? transitionSec(nextTr) : 0;
      const overlapOutFrames =
        !isBatchTail && nextScene && nextTrDur > 0
          ? Math.min(Math.floor(nominalFrames * 0.4), Math.round(nextTrDur * fps))
          : 0;
      const totalFrames = nominalFrames + overlapOutFrames;
      const exactDurationSec = totalFrames / fps;
      return {
        scene,
        idx,
        nominalFrames,
        overlapOutFrames,
        audio: { audioPath: '', audioHash: 'master', durationSec: exactDurationSec, timing: { durationSec: exactDurationSec, sentences: [], words: [] } },
        totalFrames,
        exactDurationSec,
      };
    }
    const narrationMode = scene.narrationMode || 'voiceover';
    const leadInSec = scene.leadInSec ?? VOICE_LEAD_IN;
    const tailSec = scene.tailSec ?? VOICE_TAIL;
    if (narrationMode === 'silent' || narrationMode === 'clip-audio') {
      const rawDur = Number(scene.durationSec || scene.minDuration || 4);
      const totalFrames = Math.max(1, Math.ceil(rawDur * fps));
      const exactDurationSec = totalFrames / fps;
      return {
        scene,
        idx,
        audio: {
          audioPath: '',
          audioHash: `${narrationMode}|${scene.clipAudio?.src || ''}|${exactDurationSec.toFixed(3)}`,
          durationSec: exactDurationSec,
          timing: { durationSec: exactDurationSec, sentences: [], words: [] },
        },
        totalFrames,
        exactDurationSec,
      };
    }
    const sceneChar = scene.characterRef ? spec.characters?.[scene.characterRef] : undefined;
    const audio = scene.dialogue?.length
      ? synthesizeDialogueAudio(scene.dialogue, scene.id || `s${idx + 1}`, leadInSec)
      : synthesizeSceneAudio(
          scene.voiceover,
          scene.id || `s${idx + 1}`,
          leadInSec,
          scene.voice || sceneChar?.voice,
          scene.voiceRate || sceneChar?.voiceRate,
        );
    const voiceTarget = audio.durationSec + leadInSec + tailSec;
    const rawDur =
      syncMode === 'voice'
        ? Math.max(3.0, voiceTarget)
        : Math.max(Number(scene.minDuration || 4), voiceTarget);
    const totalFrames = Math.max(1, Math.ceil(rawDur * fps));
    const exactDurationSec = totalFrames / fps;
    return { scene, idx, audio, totalFrames, exactDurationSec };
  });

  // 1.5 Pre-highlight all code blocks offline with Shiki (VS Code TextMate grammars)
  const shikiMap = {};
  for (const { scene } of prepared) {
    if (scene.code?.lines?.length) {
      shikiMap[`${scene.id}:code`] = await highlightBlockWithShiki(scene.code.lines, scene.code.filename);
    }
    if (scene.codeDiff) {
      shikiMap[`${scene.id}:before`] = await highlightBlockWithShiki(
        scene.codeDiff.beforeLines,
        scene.codeDiff.beforeLabel,
        'github-light',
      );
      shikiMap[`${scene.id}:after`] = await highlightBlockWithShiki(
        scene.codeDiff.afterLines,
        scene.codeDiff.afterLabel,
        'github-dark',
      );
    }
    if (scene.flowDiagram?.target?.codeLines?.length) {
      shikiMap[`${scene.id}:flow`] = await highlightBlockWithShiki(
        scene.flowDiagram.target.codeLines,
        scene.flowDiagram.target.filename || 'main.rs',
      );
    }
  }

  // 2. Compile Tailwind CSS v4 once, then build per-scene CSS so scene 2 changes never invalidate scene 1 cache
  const tailwindBuilder = await createTailwindBuilder();
  const draftHtmls = prepared.map(({ scene, idx, audio, exactDurationSec }) =>
    compileSceneHtml(scene, {
      theme,
      format,
      durationSec: exactDurationSec,
      sceneIndex: idx,
      totalScenes: spec.scenes.length,
      tailwindCss: '',
      gsapPath: pathToFileURL(GSAP_PATH).href,
      timing: audio.timing,
      captions: captionsEnabled,
      useXfade: true,
      hideFooter,
      fonts: spec.direction?.fonts,
      palette: spec.direction?.palette,
      safeZone: spec.direction?.safeZone,
      motion: spec.direction?.motion,
      motionBlur: spec.direction?.motionBlur,
      characters: spec.characters,
      shikiMap,
    }),
  );
  const sceneTailwindCss = draftHtmls.map((h) => buildTailwindForHtml(tailwindBuilder, h));
  phaseMarks.push(performance.now());

  let mark = '';
  const engineMark = () => {
    const program = findEngine3d();
    if (!program) throw new Error(`This film has a "scene-3d" but the 3D engine is not here. ${HOW_TO_GET}`);
    return (mark ||= engine3dMark(program));
  };
  const ms2dBin = !PREVIEW_ONLY && !captionsEnabled && !isMs2dFastPathDisabled() ? findMs2dBinary(ROOT) : null;
  let ms2dMarkCache = '';
  const getMs2dMark = () => {
    if (!ms2dBin) return '';
    if (!ms2dMarkCache) {
      const st = fs.statSync(ms2dBin);
      ms2dMarkCache = sha256(`${st.size}:${st.mtimeMs}`);
    }
    return ms2dMarkCache;
  };
  const usesMs2d = (scene) => Boolean(ms2dBin && canRenderScenePureRust2D(scene));

  // 3. Final scene HTML + SHA-256 cache key (advances rmsCursor by nominalFrames -> ZERO lip-sync drift!)
  let rmsCursor = 0;
  const sceneJobs = prepared.map(({ scene, idx, audio, totalFrames, exactDurationSec, nominalFrames, overlapOutFrames }, pos) => {
    const stepFrames = typeof nominalFrames === 'number' ? nominalFrames : totalFrames;
    const sceneRms = MASTER_RMS_ENVELOPE.length
      ? MASTER_RMS_ENVELOPE.slice(rmsCursor, rmsCursor + totalFrames)
      : undefined;
    rmsCursor += stepFrames;
    const html = compileSceneHtml(scene, {
      theme,
      format,
      durationSec: exactDurationSec,
      sceneIndex: idx,
      totalScenes: spec.scenes.length,
      tailwindCss: sceneTailwindCss[pos],
      gsapPath: pathToFileURL(GSAP_PATH).href,
      timing: audio.timing,
      captions: captionsEnabled,
      useXfade: true,
      hideFooter,
      fonts: spec.direction?.fonts,
      palette: spec.direction?.palette,
      safeZone: spec.direction?.safeZone,
      motion: spec.direction?.motion,
      motionBlur: spec.direction?.motionBlur,
      characters: spec.characters,
      shikiMap,
      fps,
      audioRms: sceneRms,
    });
    // The sound is inside the cached scene: another choice of sound is another scene.
    const sfxTag = scene.transition?.sfx || spec.direction?.sfx === false ? `|sfx:${scene.transition?.sfx || 'none'}` : '';
    // A 3D scene depends on the program that draws it and on the files it opens.
    const scene3d = scene3dOf(scene);
    const mark3d = scene3d ? `|3d:${engineMark()}|${sha256(JSON.stringify(withCode(scene3d, specDir)))}${filesOf(scene3d).map((k) => { const s = fs.statSync(resolvedAssets[k]); return `|${k}:${s.size}:${s.mtimeMs}`; }).join('')}` : '';
    const mark2d = usesMs2d(scene) ? `|ms2d:${getMs2dMark()}` : '';
    const sceneKey = sha256(`v8|${PROFILE_NAME}|${VIDEO_ENCODER}|${html}|${audio.audioHash}|${width}x${height}@${fps}${sfxTag}${mark3d}${mark2d}`);
    const htmlPath = path.join(CACHE_DIR, `scene-${sceneKey}.html`);
    const mp4Path = path.join(CACHE_DIR, `scene-${sceneKey}.mp4`);
    const previewPath = path.join(PREVIEW_DIR, `scene-${String(idx + 1).padStart(2, '0')}.png`);
    fs.writeFileSync(htmlPath, html, 'utf8');
    return { scene, idx, audio, totalFrames: BENCH_PICTURES ? Math.min(BENCH_PICTURES, totalFrames) : totalFrames, exactDurationSec, nominalFrames: stepFrames, overlapOutFrames: overlapOutFrames || 0, htmlPath, mp4Path, previewPath, sceneKey };
  });

  /** Scenes joined together are remembered with the way they are joined. */
  const joinKey = (j) => `${j.sceneKey}:${JSON.stringify(j.scene.transition ?? spec.direction?.defaultTransition ?? null)}`;
  const globalFadeOutSec = Number(spec.direction?.fadeOutSec ?? spec.music?.fadeOutSec ?? 0.3);
  const targetLoudness = spec.direction?.loudness ?? genreOf(spec.direction?.genre)?.loudness ?? -16;
  const credits = soundCredits(sceneJobs.flatMap((j) => [...(j.scene.cues || []), ...(j.scene.beats || [])])
    .map((c) => (c.sfx ? resolveCueSound(c.sfx, { specDir, repoRoot: ROOT, sfxDir: SFX_DIR }) : undefined))
    .filter(Boolean).map((file) => ({ credit: creditFor(file) })));
  const fileSig = (p) => {
    if (!p) return '';
    try {
      const st = fs.statSync(p);
      return `${p}:${st.size}:${st.mtimeMs}`;
    } catch {
      return '';
    }
  };
  const sfxSigs = sceneJobs.flatMap((j) =>
    [...(j.scene.cues || []), ...(j.scene.beats || [])]
      .map((c) => (c.sfx ? resolveCueSound(c.sfx, { specDir, repoRoot: ROOT, sfxDir: SFX_DIR }) : undefined))
      .filter(Boolean)
      .map(fileSig),
  );
  const soundbedsSigs = (spec.direction?.soundbeds || []).map((sb) => ({
    sig: fileSig(sb.src),
    start: sb.start ?? null,
    end: sb.end ?? null,
    fadeIn: sb.fadeIn ?? null,
    fadeOut: sb.fadeOut ?? null,
    volume: sb.volume ?? null,
    loop: sb.loop ?? null,
  }));
  const filmKey = computeWholeFilmCacheKey({
    profile: PROFILE_NAME,
    encoder: VIDEO_ENCODER,
    width,
    height,
    fps,
    scenes: sceneJobs.map(joinKey),
    hasMasterAudio: HAS_MASTER_AUDIO,
    masterAudioSig: HAS_MASTER_AUDIO ? fileSig(AUDIO_TRACK) : '',
    musicSig: fileSig(BEAT_PATH),
    musicVol: BEAT_VOL,
    soundbedsSigs,
    sfxSigs,
    loudness: targetLoudness,
    fadeOutSec: globalFadeOutSec,
    credits,
  });

  const journalPath = OUT_MP4 ? path.join(path.dirname(OUT_MP4), 'render-journal.json') : '';
  const shotsTaken = [];
  const previewWarnings = [];
  const seenPreviewWarnings = new Set();
  const pushPreviewWarning = (w) => {
    const s = String(w || '').trim();
    if (s && !seenPreviewWarnings.has(s)) {
      seenPreviewWarnings.add(s);
      previewWarnings.push(s);
    }
  };
  const noCacheFlag = process.argv.includes('--no-cache');
  const checkpoint = (!PREVIEW_ONLY && !noCacheFlag)
    ? loadRenderCheckpoint(CACHE_DIR, filmKey)
    : { filmKey, completedScenes: {}, updatedAt: null };
  const completedScenes = { ...checkpoint.completedScenes };
  const recordCompletedScene = (job) => {
    if (PREVIEW_ONLY || noCacheFlag) return;
    try {
      const st = fs.statSync(job.mp4Path);
      if (st.size <= 0) return;
      completedScenes[job.sceneKey] = {
        sceneId: job.scene.id ?? job.scene.key ?? `s${job.idx + 1}`,
        mp4Path: job.mp4Path,
        size: st.size,
        completedAt: new Date().toISOString(),
      };
      saveRenderCheckpoint(CACHE_DIR, filmKey, completedScenes);
    } catch {
      // Checkpoint write failure is non-fatal.
    }
  };
  const hasCompleteSceneFile = (j) => {
    if (noCacheFlag) return false;
    const cp = checkpoint.completedScenes[j.sceneKey];
    const candidatePath = cp?.mp4Path || j.mp4Path;
    if (!fs.existsSync(candidatePath)) return false;
    return fs.statSync(candidatePath).size >= 4096;
  };
  const uncached = PREVIEW_ONLY
    ? sceneJobs
    : sceneJobs.filter((j) => !hasCompleteSceneFile(j));
  const cacheHits = PREVIEW_ONLY ? 0 : sceneJobs.length - uncached.length;
  if (RESUME && journalPath && fs.existsSync(journalPath)) {
    console.log(`[resume] Found render journal: ${journalPath} (${cacheHits}/${sceneJobs.length} scene cache hits)`);
  }

  // One line per second for whoever follows the render: pictures drawn out of all those to draw.
  const picturesToDraw = uncached.reduce((n, j) => n + j.totalFrames, 0);
  let picturesDrawn = 0;
  let lastTold = 0;
  const tellPicture = () => {
    picturesDrawn += 1;
    if (Date.now() - lastTold < 1000 && picturesDrawn < picturesToDraw) return;
    lastTold = Date.now();
    process.stderr.write(`image ${picturesDrawn}/${picturesToDraw}\n`);
  };
  // The picture just drawn, for whoever watches the render. Written apart then renamed: never half a picture.
  const LIVE_PICTURE = process.env.MDE_LIVE_PICTURE || '';
  let lastShown = 0;
  const showPicture = (jpeg) => {
    if (!LIVE_PICTURE || Date.now() - lastShown < 1500) return;
    lastShown = Date.now();
    try {
      fs.writeFileSync(`${LIVE_PICTURE}.part`, jpeg);
      fs.renameSync(`${LIVE_PICTURE}.part`, LIVE_PICTURE);
    } catch {
      // Being read right now: the next one will do.
    }
  };
  const tellScene = (what, job) => { if (!PREVIEW_ONLY) process.stderr.write(`${what} ${job.scene.id ?? job.scene.key ?? job.idx + 1}\n`); };
  for (const job of PREVIEW_ONLY ? [] : sceneJobs.filter((j) => !uncached.includes(j))) tellScene('scene-prete', job);

  /** One browser for the whole render: a second scene at once is one more page in it, not one more browser. */
  async function openBrowser() {
    const port = BASE_PORT;
    const profileDir = fs.mkdtempSync(path.join(os.tmpdir(), 'ms-chrome-'));
    const bootStart = performance.now();

    const chrome = spawn(
      CHROME,
      [
        '--headless=new',
        // The profile is throwaway; incognito skips its cookie-store setup, which delays the
        // first request by 3-5 s (measured, Chrome 159 on Windows).
        '--incognito',
        `--user-data-dir=${profileDir}`,
        '--no-first-run',
        '--no-default-browser-check',
        '--disable-extensions',
        '--disable-background-networking',
        '--disable-sync',
        '--disable-dev-shm-usage',
        '--js-flags=--max-old-space-size=512',
        '--remote-debugging-address=127.0.0.1',
        `--remote-debugging-port=${port}`,
        `--window-size=${width},${height}`,
        '--hide-scrollbars',
        '--disable-gpu-sandbox',
        ...drawingFlags(CHROME),
        ...(DIRECT ? [DIRECT_FLAG] : []),
        '--force-device-scale-factor=1',
        '--allow-file-access-from-files',
        'about:blank',
      ],
      { stdio: ['ignore', 'ignore', 'pipe'] },
    );
    lowerPriority(chrome.pid);
    let chromeErr = '';
    chrome.stderr?.on('data', (d) => {
      chromeErr += d.toString();
    });

    const close = () => {
      chrome.kill();
      try {
        fs.rmSync(profileDir, { recursive: true, force: true, maxRetries: 3, retryDelay: 150 });
      } catch {
        // Windows may hold Chrome lock briefly; OS temp will clean up
      }
    };
    // The first start of the day may be long: Windows reads the whole browser before letting it run. As long as it lives, wait.
    const until = Date.now() + 100_000;
    while (Date.now() < until && chrome.exitCode === null) {
      try {
        const at = port || Number(fs.readFileSync(path.join(profileDir, 'DevToolsActivePort'), 'utf8').split('\n')[0]);
        const tabs = await (await fetch(`http://127.0.0.1:${at}/json`)).json();
        const free = tabs.filter((t) => t.type === 'page' && t.webSocketDebuggerUrl).map((t) => t.webSocketDebuggerUrl);
        if (free.length) {
          captureDetail.chromeBootSec += (performance.now() - bootStart) / 1000;
          const newPage = async () => free.shift() ?? (await (await fetch(`http://127.0.0.1:${at}/json/new?about:blank`, { method: 'PUT' })).json()).webSocketDebuggerUrl;
          const why = () => `(code ${chrome.exitCode ?? chrome.signalCode ?? 'none'}) ${chromeErr.slice(-600)}`;
          return { newPage, close, why };
        }
      } catch {
        // retry
      }
      await new Promise((r) => setTimeout(r, 250));
    }
    const why = chrome.exitCode === null ? 'The browser did not answer in 100 s.' : `The browser closed by itself (code ${chrome.exitCode}):`;
    close();
    throw new Error(`${why} ${chromeErr.slice(-400)}`);
  }

  /** Who receives the raw pictures of a page, by scene. */
  const receivers = new Map();
  let engineBusy = false;
  const usesEngine = (j) => Boolean(scene3dOf(j.scene));
  async function runWorker(browser, queue) {
    const ws = new WebSocket(await browser.newPage());
    await new Promise((resolve, reject) => {
      ws.addEventListener('open', resolve, { once: true });
      ws.addEventListener('error', reject, { once: true });
    });

    let msgId = 1;
    const pending = new Map();
    // A browser that dies answers nothing more: say it, rather than wait for ever.
    ws.addEventListener('close', async (end) => {
      if (!pending.size) return;
      const lost = [...pending.values()];
      pending.clear();
      await new Promise((r) => setTimeout(r, 300)); // its last words
      for (const { reject } of lost) reject(new Error(`The browser closed during the render: ${end.code} ${end.reason} ${browser.why()}`));
    });
    ws.addEventListener('message', (ev) => {
      const msg = JSON.parse(ev.data.toString());
      if (msg.id && pending.has(msg.id)) {
        const { resolve, reject } = pending.get(msg.id);
        pending.delete(msg.id);
        if (msg.error) reject(new Error(msg.error.message));
        else resolve(msg.result);
      }
    });

    function cdp(method, params = {}) {
      const id = msgId++;
      return new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject });
        ws.send(JSON.stringify({ id, method, params }));
      });
    }

    await cdp('Page.enable');
    await cdp('Emulation.setDeviceMetricsOverride', {
      width: baseDims.width,
      height: baseDims.height,
      deviceScaleFactor: profile.scale,
      mobile: format === '9:16',
    });

    let engine3d;
    let mine = false; // this worker is the one that draws with the 3D engine

    try {
      for (;;) {
        if (mine) engineBusy = mine = false;
        const job = nextScene(queue, engineBusy, usesEngine);
        if (!job) break;
        if (usesEngine(job)) engineBusy = mine = true;
        const pageStart = performance.now();

        const sceneUrl = localBaseUrl
          ? `${localBaseUrl}/cache/${encodeURIComponent(path.basename(job.htmlPath))}`
          : pathToFileURL(job.htmlPath).href;
        await cdp('Page.navigate', { url: sceneUrl });
        // A busy computer may need long to open the page; a page that is open and has no clock is broken.
        for (let opened = 0, until = Date.now() + 90_000; ;) {
          const state = (await cdp('Runtime.evaluate', { expression: 'typeof window.seekTo === "function" ? "ready" : location.href === "about:blank" ? "loading" : document.readyState' })).result?.value;
          if (state === 'ready') break;
          if (state === 'complete') opened ||= Date.now();
          if (opened && Date.now() - opened > 5000) throw new Error(`Scene "${job.scene.key || job.scene.id}": its page opened without anything to draw`);
          if (Date.now() > until) throw new Error('The computer is overloaded: the scene did not open in 90 s. Nothing is wrong in the film. Close other programs, or try again with fewer scenes.');
          await new Promise((r) => setTimeout(r, 100));
        }
        // Wait deterministically for web fonts (capped at 1500ms for offline reliability)
        await cdp('Runtime.evaluate', {
          expression: 'Promise.race([document.fonts ? document.fonts.ready : Promise.resolve(), new Promise(r => setTimeout(r, 1500))])',
          awaitPromise: true,
        });
        // Wait for any real Rive WASM actor instances to finish initializing
        await cdp('Runtime.evaluate', {
          expression: 'window.__mdeRiveReady ? Promise.race([window.__mdeRiveReady, new Promise(r => setTimeout(r, 4000))]) : Promise.resolve()',
          awaitPromise: true,
        });

        captureDetail.pageReadySec += (performance.now() - pageStart) / 1000;

        // Wait for any inline <video> elements to decode and paint their frame before capturing
        // A scene that fails to draw must stop the render, not end up as an empty picture.
        const mustDraw = (tSec, { exceptionDetails: broken }) => {
          if (broken) throw new Error(`Scene "${job.scene.key || job.scene.id}" failed at ${tSec.toFixed(2)} s: ${broken.exception?.description || broken.text}`);
        };
        const waitVideosReady = async (tSec) => {
          mustDraw(tSec, await cdp('Runtime.evaluate', {
            expression: `(async () => {
              const vids = Array.from(document.querySelectorAll('video'));
              if (!vids.length) { await window.seekTo(${tSec.toFixed(4)}); return true; }
              await Promise.all(vids.map((v) => {
                if (v.readyState >= 2) return Promise.resolve();
                return new Promise((res) => {
                  let settled = false;
                  const done = () => {
                    if (settled) return;
                    settled = true;
                    v.removeEventListener('loadeddata', done);
                    v.removeEventListener('canplay', done);
                    v.removeEventListener('error', done);
                    res();
                  };
                  v.addEventListener('loadeddata', done, { once: true });
                  v.addEventListener('canplay', done, { once: true });
                  v.addEventListener('error', done, { once: true });
                  if (v.networkState === 0 && v.readyState === 0) {
                    try { v.load(); } catch {}
                  }
                  setTimeout(done, 8000);
                });
              }));
              await window.seekTo(${tSec.toFixed(4)});
              await Promise.all(vids.map((v) => new Promise((res) => {
                if (!v.seeking) { res(); return; }
                let settled = false;
                const done = () => {
                  if (settled) return;
                  settled = true;
                  v.removeEventListener('seeked', done);
                  v.removeEventListener('error', done);
                  res();
                };
                v.addEventListener('seeked', done, { once: true });
                v.addEventListener('error', done, { once: true });
                setTimeout(done, 3000);
              })));
              await Promise.all(vids.map((v) =>
                typeof v.requestVideoFrameCallback === 'function'
                  ? new Promise((res) => {
                      let done = false;
                      const finish = () => { if (!done) { done = true; res(); } };
                      v.requestVideoFrameCallback(finish);
                      setTimeout(finish, 140);
                    })
                  : Promise.resolve()
              ));
              await new Promise((res) => {
                requestAnimationFrame(() => requestAnimationFrame(res));
              });
              return true;
            })()`,
            awaitPromise: true,
          }));
        };

        // A 3D scene: the engine draws it and feeds the encoder; the page is only laid over it, and photographed only when it changed.
        const is3d = Boolean(scene3dOf(job.scene));
        let over = false; // the page over the 3D picture comes as raw bytes
        let taken = 0;
        /** One raw picture. The browser does not see what each one leaves behind (12 MB, measured): it is told to tidy up. */
        const takeDirect = async (t, now = '') => {
          taken += 1;
          if (taken % (is3d ? Math.ceil(TIDY_EVERY / 2) : TIDY_EVERY) === 0) await cdp('HeapProfiler.collectGarbage');
          mustDraw(t, await cdp('Runtime.evaluate', { expression: `window.__direct.take(${t.toFixed(4)})${now}`, awaitPromise: true }));
        };
        const page3d = async (t) => {
          if (over) return takeDirect(t, '.then(() => window.__direct.end())');
          mustDraw(t, await cdp('Runtime.evaluate', { expression: `window.seekTo(${t.toFixed(4)})`, awaitPromise: true }));
          await engine3d.over3d(Buffer.from((await cdp('Page.captureScreenshot', { format: 'png', optimizeForSpeed: true })).data, 'base64'));
        };
        /** Asked once for the whole scene: each question to the page costs 100 ms while the graphics card draws. */
        const changes3d = async () => {
          const r = await cdp('Runtime.evaluate', { expression: `window.__changes3d(${BENCH_PICTURES ? Math.round(job.exactDurationSec * fps) : job.totalFrames}, ${fps})`, awaitPromise: true, returnByValue: true });
          mustDraw(0, r);
          return new Set(r.result.value);
        };
        const open3d = async (ffmpeg = []) => {
          engine3d ??= await Engine3d.start();
          await cdp('Emulation.setDefaultBackgroundColorOverride', { color: { r: 0, g: 0, b: 0, a: 0 } });
          const read = await cdp('Runtime.evaluate', { awaitPromise: true, returnByValue: true, expression: `(async () => {
            document.head.insertAdjacentHTML('beforeend', '<style>html,body,.art-stage{background:transparent!important}#art-bg-root{display:none!important}</style>');
            window.__changes3d = async (count, fps) => {
              const look = (e) => (e.tagName === 'SCRIPT' || e.id === 'art-bg-root' ? '' : e.cloneNode(false).outerHTML + [...e.childNodes].map((c) => (c.nodeType === 1 ? look(c) : c.nodeType === 3 ? c.data : '')).join(''));
              const out = [];
              const painted = () => document.querySelector('.art-stage canvas,.art-stage video,.art-stage iframe') || document.getAnimations().length;
              // Painted from end to end: every picture is taken, no need to play the whole scene once more to know it.
              let always = true;
              for (let i = 0; i < 9 && always; i++) { const work = window.seekTo((count - 1) * i / 8 / fps); if (work) await work; always = Boolean(painted()); }
              if (always) return [...Array(count).keys()];
              for (let f = 0, last; f < count; f++) {
                const work = window.seekTo(f / fps);
                if (work) await work;
                // What moves by itself, or is painted, cannot be compared: photographed each time.
                const now = painted() ? f : look(document.body);
                if (now !== last) out.push(f);
                last = now;
              }
              return out;
            };
            await window.seekTo(0);
            await Promise.all([...document.images].map((i) => i.decode().catch(() => {})));
            return JSON.stringify(window.__scene3d);
          })()` });
          mustDraw(0, read);
          const scene = withCode(withFiles(JSON.parse(read.result.value), resolvedAssets), specDir);
          if (PREVIEW_ONLY && PROFILE_NAME === 'draft') scene.flou_mouvement = 0;
          await engine3d.ask({ ouvre: { scene, dossier: specDir, largeur: width, hauteur: height, duree: job.exactDurationSec, ips: fps, ffmpeg } })
            .catch((e) => { throw new Error(`Scene "${job.scene.key || job.scene.id}", 3D: ${e.message}`); });
        };
        const close3d = async () => {
          await cdp('Emulation.setDefaultBackgroundColorOverride', {});
          await engine3d.ask('ferme');
        };
        /** Lightweight DOM check for overlapping or viewport-clipped leaf text elements. */
        const checkDomTextWarnings = async (t) => {
          const r = await cdp('Runtime.evaluate', {
            returnByValue: true,
            expression: `(() => {
              const out = [];
              const vw = window.innerWidth || ${baseDims.width};
              const vh = window.innerHeight || ${baseDims.height};
              const els = [];
              for (const el of document.querySelectorAll('text,h1,h2,h3,h4,h5,h6,p,span,div')) {
                const tag = el.tagName.toLowerCase();
                if ((tag === 'span' || tag === 'div') && el.children.length > 0) continue;
                const txt = (el.textContent || '').trim();
                if (!txt) continue;
                const st = getComputedStyle(el);
                if (st.display === 'none' || st.visibility === 'hidden' || parseFloat(st.opacity || '1') <= 0.05) continue;
                const rect = el.getBoundingClientRect();
                if (rect.width < 2 || rect.height < 2) continue;
                if (rect.left < -2 || rect.top < -2 || rect.right > vw + 2 || rect.bottom > vh + 2) {
                  out.push('clip: "' + txt.slice(0, 28) + '"');
                }
                els.push({ rect, txt: txt.slice(0, 24) });
              }
              for (let i = 0; i < els.length; i++) {
                const a = els[i].rect;
                for (let j = i + 1; j < els.length; j++) {
                  const b = els[j].rect;
                  const ox = Math.max(0, Math.min(a.right, b.right) - Math.max(a.left, b.left));
                  const oy = Math.max(0, Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top));
                  if (ox * oy > 18) {
                    out.push('overlap: "' + els[i].txt + '" / "' + els[j].txt + '" (' + Math.round(ox * oy) + 'px2)');
                    if (out.length >= 12) return out;
                  }
                }
              }
              return out;
            })()`,
          }).catch(() => null);
          const items = r?.result?.value;
          if (Array.isArray(items)) {
            const label = job.scene.id ?? job.scene.key ?? job.idx + 1;
            for (const msg of items) pushPreviewWarning(`[${label} @ ${t.toFixed(2)}s] ${msg}`);
          }
        };
        /** One full picture in a file. */
        const photo = async (t, file) => {
          if (is3d) {
            await page3d(t);
            const ans = await engine3d.ask({ photo: { t, fichier: path.resolve(file) } });
            if (Array.isArray(ans?.warnings)) {
              const label = job.scene.id ?? job.scene.key ?? job.idx + 1;
              for (const w of ans.warnings) pushPreviewWarning(`[${label} @ ${t.toFixed(2)}s] ${w}`);
            }
            if (PREVIEW_ONLY) await checkDomTextWarnings(t);
            return;
          }
          await waitVideosReady(t);
          fs.writeFileSync(file, Buffer.from((await cdp('Page.captureScreenshot', { format: 'png' })).data, 'base64'));
          if (PREVIEW_ONLY) await checkDomTextWarnings(t);
        };

        /** The scene and the second, drawn apart: the sheet says which picture to correct, and the picture stays whole. */
        const nameplate = async (words, file) => {
          const out = file.replace(/\.png$/, '.nom.png');
          await cdp('Runtime.evaluate', { expression: `(() => { const d = document.createElement('div'); d.id = 'mde-nom'; d.textContent = ${JSON.stringify(words)}; d.style.cssText = 'position:fixed;left:0;top:0;width:100vw;height:64px;z-index:2147483647;background:#000;color:#fff;font:600 40px/64px sans-serif;padding-left:16px;box-sizing:border-box;white-space:pre'; document.body.append(d); })()` });
          const { data } = await cdp('Page.captureScreenshot', { format: 'png', clip: { x: 0, y: 0, width: baseDims.width, height: 64, scale: 1 } });
          await cdp('Runtime.evaluate', { expression: `document.getElementById('mde-nom').remove()` });
          fs.writeFileSync(out, Buffer.from(data, 'base64'));
          return out;
        };

        const previewTime = Math.min(job.exactDurationSec - 0.35, job.exactDurationSec * 0.72);
        if (PREVIEW_ONLY) {
          if (is3d) await open3d();
          if (PREVIEW_MULTI) {
            const base = job.previewPath.replace(/\.png$/i, '');
            const times = buildPreviewShotTimes({
              durationSec: job.exactDurationSec,
              is3d,
              previewAt: PREVIEW_AT,
              previewPct: PREVIEW_PCT,
              cues: job.scene.cues,
            });
            const shots = times.map((t) => ({ tag: `t${t.toFixed(2).padStart(6, '0')}`, t }));
            for (const sh of shots) {
              const file = `${base}-${sh.tag}.png`;
              await photo(sh.t, file);
              const scene = job.scene.id ?? job.scene.key;
              shotsTaken.push({ idx: job.idx, scene, t: sh.t, file, label: await nameplate(`${scene}   ${sh.t.toFixed(2)} s`, file) });
            }
          } else {
            await photo(Math.max(0.5, previewTime), job.previewPath);
            shotsTaken.push({ idx: job.idx, scene: job.scene.id ?? job.scene.key, t: Math.max(0.5, previewTime), file: job.previewPath });
          }
          if (is3d) await close3d();
          continue;
        }

        const previewFrame = Math.min(job.totalFrames - 1, Math.round(job.totalFrames * 0.72));
        // Only play a transition SFX when the scene explicitly asks for one (P4).
        const sfxFile = job.scene.transition?.sfx || '';
        const sfxPath = sfxFile ? resolveCueSound(sfxFile, { specDir, repoRoot: ROOT, sfxDir: SFX_DIR }) : '';
        const hasSfx = Boolean(sfxPath);
        const delayMs = Math.round(VOICE_LEAD_IN * 1000);
        const durStr = job.exactDurationSec.toFixed(4);

        const hasVideoEl =
          job.scene.layout === 'video-overlay-card' ||
          (typeof job.scene.background === 'object' && job.scene.background?.type === 'video');
        /** Raw pictures when the page can give them and they are the ones a photo shows; else a photo of each, and why. */
        const goDirect = async () => {
          if (!DIRECT || !localBaseUrl || profile.scale !== 1 || baseDims.width !== width || baseDims.height !== height) return 'not asked';
          const run = async (expression) => {
            const r = await cdp('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
            if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description?.split('\n')[0] || r.exceptionDetails.text);
            return r.result.value;
          };
          if (hasVideoEl || (await run(`Boolean(document.querySelector('video,iframe'))`))) return 'a video or a frame inside';
          try {
            const photos = [];
            const times = [0.12, 0.5, 0.88].map((k) => k * job.exactDurationSec);
            for (const t of times) {
              await run(`window.seekTo(${t.toFixed(4)})`);
              const format = is3d ? 'png' : 'jpeg';
              photos.push(`data:image/${format};base64,${(await cdp('Page.captureScreenshot', { format, ...(is3d ? { optimizeForSpeed: true } : { quality: 90 }) })).data}`);
            }
            await run(directScript(width, height, `/picture/${job.sceneKey}`, is3d));
            // The first drawing prepares everything: it is not the one that is judged.
            await run('window.__direct.look(0)');
            for (const [i, t] of times.entries()) {
              await run(`window.__direct.look(${t.toFixed(4)})`);
              const gap = await run(`window.__direct.look(${t.toFixed(4)}, ${JSON.stringify(photos[i])})`);
              if (!alike(gap)) throw new Error(`not the same picture at ${t.toFixed(2)} s (${gap.mean.toFixed(2)}, ${gap.tile.toFixed(2)})`);
            }
            return '';
          } catch (e) {
            await cdp('Runtime.evaluate', { expression: 'window.__direct?.undo()' });
            return e.message;
          }
        };
        const checkStart = performance.now();
        let whyPhoto = is3d ? '' : await goDirect();
        const direct = !is3d && !whyPhoto;
        const checkMs = performance.now() - checkStart;

        const ffArgs = [
          '-y',
          '-threads', FF_THREADS,
          ...(direct ? directInput(width, height) : is3d ? ['-f', 'rawvideo', '-pix_fmt', 'nv12', '-color_range', 'tv', '-colorspace', 'bt470bg', '-s', `${width}x${height}`] : ['-f', 'image2pipe', '-vcodec', 'mjpeg']),
          '-r', String(fps),
          '-i', '-',
        ];
        const tmpMp4Path = `${job.mp4Path}.tmp.mp4`;
        if (HAS_MASTER_AUDIO) {
          ffArgs.push(
            '-map', '0:v',
            '-an',
            ...buildVideoEncoderArgs(VIDEO_ENCODER, profile, FF_THREADS),
            ...(VIDEO_ENCODER === 'libx264' ? ['-g', String(fps), '-keyint_min', String(fps), '-sc_threshold', '0'] : ['-g', String(fps)]),
            '-pix_fmt', 'yuv420p',
            '-t', durStr,
            '-movflags', '+faststart',
            tmpMp4Path,
          );
        } else {
          const clipSrc =
            job.scene.clipAudio?.src && fs.existsSync(job.scene.clipAudio.src)
              ? job.scene.clipAudio.src
              : '';
          const plan = buildSceneAudioPlan({
            narrationMode: job.scene.narrationMode || 'voiceover',
            voicePath: job.audio.audioPath,
            clipAudioPath: clipSrc,
            clipTrimStart: job.scene.clipAudio?.trimStart,
            clipVolume: job.scene.clipAudio?.volume,
            clipFadeIn: job.scene.clipAudio?.fadeIn,
            clipFadeOut: job.scene.clipAudio?.fadeOut,
            sfxPath: hasSfx ? sfxPath : '',
            leadInSec: job.scene.leadInSec ?? VOICE_LEAD_IN,
            durationSec: job.exactDurationSec,
          });
          ffArgs.push(
            ...plan.inputs,
            '-filter_complex',
            plan.filterComplex,
            '-map', '0:v',
            '-map', plan.outLabel,
          );
          ffArgs.push(
            ...buildVideoEncoderArgs(VIDEO_ENCODER, profile, FF_THREADS),
            ...(VIDEO_ENCODER === 'libx264' ? ['-g', String(fps), '-keyint_min', String(fps), '-sc_threshold', '0'] : ['-g', String(fps)]),
            '-pix_fmt', 'yuv420p',
            '-c:a', 'aac',
            '-b:a', '192k',
            '-ar', '48000',
            '-ac', '2',
            '-t', durStr,
            '-movflags', '+faststart',
            tmpMp4Path,
          );
        }

        tellScene('scene', job);
        const spent = { scene: job.scene.id ?? job.scene.key ?? job.idx + 1, engine: is3d, pictures: job.totalFrames, direct, ...(whyPhoto ? { whyPhoto } : {}), checkMs, moveMs: 0, photoMs: 0, encoderMs: 0, photos: 0, totalMs: 0 };
        clock.push(spent);
        const sceneStart = performance.now();
        const timed = async (what, work) => { const from = performance.now(); try { return await work; } finally { spent[what] += performance.now() - from; } };
        const first = BENCH_PICTURES ? Math.max(0, Math.floor((Math.round(job.exactDurationSec * fps) - job.totalFrames) / 2)) : 0;
        if (is3d) {
          await open3d(['ffmpeg', '-v', 'error', ...ffArgs]);
          let checkEnd = 0;
          const changed = await changes3d();
          // Worth its preparation only when the page moves over the picture.
          if (changed.size > 24) {
            const from = performance.now();
            whyPhoto = await goDirect();
            checkEnd = performance.now() - from;
            over = !whyPhoto;
            spent.direct = over;
            if (whyPhoto) spent.whyPhoto = whyPhoto;
            else receivers.set(`/picture/${job.sceneKey}`, (points) => engine3d.over3dRaw(points));
          }
          const before = [];
          spent.openMs = performance.now() - sceneStart;
          spent.checkMs = Math.round(checkEnd);
          if (first && !changed.has(first)) await page3d(first / fps);
          for (let f = first; f < first + job.totalFrames; f++) {
            const t = f / fps;
            if (changed.has(f)) { spent.photos += 1; await timed('photoMs', page3d(t)); }
            if (f === previewFrame) await engine3d.ask({ photo: { t, fichier: path.resolve(job.previewPath) } });
            // The page prepares the next picture while this one is drawn.
            before.push(engine3d.ask({ image: t }));
            if (before.length > 2) await timed('encoderMs', before.shift());
            tellPicture();
            if (LIVE_PICTURE && Date.now() - lastShown >= 1500) {
              lastShown = Date.now();
              const part = `${LIVE_PICTURE}.part.jpg`;
              await engine3d.ask({ montre: path.resolve(part) });
              // Being read right now: the next one will do.
              try { fs.renameSync(part, LIVE_PICTURE); } catch { /* next */ }
            }
          }
          await Promise.all(before);
          receivers.delete(`/picture/${job.sceneKey}`);
          await close3d();
          spent.totalMs = performance.now() - sceneStart;
          renameWhenFree(tmpMp4Path, job.mp4Path);
          recordCompletedScene(job);
          tellScene('scene-prete', job);
          continue;
        }
        const ff = spawn('ffmpeg', ffArgs, { stdio: ['pipe', 'ignore', 'pipe'] });
        lowerPriority(ff.pid);
        let ffErr = '';
        ff.stderr.on('data', (d) => {
          ffErr += d.toString();
        });
        // When FFmpeg stops early, its own words are the reason: not the pipe it closed.
        const ffDone = new Promise((resolve) => ff.on('close', resolve));
        ff.stdin.on('error', () => {});
        const give = async (picture) => {
          if (ff.exitCode === null && ff.stdin.writable && !ff.stdin.write(picture)) await Promise.race([new Promise((r) => ff.stdin.once('drain', r)), ffDone]);
          if (ff.exitCode !== null || !ff.stdin.writable) throw new Error(`FFmpeg stopped during scene ${job.idx + 1} (code ${await ffDone}): ${ffErr.slice(-500)}`);
        };

    const isStaticScene = false; // Keep continuous camera drift / dot-grid alive across long scenes
        const sceneCues = job.scene.cues || job.scene.beats || [];
        const lastCueSec = sceneCues.reduce((m, c) => Math.max(m, Number(c.atSec || 0) + 1.4), 0);
        const staticHoldSec = Math.max(3.8, lastCueSec);
        let lastJpegBuf = null;

        if (direct) receivers.set(`/picture/${job.sceneKey}`, async (picture) => {
          await timed('encoderMs', give(picture));
          tellPicture();
        });
        for (let f = first; f < first + job.totalFrames; f++) {
          const t = f / fps;
          if (isStaticScene && lastJpegBuf && t > staticHoldSec && f !== previewFrame) {
            await give(lastJpegBuf);
            continue;
          }
          if (direct) {
            await timed('photoMs', takeDirect(t));
            if (f === previewFrame || (LIVE_PICTURE && Date.now() - lastShown >= 1500)) {
              const seen = await cdp('Page.captureScreenshot', { format: f === previewFrame ? 'png' : 'jpeg', ...(f === previewFrame ? {} : { quality: 80 }) });
              if (f === previewFrame) fs.writeFileSync(job.previewPath, Buffer.from(seen.data, 'base64'));
              else showPicture(Buffer.from(seen.data, 'base64'));
            }
            continue;
          }
          if (hasVideoEl) {
            await timed('moveMs', waitVideosReady(t));
          } else {
            mustDraw(t, await timed('moveMs', cdp('Runtime.evaluate', { expression: `window.seekTo(${t.toFixed(4)})`, awaitPromise: true })));
          }
          if (f === previewFrame) {
            const { data: pngData } = await cdp('Page.captureScreenshot', { format: 'png' });
            fs.writeFileSync(job.previewPath, Buffer.from(pngData, 'base64'));
          }
          spent.photos += 1;
          const { data } = await timed('photoMs', cdp('Page.captureScreenshot', {
            format: 'jpeg',
            quality: profile.jpegQuality,
            optimizeForSpeed: profile.optimizeForSpeed,
          }));
          const buf = Buffer.from(data, 'base64');
          lastJpegBuf = buf;
          await timed('encoderMs', give(buf));
          tellPicture();
          showPicture(buf);
        }
        if (direct) {
          mustDraw(job.exactDurationSec, await timed('photoMs', cdp('Runtime.evaluate', { expression: 'window.__direct.end()', awaitPromise: true })));
          receivers.delete(`/picture/${job.sceneKey}`);
        }
        ff.stdin.end();
        const code = await timed('encoderMs', ffDone);
        spent.totalMs = performance.now() - sceneStart;
        if (code !== 0) {
          if (fs.existsSync(tmpMp4Path)) fs.unlinkSync(tmpMp4Path);
          throw new Error(`FFmpeg failed for scene ${job.idx + 1}: ${ffErr.slice(-500)}`);
        }
        renameWhenFree(tmpMp4Path, job.mp4Path);
        recordCompletedScene(job);
        tellScene('scene-prete', job);
        // Explicit GPU/WebGL/video/WASM cleanup between scenes to bound memory on 30-60 min docs
        await cdp('Runtime.evaluate', { expression: 'if (typeof window.__mdeDisposeScene === "function") window.__mdeDisposeScene();' }).catch(() => {});
      }
    } finally {
      if (mine) engineBusy = false;
      engine3d?.stop();
      ws.close();
    }
  }

  let localServer = null;
  let localBaseUrl = '';
  const MIME_MAP = {
    '.html': 'text/html; charset=utf-8',
    '.js': 'application/javascript; charset=utf-8',
    '.mjs': 'application/javascript; charset=utf-8',
    '.css': 'text/css; charset=utf-8',
    '.json': 'application/json; charset=utf-8',
    '.wasm': 'application/wasm',
    '.riv': 'application/octet-stream',
    '.svg': 'image/svg+xml',
    '.png': 'image/png',
    '.jpg': 'image/jpeg',
    '.jpeg': 'image/jpeg',
    '.webp': 'image/webp',
    '.mp4': 'video/mp4',
    '.webm': 'video/webm',
    '.mp3': 'audio/mpeg',
    '.wav': 'audio/wav',
  };
  async function startLocalMediaServer() {
    if (localServer) return localBaseUrl;
    const riveDist = path.join(ROOT, 'node_modules', '@rive-app', 'canvas-advanced');
    localServer = http.createServer((req, res) => {
      try {
        const reqUrl = new URL(req.url || '/', 'http://127.0.0.1');
        if (req.method === 'POST') {
          const give = receivers.get(reqUrl.pathname);
          const parts = [];
          req.on('data', (d) => parts.push(d));
          req.on('end', async () => {
            try {
              if (!give) throw new Error('nobody waits for it');
              await give(Buffer.concat(parts));
              res.end();
            } catch (e) { res.writeHead(500); res.end(e.message); }
          });
          return;
        }
        let targetPath = '';
        if (reqUrl.pathname.startsWith('/cache/')) {
          targetPath = path.join(CACHE_DIR, path.basename(decodeURIComponent(reqUrl.pathname.slice(7))));
        } else if (reqUrl.pathname.startsWith('/rive/')) {
          targetPath = path.join(riveDist, path.basename(decodeURIComponent(reqUrl.pathname.slice(6))));
        } else if (reqUrl.pathname === '/media') {
          const p = reqUrl.searchParams.get('path') || '';
          const resolved = path.resolve(p);
          // A film may live outside the engine's folder: its own folder is allowed too.
          // So is the folder where the pictures of its clips are cut: the program keeps it with its own data.
          const inside = [ROOT, path.dirname(path.resolve(SPEC_PATH)), CACHE_DIR, path.resolve(process.env.MDE_CACHE_DIR ?? '.media-cache')].some((dir) => !path.relative(dir, resolved).startsWith('..') && !path.isAbsolute(path.relative(dir, resolved)));
          if (inside && fs.existsSync(resolved)) {
            targetPath = resolved;
          }
        }
        if (!targetPath || !fs.existsSync(targetPath) || fs.statSync(targetPath).isDirectory()) {
          res.writeHead(404);
          res.end('Not Found');
          return;
        }
        const ext = path.extname(targetPath).toLowerCase();
        const st = fs.statSync(targetPath);
        res.setHeader('Access-Control-Allow-Origin', '*');
        res.setHeader('Content-Type', MIME_MAP[ext] || 'application/octet-stream');
        if (ext === '.html' && reqUrl.pathname.startsWith('/cache/')) {
          const rawHtml = fs.readFileSync(targetPath, 'utf8');
          const rewritten = rawHtml.replace(
            /file:\/\/(?:\/(?=[A-Za-z]:\/))?(\/?[^"'\s<>)]+)/g,
            (_m, winPath) => `/media?path=${encodeURIComponent(decodeURIComponent(winPath))}`,
          );
          const buf = Buffer.from(rewritten, 'utf8');
          res.writeHead(200, { 'Content-Length': buf.length });
          res.end(buf);
          return;
        }
        const range = req.headers.range;
        if (range && (ext === '.mp4' || ext === '.webm' || ext === '.wav' || ext === '.mp3')) {
          const parts = range.replace(/bytes=/, '').split('-');
          const start = parseInt(parts[0], 10);
          const end = parts[1] ? parseInt(parts[1], 10) : st.size - 1;
          res.writeHead(206, {
            'Content-Range': `bytes ${start}-${end}/${st.size}`,
            'Accept-Ranges': 'bytes',
            'Content-Length': end - start + 1,
          });
          fs.createReadStream(targetPath, { start, end }).pipe(res);
          return;
        }
        res.writeHead(200, { 'Content-Length': st.size, 'Accept-Ranges': 'bytes' });
        fs.createReadStream(targetPath).pipe(res);
      } catch {
        res.writeHead(500);
        res.end('Server error');
      }
    });
    await new Promise((resolve) => localServer.listen(0, '127.0.0.1', resolve));
    localBaseUrl = `http://127.0.0.1:${localServer.address().port}`;
    return localBaseUrl;
  }

  async function renderSceneWithMs2d(job) {
    const sceneStart = performance.now();
    const tmpMp4Path = `${job.mp4Path}.tmp.mp4`;
    const rawVideoPath = HAS_MASTER_AUDIO ? tmpMp4Path : `${job.mp4Path}.ms2d.mp4`;
    const first = BENCH_PICTURES ? Math.max(0, Math.floor((Math.round(job.exactDurationSec * fps) - job.totalFrames) / 2)) : 0;
    const durStr = job.exactDurationSec.toFixed(4);
    tellScene('scene', job);

    const ms2dArgs = [
      '--stdin',
      '--out', rawVideoPath,
      '--fps', String(fps),
      '--width', String(width),
      '--height', String(height),
    ];
    const proc = spawn(ms2dBin, ms2dArgs, { stdio: ['pipe', 'pipe', 'pipe'] });
    lowerPriority(proc.pid);
    let errBuf = '';
    proc.stderr.on('data', (d) => { errBuf += d.toString(); });
    proc.stdout.resume();
    proc.stdin.on('error', () => {});
    const done = new Promise((resolve, reject) => {
      proc.on('error', reject);
      proc.on('close', resolve);
    });

    try {
      for (let f = first; f < first + job.totalFrames; f++) {
        const t = f / fps;
        const frameSpec = resolveMs2dImagePaths(
          buildMs2dFrameSpec(job.scene, t, { width, height }),
          specDir,
        );
        const line = `${JSON.stringify(frameSpec)}\n`;
        if (proc.exitCode === null && proc.stdin.writable && !proc.stdin.write(line)) {
          await Promise.race([new Promise((r) => proc.stdin.once('drain', r)), done]);
        }
        if (proc.exitCode !== null || !proc.stdin.writable) {
          throw new Error(`ms-2d stopped during scene ${job.idx + 1} (code ${await done}): ${errBuf.slice(-500)}`);
        }
        tellPicture();
      }
      proc.stdin.end();
      const code = await done;
      if (code !== 0 || !fs.existsSync(rawVideoPath) || fs.statSync(rawVideoPath).size === 0) {
        throw new Error(`ms-2d failed for scene ${job.idx + 1} (code ${code}): ${errBuf.slice(-500)}`);
      }

      if (!HAS_MASTER_AUDIO) {
        const sfxFile = job.scene.transition?.sfx || '';
        const sfxPath = sfxFile ? resolveCueSound(sfxFile, { specDir, repoRoot: ROOT, sfxDir: SFX_DIR }) : '';
        const clipSrc =
          job.scene.clipAudio?.src && fs.existsSync(job.scene.clipAudio.src)
            ? job.scene.clipAudio.src
            : '';
        const plan = buildSceneAudioPlan({
          narrationMode: job.scene.narrationMode || 'voiceover',
          voicePath: job.audio.audioPath,
          clipAudioPath: clipSrc,
          clipTrimStart: job.scene.clipAudio?.trimStart,
          clipVolume: job.scene.clipAudio?.volume,
          clipFadeIn: job.scene.clipAudio?.fadeIn,
          clipFadeOut: job.scene.clipAudio?.fadeOut,
          sfxPath: sfxPath || '',
          leadInSec: job.scene.leadInSec ?? VOICE_LEAD_IN,
          durationSec: job.exactDurationSec,
        });
        const muxArgs = [
          '-y', '-threads', FF_THREADS,
          '-i', rawVideoPath,
          ...plan.inputs,
          '-filter_complex', plan.filterComplex,
          '-map', '0:v:0',
          '-map', plan.outLabel,
          '-c:v', 'copy',
          '-c:a', 'aac', '-b:a', '192k', '-ar', '48000', '-ac', '2',
          '-t', durStr,
          '-movflags', '+faststart',
          tmpMp4Path,
        ];
        const muxRes = spawnSync('ffmpeg', muxArgs, { encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 });
        if (muxRes.status !== 0 || !fs.existsSync(tmpMp4Path) || fs.statSync(tmpMp4Path).size === 0) {
          throw new Error(`FFmpeg audio mux failed for ms-2d scene ${job.idx + 1}: ${(muxRes.stderr || '').slice(-500)}`);
        }
      }

      renameWhenFree(tmpMp4Path, job.mp4Path);
      recordCompletedScene(job);

      // Render a single preview PNG with ms-2d so previews stay complete with zero Chromium.
      const previewTime = Math.min(job.exactDurationSec - 0.35, job.exactDurationSec * 0.72);
      const previewSpecPath = path.join(CACHE_DIR, `ms2d-preview-${job.sceneKey}.json`);
      try {
        const previewSpec = resolveMs2dImagePaths(
          buildMs2dFrameSpec(job.scene, Math.max(0, previewTime), { width, height }),
          specDir,
        );
        fs.writeFileSync(previewSpecPath, JSON.stringify(previewSpec), 'utf8');
        spawnSync(ms2dBin, [
          '--scene', previewSpecPath,
          '--out', job.previewPath,
          '--t', String(Math.max(0, previewTime)),
          '--width', String(width),
          '--height', String(height),
        ], { encoding: 'utf8' });
      } finally {
        fs.rmSync(previewSpecPath, { force: true });
      }

      clock.push({
        scene: job.scene.id ?? job.scene.key ?? job.idx + 1,
        engine: false,
        fastPath: 'ms-2d',
        pictures: job.totalFrames,
        direct: true,
        checkMs: 0,
        moveMs: 0,
        photoMs: 0,
        encoderMs: 0,
        photos: 0,
        totalMs: performance.now() - sceneStart,
      });
      tellScene('scene-prete', job);
    } catch (e) {
      fs.rmSync(tmpMp4Path, { force: true });
      throw e;
    } finally {
      if (!HAS_MASTER_AUDIO) fs.rmSync(rawVideoPath, { force: true });
    }
  }

  let workerCount = 0;
  let ms2dSceneCount = 0;
  if (uncached.length > 0) {
    const ms2dQueue = uncached.filter((j) => usesMs2d(j.scene));
    const browserQueue = uncached.filter((j) => !usesMs2d(j.scene));
    ms2dSceneCount = ms2dQueue.length;
    for (const job of ms2dQueue) {
      await renderSceneWithMs2d(job);
    }
    if (browserQueue.length > 0) {
      await startLocalMediaServer();
      let browser;
      try {
        const queue = [...browserQueue];
        // One scene of the 3D engine at a time, and scenes of the page beside it.
        workerCount = Math.min(CONCURRENCY, browserQueue.filter((j) => !usesEngine(j)).length + (browserQueue.some(usesEngine) ? 1 : 0));
        browser = await openBrowser();
        await Promise.all(Array.from({ length: workerCount }, () => runWorker(browser, queue)));
      } finally {
        browser?.close();
        if (localServer) {
          await new Promise((resolve) => localServer.close(() => resolve()));
          localServer = null;
        }
      }
    }
  }

  phaseMarks.push(performance.now());
  for (const c of clock) for (const k of Object.keys(c)) if (k.endsWith('Ms')) c[k] = Math.round(c[k]);
  if (BENCH_PICTURES) {
    console.log(JSON.stringify({ ok: true, captureSec: Number(((phaseMarks.at(-1) - phaseMarks.at(-2)) / 1000).toFixed(2)), workers: workerCount, videoEncoder: VIDEO_ENCODER, clock, files: sceneJobs.map((j) => ({ scene: j.scene.id ?? j.scene.key, file: j.mp4Path })) }));
    return;
  }
  if (!PREVIEW_ONLY) process.stderr.write('etape montage\n');

  if (PREVIEW_ONLY) {
    // One light picture to look at, in reading order: each full one costs an AI as much as this sheet.
    shotsTaken.sort((a, b) => a.idx - b.idx || a.t - b.t);
    const sheet = path.join(PREVIEW_DIR, 'planche.jpg');
    const columns = Math.min(shotsTaken.length > 9 ? 4 : 3, shotsTaken.length);
    // Many pictures are for the movement, few for the detail: the sheet keeps about the same weight.
    const wide = shotsTaken.length > 6 ? 400 : 512;
    const named = shotsTaken.every((s) => s.label);
    const inputs = shotsTaken.flatMap((s) => ['-i', s.file, ...(named ? ['-i', s.label] : [])]);
    const cells = named ? `${shotsTaken.map((_, i) => `[${2 * i + 1}:v][${2 * i}:v]vstack[c${i}]`).join(';')};${shotsTaken.map((_, i) => `[c${i}]`).join('')}` : shotsTaken.map((_, i) => `[${i}:v]`).join('');
    const made = shotsTaken.length > 0 && spawnSync('ffmpeg', ['-v', 'error', '-y', ...inputs, '-filter_complex',
      `${cells}concat=n=${shotsTaken.length}:v=1,scale=${format === '9:16' ? 340 : wide}:-2,tile=${columns}x${Math.ceil(shotsTaken.length / columns)}:padding=6[v]`,
      '-map', '[v]', '-frames:v', '1', '-q:v', '3', sheet], { encoding: 'utf8' }).status === 0;
    for (const s of shotsTaken) if (s.label) fs.rmSync(s.label, { force: true });
    console.log(
      JSON.stringify({
        ok: true,
        previewOnly: true,
        profile: PROFILE_NAME,
        format,
        theme,
        voice,
        sceneCount: sceneJobs.length,
        concurrency: CONCURRENCY,
        ffmpegThreads: Number(FF_THREADS),
        ...(made ? { sheet, columns } : {}),
        shots: shotsTaken.map(({ scene, t, file }) => ({ scene, t: Number(t.toFixed(2)), file })),
        warnings: previewWarnings,
      }),
    );
    return;
  }

  // 5. Merge scenes with Transitions v2 (surgical segment-only xfade when possible, fallback batch xfade)
  const XFADE_MAP = {
    // A soft cross-fade. The one FFmpeg calls « dissolve » scatters points at random: it looks like a fault.
    dissolve: 'fade',
    fadeblack: 'fadeblack',
    smoothleft: 'smoothleft',
    smoothright: 'smoothright',
    wipeleft: 'wipeleft',
    circleopen: 'circleopen',
    zoomin: 'zoomin',
    'whip-pan-left': 'slideleft',
    'whip-pan-right': 'slideright',
    'zoom-punch': 'zoomin',
    'split-curtain': 'horzopen',
    'glitch-cut': 'pixelize',
    'luma-matte': 'radial',
  };

  function trySurgicalTransitionMerge(jobs, outPath) {
    if (jobs.length <= 1) {
      if (jobs.length === 1) fs.copyFileSync(jobs[0].mp4Path, outPath);
      return true;
    }
    const trList = jobs.slice(1).map((j) => {
      const tr = j.scene.transition || spec.direction?.defaultTransition || { type: 'dissolve', duration: 0.4 };
      return {
        name: XFADE_MAP[tr.type] || 'fade',
        dur: transitionSec(tr),
      };
    });
    // Ensure every scene is long enough to safely slice bodies + overlap windows
    for (let i = 0; i < jobs.length; i++) {
      const needIn = i > 0 ? trList[i - 1].dur : 0;
      const needOut = i < jobs.length - 1 ? trList[i].dur : 0;
      if (jobs[i].exactDurationSec < needIn + needOut + 1.0) return false;
    }

    const parts = [];
    const tmpFiles = [];
    const tag = sha256(jobs.map((j) => j.sceneKey).join('|'));

    try {
      for (let i = 0; i < jobs.length; i++) {
        const job = jobs[i];
        const inCut = i > 0 ? trList[i - 1].dur : 0;
        const outCut = i < jobs.length - 1 ? trList[i].dur : 0;
        const bodyDur = job.exactDurationSec - inCut - outCut;

        // 1) Lossless stream-copy of the middle body (zero re-encoding!)
        const bodyPath = path.join(CACHE_DIR, `surg-body-${tag}-${i}.mp4`);
        const bodyRes = spawnSync(
          'ffmpeg',
          [
            '-y', '-threads', FF_THREADS,
            '-ss', inCut.toFixed(4),
            '-i', job.mp4Path,
            '-t', bodyDur.toFixed(4),
            '-c', 'copy',
            '-avoid_negative_ts', 'make_zero',
            bodyPath,
          ],
          { encoding: 'utf8' },
        );
        if (bodyRes.status !== 0) return false;
        parts.push(bodyPath);
        tmpFiles.push(bodyPath);

        // 2) Surgical re-encode ONLY of the tiny 2*trDur overlap window around the cut
        if (outCut > 0) {
          const nextJob = jobs[i + 1];
          const tr = trList[i];
          const tailStart = Math.max(0, job.exactDurationSec - tr.dur);
          const trPath = path.join(CACHE_DIR, `surg-tr-${tag}-${i}.mp4`);
          const trRes = spawnSync(
            'ffmpeg',
            [
              '-y', '-threads', FF_THREADS,
              '-ss', tailStart.toFixed(4), '-t', tr.dur.toFixed(4), '-i', job.mp4Path,
              '-ss', '0', '-t', tr.dur.toFixed(4), '-i', nextJob.mp4Path,
              '-filter_complex',
              `[0:v]settb=AVTB,fps=${fps}[v0];[1:v]settb=AVTB,fps=${fps}[v1];` +
                `[v0][v1]xfade=transition=${tr.name}:duration=${tr.dur.toFixed(2)}:offset=0[vout];` +
                `[0:a]aresample=async=1:first_pts=0[a0];[1:a]aresample=async=1:first_pts=0[a1];` +
                `[a0][a1]acrossfade=d=${tr.dur.toFixed(2)}:c1=tri:c2=tri[aout]`,
              '-map', '[vout]', '-map', '[aout]',
              '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-preset', profile.preset, '-crf', profile.crf,
              '-threads', FF_THREADS,
              '-c:a', 'aac', '-b:a', '192k', '-ar', '48000', '-ac', '2',
              trPath,
            ],
            { encoding: 'utf8' },
          );
          if (trRes.status !== 0) return false;
          parts.push(trPath);
          tmpFiles.push(trPath);
        }
      }

      const listPath = path.join(CACHE_DIR, `surg-list-${tag}.txt`);
      fs.writeFileSync(
        listPath,
        parts.map((p) => `file '${p.replace(/\\/g, '/').replace(/'/g, "'\\''")}'`).join('\n'),
        'utf8',
      );
      tmpFiles.push(listPath);
      const cat = spawnSync(
        'ffmpeg',
        ['-y', '-threads', FF_THREADS, '-f', 'concat', '-safe', '0', '-i', listPath, '-c', 'copy', '-movflags', '+faststart', outPath],
        { encoding: 'utf8' },
      );
      return cat.status === 0;
    } finally {
      for (const f of tmpFiles) {
        try {
          if (fs.existsSync(f)) fs.unlinkSync(f);
        } catch {
          // ignore
        }
      }
    }
  }

  function concatCopyBatch(batchJobs, outBatchPath, label) {
    const listPath = path.join(CACHE_DIR, `concat-batch-${sha256(batchJobs.map(joinKey).join('|'))}.txt`);
    fs.writeFileSync(
      listPath,
      batchJobs.map((j) => `file '${j.mp4Path.replace(/\\/g, '/').replace(/'/g, "'\\''")}'`).join('\n'),
      'utf8',
    );
    try {
      runFfmpegAtomic(
        ['-y', '-threads', FF_THREADS, '-f', 'concat', '-safe', '0', '-i', listPath, '-c', 'copy', '-movflags', '+faststart'],
        outBatchPath,
        `${label} (copy)`,
      );
    } finally {
      fs.rmSync(listPath, { force: true });
    }
  }

  function mergeBatchWithXfade(batchJobs, outBatchPath) {
    if (batchJobs.length === 1) {
      fs.copyFileSync(batchJobs[0].mp4Path, outBatchPath);
      return;
    }
    const { filterComplex, exactBatchDur, allCuts } = buildXfadeBatchFilter({
      jobs: batchJobs,
      fps,
      xfadeMap: XFADE_MAP,
      defaultTransition: spec.direction?.defaultTransition || { type: 'dissolve', duration: 0.4 },
      hasAudio: true,
    });
    if (allCuts) {
      concatCopyBatch(batchJobs, outBatchPath, 'scene batch concat');
      return;
    }
    const args = ['-y', '-threads', FF_THREADS];
    for (const j of batchJobs) {
      args.push('-i', j.mp4Path);
    }
    args.push(
      '-filter_complex', filterComplex,
      '-map', '[vout]',
      '-map', '[aexact]',
      ...buildVideoEncoderArgs(VIDEO_ENCODER, profile, FF_THREADS),
      ...(VIDEO_ENCODER === 'libx264' ? ['-g', String(fps), '-keyint_min', String(fps), '-sc_threshold', '0'] : ['-g', String(fps)]),
      '-pix_fmt', 'yuv420p',
      '-c:a', 'aac',
      '-b:a', '192k',
      '-ar', '48000',
      '-ac', '2',
      '-t', exactBatchDur,
      '-movflags', '+faststart',
    );
    runFfmpegAtomic(args, outBatchPath, 'scene batch merge');
  }

  const pinnedBatchStems = [];
  const cachedFilmMp4 = path.join(CACHE_DIR, `film-${filmKey}.mp4`);
  const useWholeFilmCache =
    uncached.length === 0
    && !process.argv.includes('--no-cache')
    && fs.existsSync(cachedFilmMp4)
    && fs.statSync(cachedFilmMp4).size > 0;
  let wholeFilmCacheHit = false;
  let creditsFile = null;

  if (useWholeFilmCache) {
    fs.copyFileSync(cachedFilmMp4, OUT_MP4);
    creditsFile = writeCredits(OUT_MP4, credits);
    wholeFilmCacheHit = true;
  } else {
  if (HAS_MASTER_AUDIO) {
    // Master-audio-track mode: smooth spatial xfade transitions in batches + untouched master audio (+ subtle SFX)
    const CAM_TO_XFADE = {
      'pan-up': 'smoothup',
      'pan-down': 'smoothdown',
      'pan-left': 'smoothleft',
      'pan-right': 'smoothright',
      'zoom-in': 'fade',
      'zoom-out': 'fade',
    };
    function mergeVideoBatchWithXfade(batchJobs, outBatchPath) {
      if (batchJobs.length === 1) {
        fs.copyFileSync(batchJobs[0].mp4Path, outBatchPath);
        return;
      }
      const { filterComplex, allCuts } = buildXfadeBatchFilter({
        jobs: batchJobs,
        fps,
        xfadeMap: XFADE_MAP,
        camToXfade: CAM_TO_XFADE,
        hasAudio: false,
      });
      if (allCuts) {
        concatCopyBatch(batchJobs, outBatchPath, 'video batch concat');
        return;
      }
      const args = ['-y', '-threads', FF_THREADS];
      for (const j of batchJobs) args.push('-i', j.mp4Path);
      args.push(
        '-filter_complex', filterComplex,
        '-map', '[vout]',
        '-an',
        ...buildVideoEncoderArgs(VIDEO_ENCODER, profile, FF_THREADS),
        ...(VIDEO_ENCODER === 'libx264' ? ['-g', String(fps), '-keyint_min', String(fps), '-sc_threshold', '0'] : ['-g', String(fps)]),
        '-pix_fmt', 'yuv420p',
        '-movflags', '+faststart',
      );
      runFfmpegAtomic(args, outBatchPath, 'video batch merge');
    }

    const vBatches = [];
    const V_BATCH_SIZE = 16;
    for (let i = 0; i < sceneJobs.length; ) {
      let end = Math.min(sceneJobs.length, i + V_BATCH_SIZE);
      if (end < sceneJobs.length) {
        // Prefer snapping batch split to an explicit cut transition to avoid breaking motivated transitions
        for (let k = end; k > i + 4; k--) {
          if (sceneJobs[k].scene.transition?.type === 'cut') {
            end = k;
            break;
          }
        }
      }
      const slice = sceneJobs.slice(i, end);
      i = end;
      const bHash = sha256(`vx8|${PROFILE_NAME}|${VIDEO_ENCODER}|${slice.map(joinKey).join('|')}`);
      const bOut = path.join(CACHE_DIR, `vbatch-${bHash}.mp4`);
      if (!fs.existsSync(bOut) || fs.statSync(bOut).size < 4096) {
        mergeVideoBatchWithXfade(slice, bOut);
      }
      vBatches.push(bOut);
      pinnedBatchStems.push(`vbatch-${bHash}`);
    }

    const masterList = path.join(CACHE_DIR, `concat-master-${sha256(OUT_MP4)}.txt`);
    fs.writeFileSync(
      masterList,
      vBatches.map((p) => `file '${p.replace(/\\/g, '/').replace(/'/g, "'\\''")}'`).join('\n'),
      'utf8',
    );

    const masterTimings = [];
    let mtCursor = 0;
    for (const j of sceneJobs) {
      masterTimings.push({ id: j.scene.id, startSec: mtCursor, durationSec: j.exactDurationSec });
      mtCursor += j.exactDurationSec;
    }
    const existingSoundbeds = (spec.direction?.soundbeds || []).filter((sb) => sb.src && fs.existsSync(sb.src));
    // A sound plays where the film names it, never by itself: a layout or a camera move adds none.
    const sfxEvents = collectSceneSfxEvents(
      sceneJobs.map((j) => j.scene),
      sceneJobs.map((j) => j.exactDurationSec),
      { includeAuto: false, starts: sceneJobs.map((_, i) => sceneJobs.slice(0, i).reduce((a, j) => a + (j.nominalFrames ?? j.totalFrames) / fps, 0)), words: transcriptWords(rawSpec.imports?.data, specDir), bpm: spec.direction?.bpm ?? null, problems: soundProblems },
    ).map((ev) => ({
      ...ev,
      file: resolveCueSound(ev.sfx, { specDir, repoRoot: ROOT, sfxDir: SFX_DIR }),
    }));
    const missingSfx = sfxEvents.find((ev) => !ev.file);
    if (missingSfx) throw new Error(`Unknown sound "${missingSfx.sfx}".`);

    const wfPlan = buildWholeFilmAudioMixPlan({
      mainAudioInputIdx: 1,
      padMain: Boolean(spec.direction?.soundtrack),
      musicPath: BEAT_PATH && fs.existsSync(BEAT_PATH) ? BEAT_PATH : '',
      musicVolume: BEAT_VOL,
      soundbeds: existingSoundbeds,
      sceneTimings: masterTimings,
      sfxEvents,
      nextInputIdx: 2,
    });

    if (wfPlan) {
      const fcPath = path.join(CACHE_DIR, `sfx-fc-${sha256(OUT_MP4)}.txt`);
      fs.writeFileSync(fcPath, wfPlan.filterComplex, 'utf8');
      const mixRes = spawnSync(
        'ffmpeg',
        [
          '-y',
          '-threads', FF_THREADS,
          '-f', 'concat', '-safe', '0', '-i', masterList,
          '-i', AUDIO_TRACK,
          ...wfPlan.inputs,
          ...(wfPlan.filterComplex.length < 24_000 ? ['-filter_complex', wfPlan.filterComplex] : ['-/filter_complex', fcPath]),
          '-map', '0:v:0',
          '-map', '[aout]',
          '-c:v', 'copy',
          '-c:a', 'aac',
          '-b:a', '192k',
          '-ar', '48000',
          '-ac', '2',
          '-shortest',
          '-movflags', '+faststart',
          OUT_MP4,
        ],
        { encoding: 'utf8' },
      );
      if (mixRes.status !== 0) {
        throw new Error(`FFmpeg master-audio mix failed: ${(mixRes.stderr || mixRes.error?.message || '').slice(-600)}`);
      }
    } else {
      const res = spawnSync(
        'ffmpeg',
        [
          '-y',
          '-threads', FF_THREADS,
          '-f', 'concat',
          '-safe', '0',
          '-i', masterList,
          '-i', AUDIO_TRACK,
          '-map', '0:v:0',
          '-map', '1:a:0',
          '-c:v', 'copy',
          // A soundtrack shorter than the film ends in silence: it never cuts the pictures.
          ...(spec.direction?.soundtrack ? ['-af', 'apad'] : []),
          '-c:a', 'aac',
          '-b:a', '192k',
          '-ar', '48000',
          '-ac', '2',
          '-shortest',
          '-movflags', '+faststart',
          OUT_MP4,
        ],
        { encoding: 'utf8' },
      );
      if (res.status !== 0) {
        throw new Error(`FFmpeg master-audio mux failed: ${res.stderr?.slice(-600)}`);
      }
    }
  } else {
    const defaultTr = spec.direction?.defaultTransition || { type: 'dissolve', duration: 0.4 };
    const concatGroups = planConcatGroups(
      sceneJobs,
      sceneJobs.map((j, i) => (i === 0 ? null : (j.scene?.transition || defaultTr))),
    );
    const batchPaths = [];
    const BATCH_SIZE = 4;
    for (const group of concatGroups) {
      if (group.mode === 'copy') {
        if (group.jobs.length === 1) {
          batchPaths.push(group.jobs[0].mp4Path);
        } else {
          const batchHash = sha256(`cutv1|${PROFILE_NAME}|${VIDEO_ENCODER}|${group.jobs.map(joinKey).join('|')}`);
          const batchOut = path.join(CACHE_DIR, `batch-${batchHash}.mp4`);
          if (!fs.existsSync(batchOut) || fs.statSync(batchOut).size < 4096) {
            concatCopyBatch(group.jobs, batchOut, 'cut group concat');
          }
          batchPaths.push(batchOut);
          pinnedBatchStems.push(`batch-${batchHash}`);
        }
        continue;
      }
      for (let i = 0; i < group.jobs.length; i += BATCH_SIZE) {
        const slice = group.jobs.slice(i, i + BATCH_SIZE);
        const batchHash = sha256(`v6|${PROFILE_NAME}|${VIDEO_ENCODER}|${slice.map(joinKey).join('|')}`);
        const batchOut = path.join(CACHE_DIR, `batch-${batchHash}.mp4`);
        if (!fs.existsSync(batchOut) || fs.statSync(batchOut).size < 4096) {
          mergeBatchWithXfade(slice, batchOut);
        }
        batchPaths.push(batchOut);
        pinnedBatchStems.push(`batch-${batchHash}`);
      }
    }

    const concatListPath = path.join(CACHE_DIR, `concat-${sha256(OUT_MP4)}.txt`);
    fs.writeFileSync(
      concatListPath,
      batchPaths.map((p) => `file '${p.replace(/\\/g, '/').replace(/'/g, "'\\''")}'`).join('\n'),
      'utf8',
    );

    const existingSoundbeds = (spec.direction?.soundbeds || []).filter((sb) => sb.src && fs.existsSync(sb.src));
    const sceneStarts = xfadeStarts(sceneJobs.map((j) => ({ durationSec: j.exactDurationSec, transition: j.scene.transition || spec.direction?.defaultTransition || { type: 'dissolve', duration: 0.4 } })));
    const soundbedTimings = sceneJobs.map((j, i) => ({ id: j.scene.id, startSec: sceneStarts[i] ?? 0, durationSec: j.exactDurationSec }));
    const cueSfxEvents = collectSceneSfxEvents(
      sceneJobs.map((j) => j.scene),
      sceneJobs.map((j) => j.exactDurationSec),
      { includeAuto: false, starts: sceneStarts, words: sceneJobs.flatMap((j, i) => (j.audio.timing.words || []).map((w) => ({ w: w.text, start: sceneStarts[i] + w.startSec }))), bpm: spec.direction?.bpm ?? null, problems: soundProblems },
    ).map((ev) => ({
      ...ev,
      file: resolveCueSound(ev.sfx, { specDir, repoRoot: ROOT, sfxDir: SFX_DIR }),
    })).filter((ev) => Boolean(ev.file));

    const wfPlan = buildWholeFilmAudioMixPlan({
      mainAudioInputIdx: 0,
      padMain: false,
      musicPath: BEAT_PATH && fs.existsSync(BEAT_PATH) ? BEAT_PATH : '',
      musicVolume: BEAT_VOL,
      soundbeds: existingSoundbeds,
      sceneTimings: soundbedTimings,
      sfxEvents: cueSfxEvents,
      nextInputIdx: 1,
    });

    if (wfPlan) {
      const fcPath = path.join(CACHE_DIR, `wf-fc-${sha256(OUT_MP4)}.txt`);
      fs.writeFileSync(fcPath, wfPlan.filterComplex, 'utf8');
      const res = spawnSync(
        'ffmpeg',
        [
          '-y',
          '-threads', FF_THREADS,
          '-f', 'concat',
          '-safe', '0',
          '-i', concatListPath,
          ...wfPlan.inputs,
          ...(wfPlan.filterComplex.length < 24_000 ? ['-filter_complex', wfPlan.filterComplex] : ['-/filter_complex', fcPath]),
          '-map', '0:v',
          '-map', '[aout]',
          '-c:v', 'copy',
          '-c:a', 'aac',
          '-b:a', '192k',
          '-ar', '48000',
          '-ac', '2',
          '-movflags', '+faststart',
          OUT_MP4,
        ],
        { encoding: 'utf8' },
      );
      if (res.status !== 0) {
        throw new Error(`FFmpeg final concat+audio-mix failed: ${res.stderr?.slice(-600)}`);
      }
    } else {
      const rawConcatPath = path.join(CACHE_DIR, `concat-raw-${sha256(OUT_MP4)}.mp4`);
      const catRes = spawnSync(
        'ffmpeg',
        ['-y', '-threads', FF_THREADS, '-f', 'concat', '-safe', '0', '-i', concatListPath, '-c', 'copy', rawConcatPath],
        { encoding: 'utf8' },
      );
      if (catRes.status !== 0) {
        throw new Error(`FFmpeg final concat failed: ${catRes.stderr?.slice(-600)}`);
      }
      const vDurNum = probeDurationSec(rawConcatPath);
      const vDur = vDurNum.toFixed(4);
      const tailAf = `aresample=async=1:first_pts=0,apad=whole_dur=${vDur},atrim=0:${vDur},${buildLoudnessFilter({ durationSec: vDurNum, fadeOutSec: globalFadeOutSec })}`;
      const res = spawnSync(
        'ffmpeg',
        [
          '-y', '-threads', FF_THREADS,
          '-i', rawConcatPath,
          '-c:v', 'copy',
          '-af', tailAf,
          '-c:a', 'aac', '-b:a', '192k', '-ar', '48000', '-ac', '2',
          '-t', vDur,
          '-movflags', '+faststart',
          OUT_MP4,
        ],
        { encoding: 'utf8' },
      );
      try {
        if (fs.existsSync(rawConcatPath)) fs.unlinkSync(rawConcatPath);
      } catch {
        // ignore cleanup error
      }
      if (res.status !== 0) {
        throw new Error(`FFmpeg final audio-tail align failed: ${res.stderr?.slice(-600)}`);
      }
    }
  }

  // Whole-film loudness mastering pass (target direction.loudness, else the one of its genre, else -16 LUFS; true peak -1.5 dBTP + global fade-out)
  applyFinalLoudnessMastering(OUT_MP4, targetLoudness, FF_THREADS, globalFadeOutSec);
  // A CC BY sound, or one made by an AI, is credited: in the description of the video and in <video>.credits.txt.
  creditsFile = writeCredits(OUT_MP4, credits);
  if (credits.length) {
    const tagged = `${OUT_MP4}.credits.mp4`;
    const tag = spawnSync('ffmpeg', ['-y', '-v', 'error', '-i', OUT_MP4, '-map', '0', '-c', 'copy', '-metadata', `comment=Sons : ${credits.join(' ; ')}`, '-metadata', `description=Sons : ${credits.join(' ; ')}`, '-movflags', '+faststart', tagged], { encoding: 'utf8' });
    if (tag.status === 0) fs.renameSync(tagged, OUT_MP4);
    else fs.rmSync(tagged, { force: true });
  }
  if (!process.argv.includes('--no-cache') && fs.existsSync(OUT_MP4) && fs.statSync(OUT_MP4).size > 0) {
    try {
      const tmpCache = `${cachedFilmMp4}.tmp`;
      fs.copyFileSync(OUT_MP4, tmpCache);
      renameWhenFree(tmpCache, cachedFilmMp4);
    } catch {
      // Cache write failure is non-fatal.
    }
  }
  } // end !useWholeFilmCache
  for (const p of soundProblems) console.warn(`[son] ${p}`);

  // Prune only once the film exists: an interrupted render keeps every finished scene.
  if (!PREVIEW_ONLY && fs.existsSync(OUT_MP4) && fs.statSync(OUT_MP4).size > 0) {
    clearRenderCheckpoint(CACHE_DIR, filmKey);
  }
  const pinnedStems = new Set([
    ...sceneJobs.flatMap((j) => [`scene-${j.sceneKey}`, `tts-${j.audio.audioHash}`]),
    ...pinnedBatchStems,
    `film-${filmKey}`,
  ]);
  pruneCacheLru(CACHE_DIR, EFFECTIVE_CACHE_MB, pinnedStems);

  phaseMarks.push(performance.now());
  const phaseSec = (i) => Number(((phaseMarks[i + 1] - phaseMarks[i]) / 1000).toFixed(2));
  const totalDurationSec = Number(probeDurationSec(OUT_MP4).toFixed(2));
  console.log(
    JSON.stringify({
      ok: true,
      outPath: OUT_MP4,
      profile: PROFILE_NAME,
      format,
      theme,
      voice,
      syncMode,
      totalDurationSec,
      sceneCount: sceneJobs.length,
      cacheHits,
      wholeFilmCacheHit,
      renderedScenes: uncached.length,
      ms2dScenes: ms2dSceneCount,
      phases: { prepareSec: phaseSec(0), captureSec: phaseSec(1), chromeBootSec: Number(captureDetail.chromeBootSec.toFixed(2)), pageReadySec: Number(captureDetail.pageReadySec.toFixed(2)), assembleSec: phaseSec(2) },
      concurrency: CONCURRENCY,
      workers: workerCount,
      clock,
      ffmpegThreads: Number(FF_THREADS),
      videoEncoder: VIDEO_ENCODER,
      gpuTier: GPU_TIER,
      previews: sceneJobs.map((j) => j.previewPath),
    }),
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch((err) => {
    console.error(err?.message || err);
    process.exit(1);
  });
}
