#!/usr/bin/env node
/**
 * Chunked, SHA-256 cached long-form renderer for @motion-studio/artistique.
 * - Compiles real Tailwind CSS v4 once per render (100% offline, deterministic).
 * - Synthesizes human neural voiceover per scene (msedge-tts + offline fallback).
 * - Renders each scene independently via headless Chrome CDP + FFmpeg into a
 *   content-addressed cache (<cacheDir>/<sha256>.mp4) -> constant RAM for 1h+ videos.
 * - Concatenates scene MP4s with zero audio drift + optional ducked background beat.
 */
import crypto from 'node:crypto';
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { compile as compileTailwind } from 'tailwindcss';
import { compileSceneHtml, getDimensions } from '../packages/artistique/src/compiler.ts';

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
const BEAT_PATH = arg('beat', '');
const CHROME = arg('chrome', 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe');
const PORT = Number(arg('port', '9231'));
const SFX_DIR = path.join(ROOT, '.agents', 'skills', 'media-use', 'audio', 'assets', 'sfx');
const GSAP_PATH = path.join(ROOT, 'node_modules', 'gsap', 'dist', 'gsap.min.js');

if (!SPEC_PATH || !OUT_MP4) {
  console.error('Usage: node --experimental-strip-types scripts/render-artistique.mjs --spec <spec.json> --out <video.mp4>');
  process.exit(2);
}

fs.mkdirSync(CACHE_DIR, { recursive: true });
fs.mkdirSync(PREVIEW_DIR, { recursive: true });
fs.mkdirSync(path.dirname(OUT_MP4), { recursive: true });

const spec = JSON.parse(fs.readFileSync(SPEC_PATH, 'utf8'));
const format = spec.format || '16:9';
const theme = spec.theme || 'light-editorial';
const fps = Number(spec.fps || 30);
const voice = spec.voice || 'fr-FR-HenriNeural';
const voiceRate = spec.voiceRate || '+4%';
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
      { encoding: 'utf8', timeout: 45_000 },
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

// 1. Synthesize per-scene audio and compute exact scene durations
const prepared = spec.scenes.map((scene, idx) => {
  const audio = synthesizeSceneAudio(scene.voiceover, scene.id || `s${idx + 1}`);
  const minDur = Number(scene.minDuration || 4);
  const durationSec = Math.max(minDur, Math.ceil((audio.durationSec + 0.85) * 10) / 10);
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
  });
  const sceneKey = sha256(`${html}|${audio.audioHash}|${width}x${height}@${fps}`);
  const htmlPath = path.join(CACHE_DIR, `scene-${sceneKey}.html`);
  const mp4Path = path.join(CACHE_DIR, `scene-${sceneKey}.mp4`);
  const previewPath = path.join(PREVIEW_DIR, `scene-${String(idx + 1).padStart(2, '0')}.png`);
  fs.writeFileSync(htmlPath, html, 'utf8');
  return { scene, idx, audio, durationSec, htmlPath, mp4Path, previewPath, sceneKey };
});

// 4. Launch Chrome CDP only if at least one scene is not cached
const uncached = sceneJobs.filter((j) => !fs.existsSync(j.mp4Path) || fs.statSync(j.mp4Path).size < 4096);
let cacheHits = sceneJobs.length - uncached.length;

if (uncached.length > 0) {
  const chromeProfileDir = path.join(CACHE_DIR, 'chrome-profile');
  fs.mkdirSync(chromeProfileDir, { recursive: true });
  const chrome = spawn(
    CHROME,
    [
      '--headless=new',
      `--user-data-dir=${chromeProfileDir}`,
      '--no-first-run',
      '--no-default-browser-check',
      '--disable-extensions',
      '--disable-background-networking',
      '--disable-sync',
      '--remote-debugging-address=127.0.0.1',
      `--remote-debugging-port=${PORT}`,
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
        const res = await fetch(`http://127.0.0.1:${PORT}/json`);
        const tabs = await res.json();
        const page = tabs.find((t) => t.type === 'page' && t.webSocketDebuggerUrl);
        if (page) return page.webSocketDebuggerUrl;
      } catch {
        // retry
      }
      await new Promise((r) => setTimeout(r, 250));
    }
    throw new Error(`Chrome CDP did not start on port ${PORT}. stderr: ${chromeErr.slice(-500)}`);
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
    for (const job of uncached) {
      await cdp('Page.navigate', { url: pathToFileURL(job.htmlPath).href });
      // Wait for window.seekTo to be defined
      for (let w = 0; w < 40; w++) {
        const chk = await cdp('Runtime.evaluate', { expression: 'typeof window.seekTo === "function"' });
        if (chk.result?.value === true) break;
        await new Promise((r) => setTimeout(r, 100));
      }

      const totalFrames = Math.max(1, Math.round(job.durationSec * fps));
      const previewFrame = Math.min(totalFrames - 1, Math.round(totalFrames * 0.45));
      const sfxFile = job.idx === 0 ? 'impact-bass-1.mp3' : 'whoosh-cinematic.mp3';
      const sfxPath = path.join(SFX_DIR, sfxFile);
      const hasSfx = fs.existsSync(sfxPath);

      const ffArgs = [
        '-y',
        '-f', 'image2pipe',
        '-vcodec', 'png',
        '-r', String(fps),
        '-i', '-',
        '-i', job.audio.audioPath,
      ];
      if (hasSfx) {
        ffArgs.push('-i', sfxPath);
        ffArgs.push(
          '-filter_complex',
          '[1:a]adelay=200|200,volume=1.15[v];[2:a]volume=0.35[s];[v][s]amix=inputs=2:duration=longest:normalize=0[aout]',
          '-map', '0:v',
          '-map', '[aout]',
        );
      } else {
        ffArgs.push('-map', '0:v', '-map', '1:a');
      }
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
        job.mp4Path,
      );

      const ff = spawn('ffmpeg', ffArgs, { stdio: ['pipe', 'ignore', 'pipe'] });
      let ffErr = '';
      ff.stderr.on('data', (d) => {
        ffErr += d.toString();
      });

      for (let f = 0; f < totalFrames; f++) {
        const t = f / fps;
        await cdp('Runtime.evaluate', { expression: `window.seekTo(${t.toFixed(4)})` });
        const { data } = await cdp('Page.captureScreenshot', { format: 'png' });
        const buf = Buffer.from(data, 'base64');
        if (f === previewFrame) {
          fs.writeFileSync(job.previewPath, buf);
        }
        if (!ff.stdin.write(buf)) {
          await new Promise((r) => ff.stdin.once('drain', r));
        }
      }
      ff.stdin.end();
      const code = await new Promise((resolve) => ff.on('close', resolve));
      if (code !== 0) {
        throw new Error(`FFmpeg failed for scene ${job.idx + 1}: ${ffErr.slice(-500)}`);
      }
    }
  } finally {
    ws.close();
    chrome.kill();
  }
}

// 5. Concatenate all scene MP4s (and optionally mix looped ducked background beat)
const concatListPath = path.join(CACHE_DIR, `concat-${sha256(OUT_MP4)}.txt`);
const concatBody = sceneJobs
  .map((j) => `file '${j.mp4Path.replace(/\\/g, '/').replace(/'/g, "'\\''")}'`)
  .join('\n');
fs.writeFileSync(concatListPath, concatBody, 'utf8');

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
      '[1:a]volume=0.10[beat];[0:a][beat]amix=inputs=2:duration=first:normalize=0[aout]',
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
    throw new Error(`FFmpeg concat+beat failed: ${res.stderr?.slice(-600)}`);
  }
} else {
  const res = spawnSync(
    'ffmpeg',
    [
      '-y',
      '-f', 'concat',
      '-safe', '0',
      '-i', concatListPath,
      '-c', 'copy',
      '-movflags', '+faststart',
      OUT_MP4,
    ],
    { encoding: 'utf8' },
  );
  if (res.status !== 0) {
    throw new Error(`FFmpeg concat failed: ${res.stderr?.slice(-600)}`);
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
    previews: sceneJobs.map((j) => j.previewPath),
  }),
);
