import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {
  buildMs2dFrameSpec,
  buildPreviewShotTimes,
  buildSoundbedsFilterComplex,
  buildLoudnessFilter,
  buildXfadeBatchFilter,
  canRenderScenePureRust2D,
  clearRenderCheckpoint,
  computeWholeFilmCacheKey,
  findMs2dBinary,
  loadRenderCheckpoint,
  planConcatGroups,
  pruneCacheLru,
  saveRenderCheckpoint,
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

test('canRenderScenePureRust2D accepts strictly declarative text/shape/mask/image scenes', () => {
  const pureScene = {
    background: '#0b0f19',
    layers: [
      {
        kind: 'shape',
        shape: 'rect',
        x: 40,
        y: 40,
        width: 400,
        height: 200,
        radius: 16,
        fill: '#111827',
        stroke: '#3b82f6',
        strokeWidth: 2,
        points: [],
      },
      {
        kind: 'mask',
        shape: 'circle',
        x: 200,
        y: 200,
        radius: 120,
        from: 0.5,
        to: 4.0,
        children: [
          {
            kind: 'image',
            path: 'assets/logo.png',
            x: 100,
            y: 100,
            width: 200,
            height: 200,
            flipX: true,
          },
          {
            kind: 'text',
            content: 'Hello Rust 2D',
            x: 200,
            y: 200,
            size: 48,
            color: '#fff',
            weight: 700,
            align: 'center',
            from: 1.0,
            to: 3.0,
          },
        ],
      },
      {
        kind: 'shape',
        shape: 'path',
        x: 0,
        y: 0,
        stroke: '#10b981',
        points: [[0, 0], [100, 50], [200, 10]],
      },
    ],
  };
  assert.equal(canRenderScenePureRust2D(pureScene), true);
  assert.equal(canRenderScenePureRust2D({ background: { type: 'solid', color: '#000000' }, layers: [{ kind: 'text', content: 'Hi', x: 0, y: 0 }] }), true);
});

test('canRenderScenePureRust2D rejects TSX/HTML, 3D/HDR, unsupported kinds, shaders, and empty scenes', () => {
  assert.equal(canRenderScenePureRust2D(null), false);
  assert.equal(canRenderScenePureRust2D({}), false);
  assert.equal(canRenderScenePureRust2D({ layers: [] }), false);
  assert.equal(canRenderScenePureRust2D({ customHtml: '<div>hi</div>', layers: [{ kind: 'text', content: 'x' }] }), false);
  assert.equal(canRenderScenePureRust2D({ customHtmlRef: './scene.tsx', layers: [{ kind: 'text', content: 'x' }] }), false);
  assert.equal(canRenderScenePureRust2D({ use: './hero.tsx', layers: [{ kind: 'text', content: 'x' }] }), false);
  assert.equal(canRenderScenePureRust2D({ layers: [{ use: 'scene-3d', props: { lieu: 'temple' } }] }), false);
  assert.equal(canRenderScenePureRust2D({ layers: [{ use: 'scene-hdr', props: {} }] }), false);
  assert.equal(canRenderScenePureRust2D({ layout: 'spatial-3d', layers: [{ kind: 'text', content: 'x' }] }), false);
  assert.equal(canRenderScenePureRust2D({ layers: [{ kind: 'video', src: 'a.mp4' }] }), false);
  assert.equal(canRenderScenePureRust2D({ layers: [{ kind: 'text', content: 'x', shader: 'glow' }] }), false);
  assert.equal(canRenderScenePureRust2D({ layers: [{ kind: 'image', path: 'assets/photo.jpg', x: 0, y: 0, width: 10, height: 10 }] }), false);
  assert.equal(canRenderScenePureRust2D({ layers: [{ kind: 'mask', shape: 'rect', children: [{ kind: 'html', content: '<p>no</p>' }] }] }), false);
  assert.equal(canRenderScenePureRust2D({ background: 'linear-gradient(red, blue)', layers: [{ kind: 'text', content: 'x' }] }), false);
});

test('buildMs2dFrameSpec matches crates/ms-2d Scene2D schema and filters [from, to] windows', () => {
  const scene = {
    background: '#101820',
    layers: [
      {
        kind: 'shape',
        shape: 'rect',
        x: 10,
        y: 20,
        width: 300,
        height: 150,
        radius: 8,
        fill: '#ff5500',
        stroke: '#ffffff',
        strokeWidth: 3,
        opacity: 0.85,
        from: 0,
        to: 5,
      },
      {
        kind: 'text',
        content: 'Early',
        x: 40,
        y: 60,
        size: 32,
        color: '#ffffff',
        weight: 600,
        maxWidth: 400,
        from: 0,
        to: 1,
      },
      {
        kind: 'mask',
        shape: 'rect',
        x: 0,
        y: 0,
        width: 1280,
        height: 720,
        from: 1,
        to: 4,
        children: [
          {
            kind: 'text',
            content: 'Visible at t=2',
            x: 640,
            y: 360,
            align: 'center',
            from: 1.5,
            to: 2.5,
          },
          {
            kind: 'image',
            path: 'assets/card.png',
            x: 50,
            y: 50,
            width: 200,
            height: 100,
            flipX: true,
            from: 3.0,
            to: 4.0,
          },
        ],
      },
    ],
  };

  const frameAt2 = buildMs2dFrameSpec(scene, 2.0, { width: 1280, height: 720 });
  assert.equal(frameAt2.width, 1280);
  assert.equal(frameAt2.height, 720);
  assert.equal(frameAt2.background, '#101820');
  assert.equal(frameAt2.layers.length, 2);

  assert.deepEqual(frameAt2.layers[0], {
    kind: 'shape',
    shape: 'rect',
    x: 10,
    y: 20,
    width: 300,
    height: 150,
    radius: 8,
    fill: '#ff5500',
    stroke: '#ffffff',
    stroke_width: 3,
    opacity: 0.85,
    from: 0,
    to: 5,
    rotate: 0,
    scale: 1,
    points: [],
  });

  assert.equal(frameAt2.layers[1].kind, 'mask');
  assert.equal(frameAt2.layers[1].children.length, 1);
  assert.deepEqual(frameAt2.layers[1].children[0], {
    kind: 'text',
    content: 'Visible at t=2',
    x: 640,
    y: 360,
    size: 48,
    color: '#ffffff',
    weight: 400,
    font: null,
    align: 'center',
    opacity: 1,
    from: 1.5,
    to: 2.5,
    scale: 1,
    rotate: 0,
    max_width: null,
  });

  const frameAt3_5 = buildMs2dFrameSpec(scene, 3.5, { width: 1280, height: 720 });
  assert.equal(frameAt3_5.layers[1].children.length, 1);
  assert.deepEqual(frameAt3_5.layers[1].children[0], {
    kind: 'image',
    path: 'assets/card.png',
    x: 50,
    y: 50,
    width: 200,
    height: 100,
    opacity: 1,
    rotate: 0,
    scale: 1,
    flip_x: true,
    from: 3,
    to: 4,
  });

  // Unfiltered when t is omitted
  const all = buildMs2dFrameSpec(scene, undefined, { width: 640, height: 360 });
  assert.equal(all.layers.length, 3);
  assert.equal(all.layers[1].max_width, 400);
});

test('findMs2dBinary discovers target/release/ms-2d(.exe) when present', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-ms2d-bin-'));
  const prevEnv = process.env.MDE_MS_2D;
  try {
    delete process.env.MDE_MS_2D;
    assert.equal(findMs2dBinary(dir), null);
    const exe = process.platform === 'win32' ? 'ms-2d.exe' : 'ms-2d';
    const rel = path.join(dir, 'target', 'release', exe);
    fs.mkdirSync(path.dirname(rel), { recursive: true });
    fs.writeFileSync(rel, '');
    assert.equal(findMs2dBinary(dir), rel);
  } finally {
    if (prevEnv === undefined) delete process.env.MDE_MS_2D;
    else process.env.MDE_MS_2D = prevEnv;
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('planConcatGroups handles all-cut, all-xfade, mixed cut+dissolve, and edge cases', () => {
  assert.deepEqual(planConcatGroups([]), []);

  const single = [{ id: 's0', scene: { transition: { type: 'dissolve', duration: 0.4 } } }];
  assert.deepEqual(planConcatGroups(single), [{ mode: 'copy', jobs: single, startIndex: 0 }]);

  // All-cut -> single lossless -c copy batch
  const allCutJobs = ['a', 'b', 'c', 'd'].map((id) => ({ id, scene: { transition: { type: 'cut', duration: 0 } } }));
  const allCut = planConcatGroups(allCutJobs, [null, 'cut', { type: 'cut' }, { type: 'cut', duration: 0 }]);
  assert.equal(allCut.length, 1);
  assert.equal(allCut[0].mode, 'copy');
  assert.deepEqual(allCut[0].jobs.map((j) => j.id), ['a', 'b', 'c', 'd']);

  // All-xfade -> single xfade batch
  const allXfadeJobs = ['a', 'b', 'c'].map((id) => ({ id, scene: { transition: { type: 'dissolve', duration: 0.4 } } }));
  const allXfade = planConcatGroups(allXfadeJobs);
  assert.equal(allXfade.length, 1);
  assert.equal(allXfade[0].mode, 'xfade');
  assert.deepEqual(allXfade[0].jobs.map((j) => j.id), ['a', 'b', 'c']);

  // Mixed cut + dissolve -> preserves exact xfade boundary without duplicating scenes
  const mixedJobs = ['a', 'b', 'c', 'd', 'e'].map((id) => ({ id, scene: {} }));
  const mixed = planConcatGroups(mixedJobs, [
    null,
    'cut',
    { type: 'dissolve', duration: 0.4 },
    'cut',
    'cut',
  ]);
  assert.deepEqual(
    mixed.map((g) => ({ mode: g.mode, startIndex: g.startIndex, ids: g.jobs.map((j) => j.id) })),
    [
      { mode: 'copy', startIndex: 0, ids: ['a'] },
      { mode: 'xfade', startIndex: 1, ids: ['b', 'c'] },
      { mode: 'copy', startIndex: 3, ids: ['d', 'e'] },
    ],
  );
  // Every scene appears exactly once in original order.
  assert.deepEqual(mixed.flatMap((g) => g.jobs.map((j) => j.id)), ['a', 'b', 'c', 'd', 'e']);
});

test('render checkpoints support save, load, resume, filmKey/missing-MP4 invalidation, and clear', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-checkpoint-'));
  try {
    const filmKey = 'abcd1234efgh5678';
    const mp4A = path.join(dir, 'scene-a.mp4');
    const mp4B = path.join(dir, 'scene-b.mp4');
    const mp4Empty = path.join(dir, 'scene-empty.mp4');
    fs.writeFileSync(mp4A, Buffer.alloc(8192, 1));
    fs.writeFileSync(mp4B, Buffer.alloc(8192, 2));
    fs.writeFileSync(mp4Empty, Buffer.alloc(0));

    // Missing checkpoint returns empty state
    assert.deepEqual(loadRenderCheckpoint(dir, filmKey).completedScenes, {});

    // Save completed scenes and reload
    saveRenderCheckpoint(dir, filmKey, {
      keyA: { sceneId: 's1', mp4Path: mp4A, size: 8192 },
      keyB: { sceneId: 's2', mp4Path: mp4B, size: 8192 },
      keyEmpty: { sceneId: 's3', mp4Path: mp4Empty, size: 0 },
    });
    const loaded = loadRenderCheckpoint(dir, filmKey);
    assert.equal(loaded.filmKey, filmKey);
    assert.ok(loaded.completedScenes.keyA);
    assert.ok(loaded.completedScenes.keyB);
    assert.equal(loaded.completedScenes.keyEmpty, undefined);

    // Mismatched filmKey invalidates checkpoint
    assert.deepEqual(loadRenderCheckpoint(dir, 'different-key').completedScenes, {});

    // Deleted scene MP4 is dropped on load while intact scenes stay resumable
    fs.unlinkSync(mp4A);
    const afterDelete = loadRenderCheckpoint(dir, filmKey);
    assert.equal(afterDelete.completedScenes.keyA, undefined);
    assert.ok(afterDelete.completedScenes.keyB);

    // Corrupt JSON returns empty state cleanly
    fs.writeFileSync(path.join(dir, `checkpoint-${filmKey}.json`), '{not-json', 'utf8');
    assert.deepEqual(loadRenderCheckpoint(dir, filmKey).completedScenes, {});

    // clearRenderCheckpoint removes the file and returns false when already absent
    saveRenderCheckpoint(dir, filmKey, { keyB: { sceneId: 's2', mp4Path: mp4B, size: 8192 } });
    assert.equal(clearRenderCheckpoint(dir, filmKey), true);
    assert.equal(clearRenderCheckpoint(dir, filmKey), false);
    assert.equal(fs.existsSync(path.join(dir, `checkpoint-${filmKey}.json`)), false);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('0.7.7 ms-2d fast-path accepts and maps group, anim, split, stagger_sec, corner_radius, and d', () => {
  const scene = {
    background: '#0b0f19',
    layers: [
      {
        kind: 'group',
        x: 100,
        y: 80,
        scale: 1.1,
        rotate: 3,
        opacity: 0.9,
        from: 0,
        to: 5,
        staggerSec: 0.1,
        anim: {
          x: { from: -40, to: 0, startSec: 0, durationSec: 0.6, easing: 'ease-out' },
        },
        children: [
          {
            kind: 'text',
            content: 'Hello Rust',
            x: 10,
            y: 20,
            color: '#ffffff',
            split: 'word',
            staggerSec: 0.05,
            from: 0,
            to: 0.2,
            anim: {
              opacity: { from: 0, to: 1, start_sec: 0, duration_sec: 0.4, easing: 'linear' },
            },
          },
          {
            kind: 'shape',
            shape: 'rect',
            x: 0,
            y: 40,
            width: 240,
            height: 80,
            cornerRadius: 16,
            fill: '#3b82f6',
            anim: {
              scale: { from: 0.9, to: 1, durationSec: 0.5, easing: 'spring' },
            },
          },
          {
            kind: 'shape',
            shape: 'path',
            x: 0,
            y: 140,
            d: 'M 0 0 L 100 0 L 50 80 Z',
            stroke: '#10b981',
          },
          {
            kind: 'image',
            path: 'assets/icon.png',
            x: 20,
            y: 20,
            width: 64,
            height: 64,
            anim: {
              rotate: { from: -10, to: 0, startSec: 0.1, durationSec: 0.3 },
            },
          },
        ],
      },
    ],
  };

  assert.equal(canRenderScenePureRust2D(scene), true);

  // Reject invalid split mode, invalid anim track, non-string SVG path data, and invalid nested child
  assert.equal(
    canRenderScenePureRust2D({ layers: [{ kind: 'text', content: 'x', split: 'paragraph' }] }),
    false,
  );
  assert.equal(
    canRenderScenePureRust2D({ layers: [{ kind: 'shape', shape: 'path', d: 123 }] }),
    false,
  );
  assert.equal(
    canRenderScenePureRust2D({ layers: [{ kind: 'group', anim: { bogus: { from: 0, to: 1 } } }] }),
    false,
  );
  assert.equal(
    canRenderScenePureRust2D({ layers: [{ kind: 'group', anim: { x: { from: 'bad', to: 1 } } }] }),
    false,
  );
  assert.equal(
    canRenderScenePureRust2D({ layers: [{ kind: 'group', children: [{ kind: 'video', src: 'a.mp4' }] }] }),
    false,
  );

  // At t=0.5, the staggered group keeps ALL children so ms-2d preserves exact stagger indices.
  const spec = buildMs2dFrameSpec(scene, 0.5, { width: 1280, height: 720 });
  assert.equal(spec.layers.length, 1);
  const group = spec.layers[0];
  assert.equal(group.kind, 'group');
  assert.equal(group.stagger_sec, 0.1);
  assert.deepEqual(group.anim, {
    x: { from: -40, to: 0, start_sec: 0, duration_sec: 0.6, easing: 'ease-out' },
  });
  assert.equal(group.children.length, 4);
  assert.equal(group.children[0].split, 'word');
  assert.equal(group.children[0].stagger_sec, 0.05);
  assert.deepEqual(group.children[0].anim, {
    opacity: { from: 0, to: 1, start_sec: 0, duration_sec: 0.4, easing: 'linear' },
  });
  assert.equal(group.children[1].corner_radius, 16);
  assert.deepEqual(group.children[1].anim, {
    scale: { from: 0.9, to: 1, start_sec: 0, duration_sec: 0.5, easing: 'spring' },
  });
  assert.equal(group.children[2].d, 'M 0 0 L 100 0 L 50 80 Z');
  assert.deepEqual(group.children[3].anim, {
    rotate: { from: -10, to: 0, start_sec: 0.1, duration_sec: 0.3, easing: 'linear' },
  });
});
