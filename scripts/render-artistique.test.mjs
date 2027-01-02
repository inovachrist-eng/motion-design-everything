import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  buildPreviewShotTimes,
  buildSceneAudioPlan,
  buildWholeFilmAudioMixPlan,
  nextScene,
  parseEbur128Lufs,
  renameWhenFree,
} from './render-artistique.mjs';

const held = (code) => Object.assign(new Error(code), { code });

test('a file held for a moment does not stop a render', () => {
  let tries = 0;
  renameWhenFree('a', 'b', 5000, () => { tries += 1; if (tries < 3) throw held('EBUSY'); });
  assert.equal(tries, 3);
});

test('a file held for good, or a missing one, is still a failure', () => {
  assert.throws(() => renameWhenFree('a', 'b', 150, () => { throw held('EBUSY'); }), /EBUSY/);
  let tries = 0;
  assert.throws(() => renameWhenFree('a', 'b', 5000, () => { tries += 1; throw held('ENOENT'); }), /ENOENT/);
  assert.equal(tries, 1);
});

test('one scene of the 3D engine at a time, a scene of the page beside it', () => {
  const engine = (s) => s.startsWith('3d');
  const queue = ['3d-1', '3d-2', 'page-1', 'page-2'];
  assert.equal(nextScene(queue, false, engine), '3d-1');
  assert.equal(nextScene(queue, true, engine), 'page-1');
  assert.equal(nextScene(queue, true, engine), 'page-2');
  assert.equal(nextScene(queue, true, engine), undefined);
  assert.deepEqual(queue, ['3d-2']);
  assert.equal(nextScene(queue, false, engine), '3d-2');
  assert.equal(nextScene(queue, false, engine), undefined);
});

test('buildPreviewShotTimes merges previewPct and cues, deduplicates within 0.12s, and caps at 6', () => {
  const times = buildPreviewShotTimes({
    durationSec: 10,
    is3d: false,
    previewPct: [15, 50, 90],
    cues: [{ atSec: 1.55 }, { atSec: 3.2 }, { atSec: 6.4 }, { atSec: 7.5 }, { atSec: 9.8 }, { atSec: 12.0 }],
  });
  assert.deepEqual(times, [1.5, 3.2, 5.0, 6.4, 7.5, 9.0]);
  const explicit = buildPreviewShotTimes({
    durationSec: 5,
    previewAt: [4.2, 1.0, 6.0],
    cues: [{ atSec: 2.0 }],
  });
  assert.deepEqual(explicit, [1.0, 4.2]);
});

test('parseEbur128Lufs reads integrated LUFS from FFmpeg stderr', () => {
  assert.equal(parseEbur128Lufs('[Parsed_ebur128_0] Summary:\n  I:         -18.4 LUFS\n'), -18.4);
  assert.equal(parseEbur128Lufs('no loudness info'), null);
});

test('buildSceneAudioPlan does not crush silences with per-scene loudnorm', () => {
  const plan = buildSceneAudioPlan({
    narrationMode: 'voiceover',
    voicePath: 'voice.mp3',
    durationSec: 4,
  });
  assert.equal(plan.filterComplex.includes('loudnorm'), false);
});

test('buildWholeFilmAudioMixPlan allows audioTrack, music, soundbeds, and cues with pitch/volume to coexist', () => {
  const plan = buildWholeFilmAudioMixPlan({
    mainAudioInputIdx: 1,
    padMain: true,
    musicPath: 'music.mp3',
    musicVolume: 0.12,
    soundbeds: [{ fromScene: 's1', toScene: 's2', src: 'bed.mp3', volume: 0.1, fadeSec: 0.5 }],
    sceneTimings: [{ id: 's1', startSec: 0, durationSec: 4 }, { id: 's2', startSec: 4, durationSec: 4 }],
    sfxEvents: [
      { file: 'hit.wav', timeSec: 1.5, volumeDb: -6, volume: -6, pitch: 0.8 },
      { file: 'hit.wav', timeSec: 3.0, volumeDb: -3, volume: 0.7, pitch: 1.25 },
    ],
    nextInputIdx: 2,
  });
  assert.ok(plan);
  assert.match(plan.filterComplex, /wf_main_pad/);
  assert.match(plan.filterComplex, /wf_mus/);
  assert.match(plan.filterComplex, /wf_beds/);
  assert.match(plan.filterComplex, /asetrate=48000\*0\.8000,aresample=48000/);
  assert.match(plan.filterComplex, /volume=-6\.00dB/);
  assert.match(plan.filterComplex, /asetrate=48000\*1\.2500,aresample=48000/);
  assert.match(plan.filterComplex, /volume=0\.7000/);
  assert.match(plan.filterComplex, /amix=inputs=5:duration=first:normalize=0\[aout\]/);
});
