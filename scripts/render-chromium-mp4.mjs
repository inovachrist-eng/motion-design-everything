#!/usr/bin/env node
import { soundFile } from '../packages/artistique/src/sfx.ts';
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { findChrome } from '../packages/mde-stage/src/node/chrome.ts';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');

function arg(name, fallback) {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

const CHROME = arg('chrome', findChrome());
const HTML_PATH = arg('html', '');
const OUT_MP4 = arg('out', '');
const PREVIEW_DIR = arg('preview-dir', OUT_MP4 ? path.join(path.dirname(OUT_MP4), 'preview') : path.join(ROOT, 'tmp', 'preview'));
const VOICE_MP3 = arg('voice', '');
const BEAT_WAV = arg('beat', '');
const SFX_DIR = path.join(ROOT, 'packages', 'mde-render', 'sfx');

if (!HTML_PATH || !OUT_MP4) {
  console.error('Usage: node scripts/render-chromium-mp4.mjs --html <file.html> --out <video.mp4> [--voice <voice.mp3>] [--beat <beat.wav>] [--duration 18]');
  process.exit(2);
}
const HTML_URL = pathToFileURL(HTML_PATH).href;

const WIDTH = 1080;
const HEIGHT = 1920;
const FPS = 30;
const DURATION = Number(arg('duration', '18'));
const TOTAL_FRAMES = FPS * DURATION;
const PORT = 9229;

fs.mkdirSync(PREVIEW_DIR, { recursive: true });

const chrome = spawn(
  CHROME,
  [
    '--headless=new',
    `--remote-debugging-port=${PORT}`,
    `--window-size=${WIDTH},${HEIGHT}`,
    '--hide-scrollbars',
    '--disable-gpu-sandbox',
    '--force-device-scale-factor=1',
    '--allow-file-access-from-files',
    HTML_URL,
  ],
  { stdio: 'ignore' },
);

async function waitForWsUrl() {
  for (let i = 0; i < 40; i++) {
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
  throw new Error('Chrome DevTools Protocol did not start on port ' + PORT);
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

await cdp('Emulation.setDeviceMetricsOverride', {
  width: WIDTH,
  height: HEIGHT,
  deviceScaleFactor: 1,
  mobile: true,
});

// Spawn FFmpeg with piped PNG frames + mixed voiceover + ducked beat + timed SFX
const ffmpegArgs = [
  '-y',
  '-f', 'image2pipe',
  '-vcodec', 'png',
  '-r', String(FPS),
  '-i', '-',
  '-i', BEAT_WAV,
  '-i', VOICE_MP3,
  '-i', soundFile('impact-bass-1.mp3', SFX_DIR),
  '-i', soundFile('whoosh-cinematic.mp3', SFX_DIR),
  '-i', soundFile('impact-bass-2.mp3', SFX_DIR),
  '-i', soundFile('chime.mp3', SFX_DIR),
  '-filter_complex',
  [
    '[1:a]volume=0.22[beat]',
    '[2:a]atempo=1.16,adelay=250|250,volume=1.35[voice]',
    '[3:a]volume=0.55[sfx1]',
    '[4:a]adelay=3900|3900,volume=0.45[sfx2]',
    '[4:a]adelay=8900|8900,volume=0.45[sfx3]',
    '[5:a]adelay=13900|13900,volume=0.55[sfx4]',
    '[6:a]adelay=15000|15000,volume=0.40[sfx5]',
    '[beat][voice][sfx1][sfx2][sfx3][sfx4][sfx5]amix=inputs=7:duration=first:normalize=0[aout]',
  ].join(';'),
  '-map', '0:v',
  '-map', '[aout]',
  '-c:v', 'libx264',
  '-preset', 'medium',
  '-crf', '17',
  '-pix_fmt', 'yuv420p',
  '-c:a', 'aac',
  '-b:a', '192k',
  '-t', String(DURATION),
  '-movflags', '+faststart',
  OUT_MP4,
];

const ff = spawn('ffmpeg', ffmpegArgs, { stdio: ['pipe', 'ignore', 'pipe'] });
let ffStderr = '';
ff.stderr.on('data', (chunk) => {
  ffStderr += chunk.toString();
});

const previewFrames = new Map([
  [60, 'frame-2s.png'],
  [195, 'frame-6s.png'],
  [345, 'frame-11s.png'],
  [480, 'frame-16s.png'],
]);

for (let frame = 0; frame < TOTAL_FRAMES; frame++) {
  const t = frame / FPS;
  await cdp('Runtime.evaluate', { expression: `window.seekTo(${t.toFixed(4)})` });
  const { data } = await cdp('Page.captureScreenshot', { format: 'png' });
  const pngBuf = Buffer.from(data, 'base64');

  if (previewFrames.has(frame)) {
    fs.writeFileSync(path.join(PREVIEW_DIR, previewFrames.get(frame)), pngBuf);
  }

  if (!ff.stdin.write(pngBuf)) {
    await new Promise((r) => ff.stdin.once('drain', r));
  }
}

ff.stdin.end();
const exitCode = await new Promise((resolve) => ff.on('close', resolve));
ws.close();
chrome.kill();

if (exitCode !== 0) {
  console.error('FFmpeg failed:', ffStderr.slice(-800));
  process.exit(1);
}
console.log('RENDER_V2_OK:', OUT_MP4);
