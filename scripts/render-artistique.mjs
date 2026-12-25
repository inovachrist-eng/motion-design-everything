#!/usr/bin/env node
/**
 * Motion Studio V4 Parallel Chunked Renderer for @motion-studio/artistique & `.mde.json`.
 * - Resolves `.mde.json` Dependency Injection (`imports.web` via Playwright, `imports.assets`, `imports.data`).
 * - Compiles real Tailwind CSS v4 once per render (100% offline, deterministic).
 * - Synthesizes human neural voiceover per scene (msedge-tts + EBU R128 loudnorm -16 LUFS).
 * - Parallel Chrome CDP workers (`--concurrency 3`) piping JPEG q=92 frames (3-4x faster than raw PNG)
 *   into SHA-256 content-addressed scene MP4s -> constant RAM for 12-min to 1h+ documentaries.
 * - Assembles scenes with FFmpeg `xfade` + `acrossfade` transitions (chunked in batches of 8 for low RAM).
 */
import crypto from 'node:crypto';
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { compile as compileTailwind } from 'tailwindcss';
import { compileSceneHtml, getDimensions } from '../packages/artistique/src/compiler.ts';
import { resolveMdeProject } from '../packages/artistique/src/resolver.ts';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

const SPEC_PATH = arg('spec');
const OUT_MP4 = arg('out');
const CACHE_DIR = arg('cache-dir', path.join(ROOT, '.artistique-cache'));
const PREVIEW_DIR = arg('preview-dir', path.join(path.dirname(OUT_MP4 || '.'), 'preview'));
const BEAT_PATH_ARG = arg('beat', '');
const CHROME = arg('chrome', process.env.CHROME_PATH || 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe');
const BASE_PORT = Number(arg('port', '9231'));
const CONCURRENCY = Math.max(1, Math.min(4, Number(arg('concurrency', '3'))));
const SFX_DIR = path.join(ROOT, '.agents', 'skills', 'media-use', 'audio', 'assets', 'sfx');
const GSAP_PATH = path.join(ROOT, 'node_modules', 'gsap', 'dist', 'gsap.min.js');

if (!SPEC_PATH || !OUT_MP4) {
  console.error('Usage: node --experimental-strip-types scripts/render-artistique.mjs --spec <spec.mde.json> --out <video.mp4>');
  process.exit(2);
}

fs.mkdirSync(CACHE_DIR, { recursive: true });
fs.mkdirSync(PREVIEW_DIR, { recursive: true });
fs.mkdirSync(path.dirname(OUT_MP4), { recursive: true });

const rawSpec = JSON.parse(fs.readFileSync(SPEC_PATH, 'utf8'));
const { spec } = resolveMdeProject(rawSpec, {
  baseDir: path.dirname(path.resolve(SPEC_PATH)),
  repoRoot: ROOT,
});

const format = spec.format || '16:9';
const theme = spec.theme || 'light-editorial';
const fps = Number(spec.fps || 30);
const voiceObj = typeof spec.voice === 'string' ? { id: spec.voice } : spec.voice || {};
const voice = voiceObj.id || voiceObj.voice || 'fr-FR-HenriNeural';
const voiceRate = spec.voiceRate || voiceObj.rate || '+4%';
const filmGrain = spec.direction?.filmGrain ?? 0.035;
const BEAT_PATH = BEAT_PATH_ARG || spec.music?.path || '';
const BEAT_VOL = spec.music?.volume ?? 0.09;
const { width, height } = getDimensions(format);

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

function synthesizeSceneAudio(text, sceneId) {
  const audioHash = sha256(`${text}|${voice}|${voiceRate}`);
  const audioPath = path.join(CACHE_DIR, `tts-${audioHash}.mp3`);
  if (!fs.existsSync(audioPath) || fs.statSync(audioPath).size < 512) {
    const res = spawnSync(
      process.execPath,
      [
        path.join(ROOT, 'scripts', 'tts-local.mjs'),
        '--text',
        text,
        '--voice',
        voice,
        '--rate',
        voiceRate,
        '--out',
        audioPath,
      ],
      { encoding: 'utf8', timeout: 60_000 },
    );
    if (res.status !== 0 || !fs.existsSync(audioPath)) {
      throw new Error(`TTS failed for scene ${sceneId}: ${res.stderr || res.stdout}`);
    }
  }
  return { audioPath, audioHash, durationSec: probeDurationSec(audioPath) };
}

async function buildTailwindCss(htmlSamples) {
  const candidates = new Set();
  for (const html of htmlSamples) {
    for (const m of html.matchAll(/class="([^"]+)"/g)) {
      for (const cls of m[1].split(/\s+/)) {
        if (cls) candidates.add(cls);
      }
    }
  }
  const compiled = await compileTailwind('@import "tailwindcss";', {
    async loadStylesheet(id, base) {
      if (id === 'tailwindcss') {
        const p = path.join(ROOT, 'node_modules', 'tailwindcss', 'index.css');
        return { path: p, base: path.dirname(p), content: fs.readFileSync(p, 'utf8') };
      }
      const p = path.resolve(base, id);
      return { path: p, base: path.dirname(p), content: fs.readFileSync(p, 'utf8') };
    },
  });
  return compiled.build([...candidates]);
}

// 1. Synthesize per-scene audio & compute exact scene durations
const prepared = spec.scenes.map((scene, idx) => {
  const audio = synthesizeSceneAudio(scene.voiceover, scene.id || `s${idx + 1}`);
  const minDur = Number(scene.minDuration || 4);
  const durationSec = Math.max(minDur, Math.ceil((audio.durationSec + 0.9) * 10) / 10);
  return { scene, idx, audio, durationSec };
});

// 2. Compile Tailwind CSS v4 once across all scenes
const draftHtmls = prepared.map(({ scene, idx, durationSec }) =>
  compileSceneHtml(scene, {
    theme,
    format,
    durationSec,
    sceneIndex: idx,
    totalScenes: prepared.length,
    tailwindCss: '',
    gsapPath: pathToFileURL(GSAP_PATH).href,
    filmGrain,
  }),
);
const tailwindCss = await buildTailwindCss(draftHtmls);

// 3. Final scene HTML + SHA-256 cache key
const sceneJobs = prepared.map(({ scene, idx, audio, durationSec }) => {
  const html = compileSceneHtml(scene, {
    theme,
    format,
    durationSec,
    sceneIndex: idx,
    totalScenes: prepared.length,
    tailwindCss,
    gsapPath: pathToFileURL(GSAP_PATH).href,
    filmGrain,
  });
  const sceneKey = sha256(`v4|${html}|${audio.audioHash}|${width}x${height}@${fps}`);
  const htmlPath = path.join(CACHE_DIR, `scene-${sceneKey}.html`);
  const mp4Path = path.join(CACHE_DIR, `scene-${sceneKey}.mp4`);
  const previewPath = path.join(PREVIEW_DIR, `scene-${String(idx + 1).padStart(2, '0')}.png`);
  fs.writeFileSync(htmlPath, html, 'utf8');
  return { scene, idx, audio, durationSec, htmlPath, mp4Path, previewPath, sceneKey };
});

// 4. Render uncached scenes with parallel Chrome CDP workers (JPEG q=92 pipe)
const uncached = sceneJobs.filter((j) => !fs.existsSync(j.mp4Path) || fs.statSync(j.mp4Path).size < 4096);
const cacheHits = sceneJobs.length - uncached.length;

async function runWorker(workerIdx, queue) {
  const port = BASE_PORT + workerIdx;
  const profileDir = path.join(CACHE_DIR, `chrome-profile-${workerIdx}`);
  fs.mkdirSync(profileDir, { recursive: true });

  const chrome = spawn(
    CHROME,
    [
      '--headless=new',
      `--user-data-dir=${profileDir}`,
      '--no-first-run',
      '--no-default-browser-check',
      '--disable-extensions',
      '--disable-background-networking',
      '--disable-sync',
      '--remote-debugging-address=127.0.0.1',
      `--remote-debugging-port=${port}`,
      `--window-size=${width},${height}`,
      '--hide-scrollbars',
      '--disable-gpu-sandbox',
      '--force-device-scale-factor=1',
      '--allow-file-access-from-files',
      'about:blank',
    ],
    { stdio: ['ignore', 'ignore', 'pipe'] },
  );
  let chromeErr = '';
  chrome.stderr?.on('data', (d) => {
    chromeErr += d.toString();
  });

  async function waitForWsUrl() {
    for (let i = 0; i < 120; i++) {
      try {
        const res = await fetch(`http://127.0.0.1:${port}/json`);
        const tabs = await res.json();
        const page = tabs.find((t) => t.type === 'page' && t.webSocketDebuggerUrl);
        if (page) return page.webSocketDebuggerUrl;
      } catch {
        // retry
      }
      await new Promise((r) => setTimeout(r, 250));
    }
    throw new Error(`Chrome worker ${workerIdx} CDP did not start on port ${port}: ${chromeErr.slice(-400)}`);
  }

  const wsUrl = await waitForWsUrl();
  const ws = new WebSocket(wsUrl);
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true });
    ws.addEventListener('error', reject, { once: true });
  });

  let msgId = 1;
  const pending = new Map();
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
    width,
    height,
    deviceScaleFactor: 1,
    mobile: format === '9:16',
  });

  try {
    while (queue.length > 0) {
      const job = queue.shift();
      if (!job) break;

      await cdp('Page.navigate', { url: pathToFileURL(job.htmlPath).href });
      for (let w = 0; w < 50; w++) {
        const chk = await cdp('Runtime.evaluate', { expression: 'typeof window.seekTo === "function"' });
        if (chk.result?.value === true) break;
        await new Promise((r) => setTimeout(r, 100));
      }

      const totalFrames = Math.max(1, Math.round(job.durationSec * fps));
      const previewFrame = Math.min(totalFrames - 1, Math.round(totalFrames * 0.45));
      const sfxFile = job.scene.transition?.sfx || (job.idx === 0 ? 'impact-bass-1.mp3' : 'whoosh-cinematic.mp3');
      const sfxPath = path.join(SFX_DIR, sfxFile);
      const hasSfx = fs.existsSync(sfxPath);

      const ffArgs = [
        '-y',
        '-f', 'image2pipe',
        '-vcodec', 'mjpeg',
        '-r', String(fps),
        '-i', '-',
        '-i', job.audio.audioPath,
      ];
      if (hasSfx) {
        ffArgs.push('-i', sfxPath);
        ffArgs.push(
          '-filter_complex',
          '[1:a]loudnorm=I=-16:TP=-1.5:LRA=11,adelay=200|200[v];[2:a]volume=0.30[s];[v][s]amix=inputs=2:duration=longest:normalize=0[aout]',
          '-map', '0:v',
          '-map', '[aout]',
        );
      } else {
        ffArgs.push('-filter_complex', '[1:a]loudnorm=I=-16:TP=-1.5:LRA=11,adelay=200|200[aout]', '-map', '0:v', '-map', '[aout]');
      }
      const tmpMp4Path = `${job.mp4Path}.tmp.mp4`;
      ffArgs.push(
        '-c:v', 'libx264',
        '-pix_fmt', 'yuv420p',
        '-preset', 'fast',
        '-crf', '18',
        '-c:a', 'aac',
        '-b:a', '192k',
        '-ar', '48000',
        '-ac', '2',
        '-t', job.durationSec.toFixed(2),
        '-movflags', '+faststart',
        tmpMp4Path,
      );

      const ff = spawn('ffmpeg', ffArgs, { stdio: ['pipe', 'ignore', 'pipe'] });
      let ffErr = '';
      ff.stderr.on('data', (d) => {
        ffErr += d.toString();
      });

      for (let f = 0; f < totalFrames; f++) {
        const t = f / fps;
        await cdp('Runtime.evaluate', { expression: `window.seekTo(${t.toFixed(4)})` });
        if (f === previewFrame) {
          const { data: pngData } = await cdp('Page.captureScreenshot', { format: 'png' });
          fs.writeFileSync(job.previewPath, Buffer.from(pngData, 'base64'));
        }
        const { data } = await cdp('Page.captureScreenshot', { format: 'jpeg', quality: 92 });
        const buf = Buffer.from(data, 'base64');
        if (!ff.stdin.write(buf)) {
          await new Promise((r) => ff.stdin.once('drain', r));
        }
      }
      ff.stdin.end();
      const code = await new Promise((resolve) => ff.on('close', resolve));
      if (code !== 0) {
        if (fs.existsSync(tmpMp4Path)) fs.unlinkSync(tmpMp4Path);
        throw new Error(`FFmpeg failed for scene ${job.idx + 1}: ${ffErr.slice(-500)}`);
      }
      fs.renameSync(tmpMp4Path, job.mp4Path);
    }
  } finally {
    ws.close();
    chrome.kill();
  }
}

if (uncached.length > 0) {
  const queue = [...uncached];
  const workerCount = Math.min(CONCURRENCY, queue.length);
  await Promise.all(Array.from({ length: workerCount }, (_, i) => runWorker(i, queue)));
}

// 5. Merge scenes in batches of 8 with FFmpeg xfade + acrossfade transitions, then concat batches
const XFADE_MAP = {
  dissolve: 'dissolve',
  fadeblack: 'fadeblack',
  smoothleft: 'smoothleft',
  smoothright: 'smoothright',
  wipeleft: 'wipeleft',
  circleopen: 'circleopen',
  zoomin: 'zoomin',
};

function mergeBatchWithXfade(batchJobs, outBatchPath) {
  if (batchJobs.length === 1) {
    fs.copyFileSync(batchJobs[0].mp4Path, outBatchPath);
    return;
  }
  const args = ['-y'];
  for (const j of batchJobs) {
    args.push('-i', j.mp4Path);
  }
  const filters = [];
  for (let i = 0; i < batchJobs.length; i++) {
    filters.push(`[${i}:v]settb=AVTB,fps=${fps}[nv${i}]`);
  }
  let offset = probeDurationSec(batchJobs[0].mp4Path);
  let prevV = 'nv0';
  let prevA = '0:a';

  for (let i = 1; i < batchJobs.length; i++) {
    const tr = batchJobs[i].scene.transition || spec.direction?.defaultTransition || { type: 'dissolve', duration: 0.45 };
    const trName = XFADE_MAP[tr.type] || 'dissolve';
    const trDur = Math.min(0.8, Math.max(0.2, Number(tr.duration ?? 0.45)));
    const xfadeOffset = Math.max(0.1, offset - trDur);
    const outV = i === batchJobs.length - 1 ? 'vout' : `v${i}`;
    const outA = i === batchJobs.length - 1 ? 'aout' : `a${i}`;
    filters.push(`[${prevV}][nv${i}]xfade=transition=${trName}:duration=${trDur.toFixed(2)}:offset=${xfadeOffset.toFixed(3)}[${outV}]`);
    filters.push(`[${prevA}][${i}:a]acrossfade=d=${trDur.toFixed(2)}:c1=tri:c2=tri[${outA}]`);
    prevV = outV;
    prevA = outA;
    offset = xfadeOffset + probeDurationSec(batchJobs[i].mp4Path);
  }

  args.push(
    '-filter_complex', filters.join(';'),
    '-map', '[vout]',
    '-map', '[aout]',
    '-c:v', 'libx264',
    '-pix_fmt', 'yuv420p',
    '-preset', 'fast',
    '-crf', '18',
    '-c:a', 'aac',
    '-b:a', '192k',
    '-ar', '48000',
    '-ac', '2',
    '-movflags', '+faststart',
    outBatchPath,
  );
  const res = spawnSync('ffmpeg', args, { encoding: 'utf8' });
  if (res.status !== 0) {
    // Graceful fallback: fast lossless concat (each scene already has smooth GSAP entry/exit fades)
    const fbList = `${outBatchPath}.txt`;
    fs.writeFileSync(
      fbList,
      batchJobs.map((j) => `file '${j.mp4Path.replace(/\\/g, '/').replace(/'/g, "'\\''")}'`).join('\n'),
      'utf8',
    );
    const fb = spawnSync(
      'ffmpeg',
      ['-y', '-f', 'concat', '-safe', '0', '-i', fbList, '-c', 'copy', '-movflags', '+faststart', outBatchPath],
      { encoding: 'utf8' },
    );
    if (fb.status !== 0) {
      throw new Error(`FFmpeg batch concat fallback failed: ${fb.stderr?.slice(-600)}`);
    }
  }
}

const batchPaths = [];
const BATCH_SIZE = 8;
for (let i = 0; i < sceneJobs.length; i += BATCH_SIZE) {
  const slice = sceneJobs.slice(i, i + BATCH_SIZE);
  const batchHash = sha256(slice.map((j) => j.sceneKey).join('|'));
  const batchOut = path.join(CACHE_DIR, `batch-${batchHash}.mp4`);
  if (!fs.existsSync(batchOut) || fs.statSync(batchOut).size < 4096) {
    mergeBatchWithXfade(slice, batchOut);
  }
  batchPaths.push(batchOut);
}

const concatListPath = path.join(CACHE_DIR, `concat-${sha256(OUT_MP4)}.txt`);
fs.writeFileSync(
  concatListPath,
  batchPaths.map((p) => `file '${p.replace(/\\/g, '/').replace(/'/g, "'\\''")}'`).join('\n'),
  'utf8',
);

if (BEAT_PATH && fs.existsSync(BEAT_PATH)) {
  const res = spawnSync(
    'ffmpeg',
    [
      '-y',
      '-f', 'concat',
      '-safe', '0',
      '-i', concatListPath,
      '-stream_loop', '-1',
      '-i', BEAT_PATH,
      '-filter_complex',
      `[1:a]volume=${BEAT_VOL}[beat];[0:a][beat]amix=inputs=2:duration=first:normalize=0[aout]`,
      '-map', '0:v',
      '-map', '[aout]',
      '-c:v', 'copy',
      '-c:a', 'aac',
      '-b:a', '192k',
      '-movflags', '+faststart',
      OUT_MP4,
    ],
    { encoding: 'utf8' },
  );
  if (res.status !== 0) {
    throw new Error(`FFmpeg final concat+beat failed: ${res.stderr?.slice(-600)}`);
  }
} else {
  const res = spawnSync(
    'ffmpeg',
    ['-y', '-f', 'concat', '-safe', '0', '-i', concatListPath, '-c', 'copy', '-movflags', '+faststart', OUT_MP4],
    { encoding: 'utf8' },
  );
  if (res.status !== 0) {
    throw new Error(`FFmpeg final concat failed: ${res.stderr?.slice(-600)}`);
  }
}

const totalDurationSec = Number(probeDurationSec(OUT_MP4).toFixed(2));
console.log(
  JSON.stringify({
    ok: true,
    outPath: OUT_MP4,
    format,
    theme,
    voice,
    totalDurationSec,
    sceneCount: sceneJobs.length,
    cacheHits,
    renderedScenes: uncached.length,
    concurrency: CONCURRENCY,
    previews: sceneJobs.map((j) => j.previewPath),
  }),
);
