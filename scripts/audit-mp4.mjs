#!/usr/bin/env node
/**
 * Quality Engine Level 4 — Final MP4 Output Audit (ffprobe stream & A/V sync verification).
 * With `--deep`, runs pure FFmpeg checks (zero extra dependencies):
 *   - silencedetect (dead silence gaps >= 2.5s)
 *   - ebur128 (integrated loudness LUFS + true peak)
 *   - freezedetect (static frozen sequences >= 6.5s at 2fps)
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

export function parseSilenceDetect(stderr, minGapSec = 2.5) {
  const gaps = [];
  const warnings = [];
  const re = /silence_duration:\s*([0-9.]+)/g;
  let m;
  while ((m = re.exec(stderr || '')) !== null) {
    const dur = parseFloat(m[1]);
    if (Number.isFinite(dur) && dur >= minGapSec) {
      gaps.push(Number(dur.toFixed(2)));
    }
  }
  if (gaps.length > 0) {
    warnings.push({
      code: 'DEAD_SILENCE_DETECTED',
      message: `Detected ${gaps.length} silence gap(s) >= ${minGapSec}s (max=${Math.max(...gaps)}s).`,
    });
  }
  return { silenceGaps: gaps, warnings };
}

export function parseEbur128(stderr) {
  const warnings = [];
  const text = stderr || '';
  const iMatch = [...text.matchAll(/\bI:\s*(-?[0-9.]+)\s*LUFS/g)].pop();
  const pMatch = [...text.matchAll(/\bPeak:\s*(-?[0-9.]+)\s*dBFS/g)].pop();
  const loudnessLufs = iMatch ? Number(parseFloat(iMatch[1]).toFixed(1)) : null;
  const truePeakDb = pMatch ? Number(parseFloat(pMatch[1]).toFixed(1)) : null;
  if (loudnessLufs !== null && (loudnessLufs < -24 || loudnessLufs > -9)) {
    warnings.push({
      code: 'AUDIO_LOUDNESS_OUT_OF_RANGE',
      message: `Integrated loudness ${loudnessLufs} LUFS is outside [-24, -9] LUFS.`,
    });
  }
  if (truePeakDb !== null && truePeakDb > -1.0) {
    warnings.push({
      code: 'AUDIO_TRUE_PEAK_HIGH',
      message: `True peak ${truePeakDb} dBFS exceeds -1.0 dBTP ceiling.`,
    });
  }
  return { loudnessLufs, truePeakDb, warnings };
}

export function parseBlackDetect(stderr) {
  const blackSegments = [];
  const warnings = [];
  const re = /black_start:\s*([0-9.]+)\s+black_end:\s*([0-9.]+)\s+black_duration:\s*([0-9.]+)/g;
  let m;
  while ((m = re.exec(stderr || '')) !== null) {
    const startSec = Number(parseFloat(m[1]).toFixed(2));
    const endSec = Number(parseFloat(m[2]).toFixed(2));
    const durationSec = Number(parseFloat(m[3]).toFixed(2));
    if (Number.isFinite(durationSec)) {
      blackSegments.push({ startSec, endSec, durationSec });
    }
  }
  if (blackSegments.length > 0) {
    warnings.push({
      code: 'BLACK_GAP_DETECTED',
      message: `Detected ${blackSegments.length} black segment(s) >= 0.25s (max=${Math.max(...blackSegments.map((b) => b.durationSec))}s).`,
    });
  }
  return { blackSegments, warnings };
}

export function parseFreezeDetect(stderr, minFreezeSec = 6.5) {
  const gaps = [];
  const warnings = [];
  const re = /freeze_duration:\s*([0-9.]+)/g;
  let m;
  while ((m = re.exec(stderr || '')) !== null) {
    const dur = parseFloat(m[1]);
    if (Number.isFinite(dur) && dur >= minFreezeSec) {
      gaps.push(Number(dur.toFixed(2)));
    }
  }
  if (gaps.length > 0) {
    warnings.push({
      code: 'STATIC_FREEZE_DETECTED',
      message: `Detected ${gaps.length} static frozen sequence(s) >= ${minFreezeSec}s (max=${Math.max(...gaps)}s).`,
    });
  }
  return { freezeGaps: gaps, warnings };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const mp4 = arg('mp4');
  const deep = process.argv.includes('--deep');
  if (!mp4) {
    console.error('Usage: node scripts/audit-mp4.mjs --mp4 <video.mp4> [--deep]');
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

  if (deep) {
    const audioPass = spawnSync(
      'ffmpeg',
      [
        '-hide_banner',
        '-i', mp4,
        '-vn',
        '-af', 'silencedetect=noise=-38dB:d=2.5,ebur128=peak=true',
        '-f', 'null',
        '-',
      ],
      { encoding: 'utf8', timeout: 60_000 },
    );
    const audioErr = `${audioPass.stderr || ''}\n${audioPass.stdout || ''}`;
    const silence = parseSilenceDetect(audioErr, 2.5);
    const ebur = parseEbur128(audioErr);

    const videoPass = spawnSync(
      'ffmpeg',
      [
        '-hide_banner',
        '-i', mp4,
        '-an',
        '-vf', 'fps=2,freezedetect=n=0.003:d=6.5,blackdetect=d=0.25:pix_th=0.10',
        '-f', 'null',
        '-',
      ],
      { encoding: 'utf8', timeout: 60_000 },
    );
    const videoErr = `${videoPass.stderr || ''}\n${videoPass.stdout || ''}`;
    const freeze = parseFreezeDetect(videoErr, 6.5);
    const black = parseBlackDetect(videoErr);

    report.deep = true;
    report.loudnessLufs = ebur.loudnessLufs;
    report.truePeakDb = ebur.truePeakDb;
    report.silenceGaps = silence.silenceGaps;
    report.freezeGaps = freeze.freezeGaps;
    report.blackSegments = black.blackSegments;
    report.warnings = [...silence.warnings, ...ebur.warnings, ...freeze.warnings, ...black.warnings];
  }

  console.log(JSON.stringify(report));
}
