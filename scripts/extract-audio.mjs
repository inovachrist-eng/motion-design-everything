#!/usr/bin/env node
/**
 * Reference Video Audio Extractor & Silence/Pause Detector for Motion Studio Training Lab.
 * Extracts clean 48kHz stereo MP3 audio from any reference MP4 and detects speech pauses
 * so AI agents can drive scene pacing directly from real voice tracks.
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

export function parseSilenceDetect(stderrText) {
  const pauses = [];
  let pendingStart = null;
  for (const line of String(stderrText || '').split(/\r?\n/)) {
    const mStart = line.match(/silence_start:\s*([0-9.]+)/);
    if (mStart) {
      pendingStart = Number(parseFloat(mStart[1]).toFixed(3));
    }
    const mEnd = line.match(/silence_end:\s*([0-9.]+)\s*\|\s*silence_duration:\s*([0-9.]+)/);
    if (mEnd) {
      const endSec = Number(parseFloat(mEnd[1]).toFixed(3));
      const durationSec = Number(parseFloat(mEnd[2]).toFixed(3));
      const startSec = pendingStart !== null ? pendingStart : Number(Math.max(0, endSec - durationSec).toFixed(3));
      pauses.push({ startSec, endSec, durationSec });
      pendingStart = null;
    }
  }
  return pauses;
}

function main() {
  const VIDEO = arg('video');
  const OUT = arg('out');
  const START = arg('start', '');
  const DURATION = arg('duration', '');
  const ANALYSIS_OUT = arg('analysis-out', OUT ? `${OUT}.analysis.json` : '');

  if (!VIDEO || !OUT) {
    console.error('Usage: node scripts/extract-audio.mjs --video <in.mp4> --out <out.mp3> [--start 0] [--duration 40]');
    process.exit(2);
  }
  if (!fs.existsSync(VIDEO)) {
    console.error(`Video file not found: ${VIDEO}`);
    process.exit(1);
  }

  fs.mkdirSync(path.dirname(path.resolve(OUT)), { recursive: true });

  const ffArgs = ['-y', '-threads', '2'];
  if (START) ffArgs.push('-ss', START);
  ffArgs.push('-i', VIDEO);
  if (DURATION) ffArgs.push('-t', DURATION);
  ffArgs.push('-vn', '-acodec', 'libmp3lame', '-b:a', '192k', '-ar', '48000', '-ac', '2', OUT);

  const ext = spawnSync('ffmpeg', ffArgs, { encoding: 'utf8' });
  if (ext.status !== 0) {
    console.error(`FFmpeg audio extraction failed: ${ext.stderr?.slice(-500)}`);
    process.exit(1);
  }

  const probe = spawnSync(
    'ffprobe',
    ['-v', 'error', '-show_entries', 'format=duration', '-of', 'default=noprint_wrappers=1:nokey=1', OUT],
    { encoding: 'utf8' },
  );
  const durationSec = Number(parseFloat((probe.stdout || '0').trim()).toFixed(3)) || 0;

  const sil = spawnSync(
    'ffmpeg',
    ['-threads', '2', '-i', OUT, '-af', 'silencedetect=noise=-32dB:d=0.30', '-f', 'null', '-'],
    { encoding: 'utf8' },
  );
  const pauses = parseSilenceDetect(sil.stderr);

  const report = {
    ok: true,
    sourceVideo: VIDEO,
    audioPath: path.resolve(OUT),
    durationSec,
    pauseCount: pauses.length,
    pauses,
  };

  if (ANALYSIS_OUT) {
    fs.mkdirSync(path.dirname(path.resolve(ANALYSIS_OUT)), { recursive: true });
    fs.writeFileSync(ANALYSIS_OUT, JSON.stringify(report, null, 2), 'utf8');
  }
  console.log(JSON.stringify(report));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
