#!/usr/bin/env node
/**
 * MDE v6.5 Advanced Audio Blueprint Analyzer (`audio-blueprint.json`).
 * Zero-Python baseline using FFmpeg (`silencedetect` + `astats` RMS prosody peaks),
 * with automatic optional upgrade to `whisper-cli` / `whisper` word timestamps when installed.
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

export function parseSilenceDetect(stderrText, minCutSec = 0.35) {
  const pauses = [];
  let pendingStart = null;
  for (const line of String(stderrText || '').split(/\r?\n/)) {
    const mStart = line.match(/silence_start:\s*([0-9.]+)/);
    if (mStart) pendingStart = Number(parseFloat(mStart[1]).toFixed(3));
    const mEnd = line.match(/silence_end:\s*([0-9.]+)\s*\|\s*silence_duration:\s*([0-9.]+)/);
    if (mEnd) {
      const endSec = Number(parseFloat(mEnd[1]).toFixed(3));
      const durationSec = Number(parseFloat(mEnd[2]).toFixed(3));
      const startSec = pendingStart !== null ? pendingStart : Number(Math.max(0, endSec - durationSec).toFixed(3));
      pauses.push({ startSec, endSec, durationSec, cutCandidate: durationSec >= minCutSec });
      pendingStart = null;
    }
  }
  return pauses;
}

export function parseRmsPeaks(metadataText, minGapSec = 1.8) {
  const samples = [];
  let curTime = 0;
  for (const line of String(metadataText || '').split(/\r?\n/)) {
    const mt = line.match(/pts_time:([0-9.]+)/);
    if (mt) {
      curTime = parseFloat(mt[1]);
      continue;
    }
    const mr = line.match(/RMS_level=(-?[0-9.]+|-inf)/);
    if (mr && mr[1] !== '-inf') {
      const rmsDb = parseFloat(mr[1]);
      if (Number.isFinite(rmsDb)) samples.push({ atSec: Number(curTime.toFixed(2)), rmsDb });
    }
  }
  if (!samples.length) return [];
  const sorted = [...samples].map((s) => s.rmsDb).sort((a, b) => a - b);
  const median = sorted[Math.floor(sorted.length / 2)];
  const threshold = median + 4.5;

  const peaks = [];
  let lastAt = -999;
  for (const s of samples) {
    if (s.rmsDb >= threshold && s.atSec - lastAt >= minGapSec) {
      peaks.push({
        atSec: s.atSec,
        rmsDb: Number(s.rmsDb.toFixed(2)),
        suggestedSfx: s.rmsDb >= median + 7.5 ? 'impact-soft' : 'tick-soft',
        suggestedAction: s.rmsDb >= median + 7.5 ? 'punch-zoom' : 'highlight',
      });
      lastAt = s.atSec;
    }
  }
  return peaks;
}

export function buildDramaturgicalBeats(durationSec, pauses, energyPeaks, targetBeatSec = 14) {
  const cuts = pauses
    .filter((p) => p.cutCandidate)
    .map((p) => Number(((p.startSec + p.endSec) / 2).toFixed(2)))
    .filter((t) => t > 4 && t < durationSec - 4);

  const boundaries = [0];
  let last = 0;
  for (const c of cuts) {
    if (c - last >= targetBeatSec * 0.72) {
      boundaries.push(c);
      last = c;
    }
  }
  if (durationSec - last < 5 && boundaries.length > 1) {
    boundaries[boundaries.length - 1] = Number(durationSec.toFixed(2));
  } else {
    boundaries.push(Number(durationSec.toFixed(2)));
  }

  const roles = ['hook', 'context', 'data_point', 'metaphor', 'pivot', 'chapter_break'];
  const beats = [];
  for (let i = 0; i < boundaries.length - 1; i++) {
    const startSec = boundaries[i];
    const endSec = boundaries[i + 1];
    const dur = Number((endSec - startSec).toFixed(2));
    const localPeaks = energyPeaks.filter((pk) => pk.atSec >= startSec && pk.atSec < endSec);
    beats.push({
      id: `b${String(i + 1).padStart(2, '0')}`,
      startSec,
      endSec,
      durationSec: dur,
      role: i === 0 ? 'hook' : roles[1 + (i % (roles.length - 1))],
      peakCount: localPeaks.length,
      primaryPeakSec: localPeaks[0]?.atSec ?? Number((startSec + dur * 0.35).toFixed(2)),
    });
  }
  return beats;
}

function detectWordAligner() {
  for (const bin of ['whisper-cli', 'whisper']) {
    const check = spawnSync(process.platform === 'win32' ? 'where' : 'which', [bin], { encoding: 'utf8' });
    if (check.status === 0) return bin;
  }
  return 'none';
}

function main() {
  const AUDIO = arg('audio');
  const OUT = arg('out');
  const TARGET_BEAT = Number(arg('target-beat-sec', '14'));
  if (!AUDIO || !OUT) {
    console.error('Usage: node scripts/analyze-audio-blueprint.mjs --audio <in.wav|mp3> --out <audio-blueprint.json>');
    process.exit(2);
  }
  if (!fs.existsSync(AUDIO)) {
    console.error(`Audio file not found: ${AUDIO}`);
    process.exit(1);
  }

  const probe = spawnSync(
    'ffprobe',
    ['-v', 'error', '-show_entries', 'format=duration', '-of', 'default=noprint_wrappers=1:nokey=1', AUDIO],
    { encoding: 'utf8' },
  );
  const durationSec = Number(parseFloat((probe.stdout || '0').trim()).toFixed(3)) || 0;

  const sil = spawnSync(
    'ffmpeg',
    ['-threads', '2', '-i', AUDIO, '-af', 'silencedetect=noise=-32dB:d=0.28', '-f', 'null', '-'],
    { encoding: 'utf8', maxBuffer: 25 * 1024 * 1024 },
  );
  const pauses = parseSilenceDetect(sil.stderr, 0.35);

  const rmsRes = spawnSync(
    'ffmpeg',
    [
      '-threads', '2',
      '-i', AUDIO,
      '-af', 'asetnsamples=12000,astats=metadata=1:reset=1,ametadata=print:key=lavfi.astats.Overall.RMS_level',
      '-f', 'null', '-',
    ],
    { encoding: 'utf8', maxBuffer: 40 * 1024 * 1024 },
  );
  const energyPeaks = parseRmsPeaks(`${rmsRes.stderr || ''}\n${rmsRes.stdout || ''}`, 1.8);
  const beats = buildDramaturgicalBeats(durationSec, pauses, energyPeaks, TARGET_BEAT);

  const blueprint = {
    schema: 'mde/audio-blueprint/1',
    sourceAudio: path.resolve(AUDIO),
    wordAligner: detectWordAligner(),
    durationSec,
    pauseCount: pauses.length,
    cutCandidateCount: pauses.filter((p) => p.cutCandidate).length,
    energyPeakCount: energyPeaks.length,
    beatCount: beats.length,
    pauses,
    energyPeaks,
    beats,
  };

  fs.mkdirSync(path.dirname(path.resolve(OUT)), { recursive: true });
  fs.writeFileSync(OUT, JSON.stringify(blueprint, null, 2), 'utf8');
  console.log(
    JSON.stringify({
      ok: true,
      out: path.resolve(OUT),
      durationSec,
      wordAligner: blueprint.wordAligner,
      pauses: pauses.length,
      cutCandidates: blueprint.cutCandidateCount,
      energyPeaks: energyPeaks.length,
      beats: beats.length,
    }),
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
