import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {
  buildPreviewShotTimes,
  buildSoundbedsFilterComplex,
  buildLoudnessFilter,
  buildXfadeBatchFilter,
  computeWholeFilmCacheKey,
  pruneCacheLru,
} from './render-artistique.mjs';
import { parseBlackDetect, parseEbur128 } from './audit-mp4.mjs';

test('v0.7.6 xfade batch filter normalizes timebase with settb=1/fps after concat', () => {
  const jobs = [
    { exactDurationSec: 2.0, scene: { transition: { type: 'cut', duration: 0 } } },
    { exactDurationSec: 2.0, scene: { transition: { type: 'cut', duration: 0 } } },
    { exactDurationSec: 2.0, scene: { transition: { type: 'dissolve', duration: 0.4 } } },
  ];
  const graph = buildXfadeBatchFilter({
    jobs,
    fps: 30,
    xfadeMap: { dissolve: 'fade' },
    hasAudio: true,
  });
  assert.equal(graph.allCuts, false);
  assert.match(graph.filterComplex, /settb=1\/30/);
  assert.match(graph.filterComplex, /concat=n=2:v=1:a=1\[[^\]]+\]\[[^\]]+\]/);
  assert.match(graph.filterComplex, /concat=n=2[^\;]*;\[[^\]]+_c\]settb=1\/30/);
  assert.match(graph.filterComplex, /xfade=transition=fade/);
});

test('v0.7.6 loudness filter includes 4x oversampled alimiter ceiling and global fade-out', () => {
  const filter = buildLoudnessFilter({
    targetLufs: -16.0,
    measured: {
      input_i: -13.5,
      input_tp: -0.2,
      input_lra: 8.0,
      input_thresh: -24.0,
      target_offset: 0.0,
    },
    durationSec: 10.0,
    fadeOutSec: 0.3,
  });
  assert.match(filter, /aresample=192000,alimiter=limit=0\.794/);
  assert.match(filter, /afade=t=out:st=9\.700:d=0\.300:curve=exp/);

  // Out-of-range measured_I > 0 must fall back to safe 1-pass loudnorm (no FFmpeg crash).
  const safe = buildLoudnessFilter({
    targetLufs: -16.0,
    measured: {
      input_i: 0.55,
      input_tp: 2.1,
      input_lra: 4.0,
      input_thresh: -10.0,
      target_offset: -16.55,
    },
    durationSec: 6.0,
    fadeOutSec: 0.4,
  });
  assert.doesNotMatch(safe, /measured_I=0\.55/);
  assert.match(safe, /loudnorm=I=-16:TP=-1\.5:LRA=11/);
});

test('v0.7.6 buildPreviewShotTimes keeps all 12 frames for around strips', () => {
  const around = Array.from({ length: 12 }, (_, i) => Number((2.0 + i * 0.033).toFixed(3)));
  const times = buildPreviewShotTimes({
    durationSec: 5.0,
    is3d: false,
    previewAt: around,
  });
  assert.equal(times.length, 12);
});

test('v0.7.6 soundbeds support fadeIn, fadeOut, and loop=false', () => {
  const plan = buildSoundbedsFilterComplex(
    [
      {
        src: 'bed.wav',
        start: 1.0,
        end: 5.0,
        fadeIn: 0.2,
        fadeOut: 0.6,
        volume: 0.5,
        loop: false,
      },
    ],
    [{ id: 's1', startSec: 0, durationSec: 10 }],
  );
  assert.ok(plan);
  assert.equal(plan.inputs.includes('-stream_loop'), false);
  assert.match(plan.filterComplex, /afade=t=in:st=0:d=0\.20/);
  assert.match(plan.filterComplex, /afade=t=out/);
});

test('v0.7.6 audit-mp4 parses blackdetect segments and flags true peak > -1.0 dBTP', () => {
  const black = parseBlackDetect(
    '[blackdetect @ 0x1] black_start:1.25 black_end:1.80 black_duration:0.55\n',
  );
  assert.equal(black.blackSegments.length, 1);
  assert.equal(black.blackSegments[0].startSec, 1.25);
  assert.equal(black.blackSegments[0].endSec, 1.8);
  assert.equal(black.blackSegments[0].durationSec, 0.55);
  assert.equal(black.warnings[0]?.code, 'BLACK_GAP_DETECTED');

  const ebu = parseEbur128('I: -14.2 LUFS\nTrue peak:\n  Peak: -0.4 dBFS\n');
  assert.equal(ebu.loudnessLufs, -14.2);
  assert.equal(ebu.truePeakDb, -0.4);
  assert.equal(ebu.warnings[0]?.code, 'AUDIO_TRUE_PEAK_HIGH');
});

test('whole-film cache key is deterministic and sensitive to all render inputs', () => {
  const base = {
    profile: 'production',
    encoder: 'libx264',
    width: 1920,
    height: 1080,
    fps: 30,
    scenes: ['abc:dissolve', 'def:cut'],
    hasMasterAudio: false,
    masterAudioSig: '',
    musicSig: 'm.wav:100:1',
    musicVol: 0.2,
    soundbedsSigs: [],
    sfxSigs: ['hit.wav:50:1'],
    loudness: -16,
    fadeOutSec: 0.3,
    credits: [],
  };
  const k1 = computeWholeFilmCacheKey(base);
  const k2 = computeWholeFilmCacheKey({ ...base });
  assert.equal(k1, k2);
  assert.equal(k1.length, 16);
  assert.notEqual(k1, computeWholeFilmCacheKey({ ...base, scenes: ['abc:dissolve', 'xyz:cut'] }));
  assert.notEqual(k1, computeWholeFilmCacheKey({ ...base, loudness: -14 }));
  assert.notEqual(k1, computeWholeFilmCacheKey({ ...base, fadeOutSec: 0.5 }));
  assert.notEqual(k1, computeWholeFilmCacheKey({ ...base, musicVol: 0.3 }));
  assert.notEqual(k1, computeWholeFilmCacheKey({ ...base, sfxSigs: ['other.wav:50:1'] }));
});

test('pruneCacheLru removes stale film-*.mp4 while preserving pinned film stem', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-film-cache-'));
  try {
    const oldFilm = path.join(dir, 'film-old.mp4');
    const pinFilm = path.join(dir, 'film-keep.mp4');
    fs.writeFileSync(oldFilm, Buffer.alloc(1024 * 600, 1));
    fs.writeFileSync(pinFilm, Buffer.alloc(1024 * 600, 2));
    const now = Date.now() / 1000;
    fs.utimesSync(oldFilm, now - 100, now - 100);
    fs.utimesSync(pinFilm, now, now);
    pruneCacheLru(dir, 1, new Set(['film-keep']));
    assert.equal(fs.existsSync(oldFilm), false);
    assert.equal(fs.existsSync(pinFilm), true);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
