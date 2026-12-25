import { describe, expect, it } from 'vitest';
import { buildBackgroundRuntimeJs, renderDynamicBackgroundHtml } from './backgrounds.ts';
import { resolveMdeProject } from './resolver.ts';
import { validateMdeStrict } from './validate.ts';
import {
  buildSceneAudioPlan,
  buildSoundbedsFilterComplex,
} from '../../../scripts/render-artistique.mjs';

describe('MDE v6.1 Documentary Cinema (silent, clip-audio, trimStart/playbackRate, leadIn/tail, soundbeds)', () => {
  it('validateMdeStrict allows empty voiceover on silent and clip-audio scenes and warns when clip-audio lacks source', () => {
    const report = validateMdeStrict({
      $schema: 'mde/v6',
      title: 'Documentary Test',
      direction: { theme: 'light-editorial' },
      scenes: [
        {
          id: 'broll-1',
          narrationMode: 'silent',
          title: 'Silence Dramatique',
          voiceover: '',
          durationSec: 4,
        },
        {
          id: 'clip-1',
          narrationMode: 'clip-audio',
          title: 'Interview Sans Source',
          voiceover: '',
          durationSec: 5,
        },
        {
          id: 'clip-2',
          narrationMode: 'clip-audio',
          title: 'Archive Vidéo',
          voiceover: '',
          durationSec: 5,
          background: { type: 'video', src: './archive.mp4', trimStart: 12, playbackRate: 0.75, loop: false },
        },
      ],
    });
    expect(report.ok).toBe(true);
    expect(report.issues.some((i) => i.code === 'CLIP_AUDIO_SOURCE_MISSING' && i.sceneId === 'clip-1')).toBe(true);
    expect(report.issues.some((i) => i.code === 'CLIP_AUDIO_SOURCE_MISSING' && i.sceneId === 'clip-2')).toBe(false);
  });

  it('resolveMdeProject resolves clipAudio.mediaRef, inherits video bg src, and resolves soundbeds[].ref', () => {
    const ctx = resolveMdeProject(
      {
        $schema: 'mde/v6',
        title: 'DI Cinema',
        imports: {
          assets: { broll: { type: 'video', src: './broll.mp4' } },
          audio: { act1Bed: './music/act1.mp3' },
        },
        direction: {
          soundbeds: [{ fromScene: 's1', toScene: 's2', ref: 'audio.act1Bed', volume: 0.15 }],
        },
        scenes: [
          {
            id: 's1',
            narrationMode: 'clip-audio',
            title: 'B-Roll',
            voiceover: '',
            durationSec: 5,
            background: { type: 'video', mediaRef: 'assets.broll', trimStart: 4 },
          },
          {
            id: 's2',
            narrationMode: 'voiceover',
            title: 'Suite',
            voiceover: 'La narration reprend ici.',
            clipAudio: { mediaRef: 'assets.broll', volume: 0.2 },
          },
        ],
      },
      { baseDir: 'D:/fake-project', skipWebCapture: true },
    );

    expect(ctx.spec.scenes[0].clipAudio?.src).toContain('broll.mp4');
    expect(ctx.spec.scenes[0].clipAudio?.trimStart).toBe(4);
    expect(ctx.spec.scenes[1].clipAudio?.src).toContain('broll.mp4');
    expect(ctx.spec.direction?.soundbeds?.[0].src).toContain('act1.mp3');
  });

  it('backgrounds.ts emits trimStart/playbackRate/loop attributes and valid JS', () => {
    const rendered = renderDynamicBackgroundHtml(
      { type: 'video', src: './clip.mp4', trimStart: 8, playbackRate: 0.5, loop: false },
      'dark-studio',
    );
    expect(rendered.html).toContain('data-trim-start="8"');
    expect(rendered.html).toContain('data-playback-rate="0.5"');
    expect(rendered.html).toContain('data-loop="0"');

    const js = buildBackgroundRuntimeJs(rendered.sequenceMeta, 6);
    expect(js).toContain('dataset.trimStart');
    expect(js).toContain('dataset.playbackRate');
    expect(() => new Function(js)).not.toThrow();
  });

  it('buildSceneAudioPlan handles silent, clip-audio, voiceover leadInSec, and ducked voiceover+clipAudio', () => {
    const silent = buildSceneAudioPlan({ narrationMode: 'silent', durationSec: 4 });
    expect(silent.inputs).toContain('anullsrc=r=48000:cl=stereo');

    const clipOnly = buildSceneAudioPlan({
      narrationMode: 'clip-audio',
      clipAudioPath: 'clip.mp4',
      clipTrimStart: 10,
      durationSec: 6,
    });
    expect(clipOnly.filterComplex).toContain('atrim=start=10.000:duration=6.0000');

    const voCustom = buildSceneAudioPlan({
      narrationMode: 'voiceover',
      voicePath: 'vo.mp3',
      leadInSec: 1.5,
      durationSec: 7,
    });
    expect(voCustom.filterComplex).toContain('adelay=1500|1500');

    const mixed = buildSceneAudioPlan({
      narrationMode: 'voiceover',
      voicePath: 'vo.mp3',
      clipAudioPath: 'clip.mp4',
      leadInSec: 1.0,
      durationSec: 8,
    });
    expect(mixed.filterComplex).toContain('sidechaincompress');
    expect(mixed.filterComplex).toContain('amix=inputs=2');
  });

  it('buildSoundbedsFilterComplex generates crossfaded ducked beds per act range', () => {
    const plan = buildSoundbedsFilterComplex(
      [
        { fromScene: 's1', toScene: 's2', src: 'act1.mp3', volume: 0.14, fadeSec: 1.5 },
        { fromScene: 's3', toScene: 's3', src: 'act2.mp3', volume: 0.18, fadeSec: 1.0 },
      ],
      [
        { id: 's1', startSec: 0, durationSec: 5 },
        { id: 's2', startSec: 5, durationSec: 6 },
        { id: 's3', startSec: 11, durationSec: 7 },
      ],
    );
    expect(plan).not.toBeNull();
    expect(plan!.inputs).toContain('act1.mp3');
    expect(plan!.inputs).toContain('act2.mp3');
    expect(plan!.filterComplex).toContain('adelay=11000|11000');
    expect(plan!.filterComplex).toContain('sidechaincompress');
  });
});
