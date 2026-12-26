#!/usr/bin/env node
/**
 * Extracts clean H.264 B-roll clips and 48kHz WAV reference audio from a source documentary video.
 * Usage:
 *   node scripts/slice-broll.mjs --video <src.mp4> --out-dir <clips-dir> --clips '<json-array>' [--audio-out <wav>] [--audio-duration <sec>]
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const video = arg('video');
  const outDir = arg('out-dir');
  const clipsRaw = arg('clips', '[]');
  const clipsFile = arg('clips-file', '');
  const audioOut = arg('audio-out');
  const audioDur = arg('audio-duration');

  if (!video || !outDir) {
    console.error('Usage: node scripts/slice-broll.mjs --video <src.mp4> --out-dir <dir> --clips-file <clips.json> [--audio-out <wav>] [--audio-duration <sec>]');
    process.exit(2);
  }
  const srcPath = path.resolve(video);
  const resolvedOutDir = path.resolve(outDir);
  fs.mkdirSync(resolvedOutDir, { recursive: true });

  const clips = clipsFile ? JSON.parse(fs.readFileSync(path.resolve(clipsFile), 'utf8')) : JSON.parse(clipsRaw);
  const results = [];
  for (const clip of clips) {
    const outPath = path.join(resolvedOutDir, `${clip.name}.mp4`);
    const args = [
      '-y',
      '-ss', String(clip.ss ?? 0),
      '-t', String(clip.t ?? 8),
      '-i', srcPath,
      '-an',
      '-vf', 'scale=1920:1080:force_original_aspect_ratio=increase,crop=1920:1080,fps=24',
      '-c:v', 'libx264',
      '-preset', 'veryfast',
      '-crf', '21',
      '-pix_fmt', 'yuv420p',
      '-movflags', '+faststart',
      outPath,
    ];
    const res = spawnSync('ffmpeg', args, { encoding: 'utf8', timeout: 120_000 });
    if (res.status !== 0) {
      throw new Error(`Failed to slice ${clip.name}: ${(res.stderr || '').slice(-400)}`);
    }
    results.push({ name: clip.name, path: outPath, ss: clip.ss ?? 0, t: clip.t ?? 8 });
  }

  let audioResult = null;
  if (audioOut) {
    const resolvedAudio = path.resolve(audioOut);
    fs.mkdirSync(path.dirname(resolvedAudio), { recursive: true });
    const aArgs = ['-y', '-i', srcPath];
    if (audioDur) aArgs.push('-t', String(audioDur));
    aArgs.push('-vn', '-ac', '2', '-ar', '48000', '-c:a', 'pcm_s16le', resolvedAudio);
    const res = spawnSync('ffmpeg', aArgs, { encoding: 'utf8', timeout: 120_000 });
    if (res.status !== 0) {
      throw new Error(`Failed to extract audio: ${(res.stderr || '').slice(-400)}`);
    }
    audioResult = resolvedAudio;
  }

  console.log(JSON.stringify({ ok: true, clips: results, audio: audioResult }));
}
