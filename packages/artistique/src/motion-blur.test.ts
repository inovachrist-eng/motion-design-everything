import { describe, expect, it } from 'vitest';
import { buildBackgroundRuntimeJs } from './backgrounds.ts';
import { compileSceneHtml } from './compiler.ts';
import { buildDiagramRuntimeJs } from './diagrams.ts';
import {
  buildMotionBlurRuntimeJs,
  computeDirectionalBlurVelocity,
  resolveMotionBlurFlags,
} from './physics.ts';

describe('Lightweight Motion Blur (directional, ghosting, shader, auto)', () => {
  it('resolves flags cleanly for every declarative mode', () => {
    expect(resolveMotionBlurFlags(undefined, {})).toEqual({
      directional: false,
      ghosting: false,
      shader: false,
    });
    expect(resolveMotionBlurFlags('off', { cameraMove: 'pan-left', layout: 'flow-diagram' })).toEqual({
      directional: false,
      ghosting: false,
      shader: false,
    });
    expect(resolveMotionBlurFlags('directional', {})).toEqual({
      directional: true,
      ghosting: false,
      shader: false,
    });
    expect(resolveMotionBlurFlags('ghosting', {})).toEqual({
      directional: false,
      ghosting: true,
      shader: false,
    });
    expect(resolveMotionBlurFlags('shader', {})).toEqual({
      directional: false,
      ghosting: false,
      shader: true,
    });
    expect(
      resolveMotionBlurFlags('auto', { cameraMove: 'pan-left', motionVerb: 'snap', layout: 'flow-diagram' }),
    ).toEqual({
      directional: true,
      ghosting: true,
      shader: true,
    });
    expect(resolveMotionBlurFlags('auto', { layout: 'hero' })).toEqual({
      directional: false,
      ghosting: false,
      shader: false,
    });
  });

  it('computes deterministic velocity that decays to zero after settle', () => {
    const panEarly = computeDirectionalBlurVelocity(0.05, { cameraMove: 'pan-left' });
    expect(panEarly.vx).toBeGreaterThan(5);
    expect(panEarly.vy).toBe(0);

    const snapEarly = computeDirectionalBlurVelocity(0.06, { motionVerb: 'snap' });
    expect(snapEarly.vy).toBeGreaterThan(1);

    expect(computeDirectionalBlurVelocity(0, { cameraMove: 'pan-left' })).toEqual({ vx: 0, vy: 0 });
    expect(computeDirectionalBlurVelocity(1.5, { cameraMove: 'pan-left', motionVerb: 'snap' })).toEqual({
      vx: 0,
      vy: 0,
    });
  });

  it('emits syntactically valid JS for blur, background shader, and diagram ghosting runtimes', () => {
    const blurJs = buildMotionBlurRuntimeJs({
      flags: { directional: true, ghosting: true, shader: true },
      cameraMove: 'pan-left',
      motionVerb: 'spring-pop',
    });
    expect(() => new Function(blurJs)).not.toThrow();

    const bgJs = buildBackgroundRuntimeJs([{ startSec: 0, fadeSec: 0 }], 6);
    expect(bgJs).toContain('u_blurDir');
    expect(() => new Function(bgJs)).not.toThrow();

    const diagJs = buildDiagramRuntimeJs(6, true);
    expect(diagJs).toContain('const diagGhosting = true;');
    expect(() => new Function(diagJs)).not.toThrow();
  });

  it('compileSceneHtml integrates SVG filter, ghosts, shader uniform, and valid script in auto mode', () => {
    const html = compileSceneHtml(
      {
        id: 'blur-auto-test',
        layout: 'flow-diagram',
        title: 'Motion Blur Auto',
        voiceover: 'Test lightweight motion blur.',
        cameraMove: 'pan-left',
        motionVerb: 'spring-pop',
        motionBlur: 'auto',
        background: { type: 'grain-gradient', colors: ['#0A0A0B', '#2563EB', '#38BDF8'] },
        flowDiagram: {
          sources: [{ id: 's1', label: 'A' }, { id: 's2', label: 'B' }],
          target: { id: 't1', label: 'Target' },
        },
      },
      {
        theme: 'mapper-editorial',
        format: '16:9',
        durationSec: 5,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'file:///gsap.min.js',
      },
    );

    expect(html).toContain('id="mde-motion-blur"');
    expect(html).toContain('art-packet-ghost');
    expect(html).toContain('u_blurDir');
    expect(html).toContain('updateMotionBlur(t);');
    expect(html.indexOf('updateMotionBlur(t);')).toBeLessThan(html.indexOf('updateBackground(t);'));

    const scriptMatch = html.match(/<script>([\s\S]*?)<\/script>/);
    expect(scriptMatch).toBeTruthy();
    expect(() => new Function(scriptMatch![1])).not.toThrow();
  });
});
