#!/usr/bin/env node
/**
 * Quality Engine Level 4 — Final MP4 Output Audit (ffprobe stream & A/V sync verification).
 */
import { spawnSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

export function parseFfprobeAudit(probeJson) {
  const streams = probeJson?.streams || [];
  const video = streams.find((s) => s.codec_type === 'video');
  const audio = streams.find((s) => s.codec_type === 'audio');
  const issues = [];

  if (!video) {
    issues.push({ code: 'MISSING_VIDEO_STREAM', message: 'No video stream found in MP4.' });
  }
  if (!audio) {
    issues.push({ code: 'MISSING_AUDIO_STREAM', message: 'No audio stream found in MP4.' });
  }

  const videoDur = video ? parseFloat(video.duration || probeJson?.format?.duration || '0') : 0;
  const audioDur = audio ? parseFloat(audio.duration || probeJson?.format?.duration || '0') : 0;
  const avDriftSec = video && audio ? Number(Math.abs(videoDur - audioDur).toFixed(3)) : 0;

  if (video && audio && avDriftSec > 0.35) {
    issues.push({
      code: 'AV_DURATION_DRIFT',
      message: `Audio/video duration mismatch of ${avDriftSec}s (video=${videoDur.toFixed(2)}s, audio=${audioDur.toFixed(2)}s).`,
    });
  }

  let fps = 0;
  if (video?.avg_frame_rate && video.avg_frame_rate.includes('/')) {
    const [num, den] = video.avg_frame_rate.split('/').map(Number);
    if (den > 0) fps = Number((num / den).toFixed(2));
  }

  return {
    ok: issues.length === 0,
    width: video?.width ?? 0,
    height: video?.height ?? 0,
    videoCodec: video?.codec_name ?? null,
    audioCodec: audio?.codec_name ?? null,
    fps,
    durationSec: Number(Math.max(videoDur, audioDur).toFixed(2)),
    avDriftSec,
    issues,
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const mp4 = arg('mp4');
  if (!mp4) {
    console.error('Usage: node scripts/audit-mp4.mjs --mp4 <video.mp4>');
    process.exit(2);
  }
  const res = spawnSync(
    'ffprobe',
    ['-v', 'error', '-show_format', '-show_streams', '-of', 'json', mp4],
    { encoding: 'utf8' },
  );
  if (res.status !== 0) {
    console.error(`ffprobe failed: ${res.stderr}`);
    process.exit(1);
  }
  const report = parseFfprobeAudit(JSON.parse(res.stdout));
  console.log(JSON.stringify(report));
}
