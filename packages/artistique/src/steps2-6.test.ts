import { describe, expect, it } from 'vitest';
import { getComponent } from '../../component-registry/src/index.ts';
import { validateMdeSpec } from '../../shared-schemas/src/index.ts';
import {
  applyTransactionalPatch,
  createStudioProject,
  defineComponent,
  evaluateCameraAt,
  evaluateTimelineAt,
  resolveConstraints,
} from './index.ts';

describe('Motion Studio Master Plan — Steps 2 to 6', () => {
  it('Step 2: validates v2 cinematic transition presets in Zod schema', () => {
    const res = validateMdeSpec({
      $schema: 'mde/v5',
      scenes: [
        { id: 's1', title: 'Intro', voiceover: 'Hello.', transition: { type: 'whip-pan-left', duration: 0.4 } },
        { id: 's2', title: 'Zoom', voiceover: 'World.', transition: { type: 'zoom-punch', duration: 0.35 } },
        { id: 's3', title: 'Glitch', voiceover: 'Oxide.', transition: { type: 'glitch-cut', duration: 0.25 } },
      ],
    });
    expect(res.ok).toBe(true);
  });

  it('Step 3: evaluates frame-based Timeline and CameraRig deterministically', () => {
    const tl = {
      fps: 30,
      durationFrames: 180,
      tracks: [
        {
          target: 'title-1',
          startFrame: 30,
          endFrame: 150,
          animations: [
            { property: 'opacity' as const, keyframes: [{ frame: 30, value: 0 }, { frame: 60, value: 1, easing: 'linear' as const }] },
          ],
        },
      ],
    };
    expect(evaluateTimelineAt(tl, 0.5)['title-1'].visible).toBe(false);
    expect(evaluateTimelineAt(tl, 1.5)['title-1'].props.opacity).toBe(0.5);

    const cam = evaluateCameraAt({ preset: 'dolly-in' }, 3, 6, 30);
    expect(cam.zoom).toBeGreaterThan(1.05);
  });

  it('Step 4: builds a project with 3-level SDK + motion presets + defineComponent()', () => {
    defineComponent({
      id: '3d-product-showcase',
      name: 'ProductShowcase3D',
      capabilities: ['camera-focus', 'rotate', 'zoom'],
      description: 'Interactive 3D product stage.',
    });
    expect(getComponent('3d-product-showcase')?.capabilities).toContain('camera-focus');

    const studio = createStudioProject({ id: 'sdk-demo', title: 'SDK Demo' });
    const scene = studio.addScene({ id: 's1', title: 'Hero', voiceover: 'Bonjour.' });
    scene.setCamera({ preset: 'orbit' });
    scene.addElement('text', { id: 't1', content: 'Hello SDK' }).animate('cinematic-reveal', { startSec: 0, durationSec: 1 });
    const spec = studio.build();

    expect(spec.scenes).toHaveLength(1);
    expect(spec.scenes[0].camera?.preset).toBe('orbit');
    expect(spec.scenes[0].timeline?.tracks[0].animations).toHaveLength(2);
  });

  it('Step 5: computes responsive split and grid layouts via Constraints Engine', () => {
    const comp = resolveConstraints(
      {
        width: 1920,
        height: 1080,
        elements: [
          { id: 'left-box', type: 'text', content: 'Title' },
          { id: 'right-box', type: 'image', source: 'x.png' },
        ],
      },
      { type: 'split', left: { elementId: 'left-box', widthPct: 45 }, right: { elementId: 'right-box' }, gap: 40, padding: 80 },
    );
    const left = comp.elements[0].transform!;
    const right = comp.elements[1].transform!;
    expect(left.x).toBe(80);
    expect(right.x).toBe((left.x as number) + (left.width as number) + 40);
  });

  it('Step 6: enforces expectedRevision in applyTransactionalPatch and provides rollback snapshot', () => {
    const base = createStudioProject({ id: 'tx-demo', title: 'TX' });
    base.addScene({ id: 's1', title: 'Intro', voiceover: 'Test.' }).addElement('text', { id: 'el-1', content: 'Old' });
    const spec0 = base.build();

    const res = applyTransactionalPatch(spec0, {
      expectedRevision: 0,
      operations: [{ op: 'update', sceneId: 's1', elementId: 'el-1', patch: { content: 'New' } }],
    });
    expect(res.revisionAfter).toBe(1);
    expect(res.spec.scenes[0].composition?.elements[0].content).toBe('New');
    expect(res.snapshotBefore.scenes[0].composition?.elements[0].content).toBe('Old');

    expect(() =>
      applyTransactionalPatch(res.spec, {
        expectedRevision: 0,
        operations: [],
      }),
    ).toThrow(/REVISION_CONFLICT/);
  });
});
