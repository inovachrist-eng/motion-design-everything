import fs from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import {
  compileAudioEventsToTracks,
  compileSceneHtml,
  evaluateTimelineAt,
  layoutToSceneGraph,
  moveTrack,
  patchSceneElement,
  runStaticQa,
  upsertKeyframe,
} from './index.ts';
import type { MdeProjectSpec } from './types.ts';

describe('MDE v5 Agent-First Composition Engine (Scenarios 1, 2, 4, 5, 6)', () => {
  it('Scenario 1: renders a free-form Scene Graph composition without predefined layouts', () => {
    const html = compileSceneHtml(
      {
        id: 'free-intro',
        title: 'Free Composition',
        voiceover: 'Présentation libre.',
        composition: {
          width: 1920,
          height: 1080,
          background: '#090B12',
          elements: [
            { id: 'bg-video', type: 'video', source: 'https://example.com/bg.mp4', transform: { x: 0, y: 0, width: 1920, height: 1080, zIndex: 1 } },
            {
              id: 'hero-group',
              type: 'group',
              transform: { x: 100, y: 120, zIndex: 10 },
              children: [
                { id: 'main-title', type: 'text', content: 'L évolution du CSS', transform: { x: 0, y: 0, width: 1200, height: 120 } },
              ],
            },
          ],
        },
        timeline: {
          duration: 6,
          fps: 30,
          tracks: [
            {
              target: 'main-title',
              animations: [
                { property: 'opacity', keyframes: [{ time: 0, value: 0 }, { time: 1, value: 1, easing: 'easeOut' }] },
              ],
            },
          ],
        },
      },
      { theme: 'dark-studio', format: '16:9', durationSec: 6, sceneIndex: 0, totalScenes: 1, tailwindCss: '', gsapPath: '' },
    );

    expect(html).toContain('data-node-id="bg-video"');
    expect(html).toContain('data-node-id="hero-group"');
    expect(html).toContain('data-node-id="main-title"');
    expect(html).toContain('applyTimelineToDom');
  });

  it('Scenario 2: evaluates Timeline deterministically and supports moveTrack + upsertKeyframe', () => {
    let tl = {
      duration: 8,
      fps: 30,
      tracks: [
        {
          target: 'main-title',
          startTime: 0,
          endTime: 6,
          animations: [
            { property: 'opacity' as const, keyframes: [{ time: 0, value: 0 }, { time: 2, value: 1, easing: 'linear' as const }] },
          ],
        },
      ],
    };

    expect(evaluateTimelineAt(tl, 1)['main-title'].props.opacity).toBe(0.5);
    tl = moveTrack(tl, 'main-title', 1);
    expect(evaluateTimelineAt(tl, 0.5)['main-title'].visible).toBe(false);
    expect(evaluateTimelineAt(tl, 2)['main-title'].props.opacity).toBe(0.5);

    tl = upsertKeyframe(tl, 'main-title', 'y', { time: 1, value: 40 });
    tl = upsertKeyframe(tl, 'main-title', 'y', { time: 3, value: 0, easing: 'linear' });
    expect(evaluateTimelineAt(tl, 2)['main-title'].props.y).toBe(20);
  });

  it('Scenario 4: compiles narration audio.segments[].events[] into deterministic Timeline tracks', () => {
    const { tracks, markers } = compileAudioEventsToTracks({
      voice: 'fr-FR-HenriNeural',
      source: 'measured',
      segments: [
        {
          id: 'seg-01',
          start: 0,
          end: 3.5,
          text: 'Bienvenue dans cette présentation.',
          events: [{ time: 0.5, target: 'main-title', action: 'animate-in', duration: 0.5 }],
        },
      ],
    });

    expect(markers).toHaveLength(1);
    expect(markers[0].source).toBe('measured');
    expect(tracks).toHaveLength(1);
    const stateBefore = evaluateTimelineAt({ duration: 4, tracks }, 0.2);
    const stateAfter = evaluateTimelineAt({ duration: 4, tracks }, 1.0);
    expect(stateBefore['main-title'].props.opacity).toBe(0);
    expect(stateAfter['main-title'].props.opacity).toBe(1);
  });

  it('Scenario 5: detects off-screen element in QA and auto-corrects via patchSceneElement', () => {
    const spec: MdeProjectSpec = {
      $schema: 'mde/v5',
      scenes: [
        {
          id: 's1',
          title: 'Bounds Test',
          voiceover: 'Test.',
          composition: {
            width: 1920,
            height: 1080,
            elements: [
              { id: 'bad-title', type: 'text', content: 'Hors cadre', transform: { x: 1850, y: 100, width: 400, height: 80 } },
            ],
          },
        },
      ],
    };

    const qaBefore = runStaticQa(spec);
    expect(qaBefore.issues.some((i) => i.code === 'ELEMENT_OUT_OF_FRAME')).toBe(true);

    const { spec: fixed } = patchSceneElement(spec, 's1', 'bad-title', {
      transform: { x: 120, y: 100, width: 400, height: 80 },
    });
    const qaAfter = runStaticQa(fixed);
    expect(qaAfter.issues.some((i) => i.code === 'ELEMENT_OUT_OF_FRAME')).toBe(false);
  });

  it('Scenario 6: translates legacy MDE v4 layout project to Scene Graph without breaking compatibility', () => {
    const legacySpec: MdeProjectSpec = {
      $schema: 'mde/v4',
      title: 'Legacy CSS Documentary',
      scenes: [
        {
          id: 's01-hook',
          layout: 'cinema-title',
          title: 'L’histoire du CSS moderne',
          subtitle: 'Des feuilles globales aux design tokens.',
          voiceover: 'Souvenez-vous des fichiers CSS de cinq mille lignes.',
        },
      ],
    };
    const sg = layoutToSceneGraph(legacySpec.scenes[0], { width: 1920, height: 1080 });
    expect(sg.elements.some((e) => e.type === 'text' && e.content?.includes('CSS'))).toBe(true);
    expect(sg.width).toBe(1920);
  });

  it('renders real-time animated backgrounds and mid-scene background sequences without feTurbulence', () => {
    const html = compileSceneHtml(
      {
        id: 'bg-seq-test',
        layout: 'cinema-title',
        mood: 'oxide-rust',
        title: 'Dynamic Backgrounds',
        voiceover: 'Test.',
        background: {
          type: 'sequence',
          items: [
            { startSec: 0, type: 'mesh-aurora', color: '#090B12' },
            { startSec: 3, fadeSec: 0.8, type: 'grid-pulse', color: '#060914' },
            { startSec: 6, fadeSec: 0.6, type: 'image-kenburns', src: 'https://example.com/bg.jpg', scrim: 0.5 },
          ],
        },
      },
      { theme: 'dark-studio', format: '16:9', durationSec: 10, sceneIndex: 0, totalScenes: 1, tailwindCss: '', gsapPath: '' },
    );

    expect(html).toContain('id="art-bg-root"');
    expect(html).toContain('data-bg-type="mesh-aurora"');
    expect(html).toContain('data-bg-type="grid-pulse"');
    expect(html).toContain('data-bg-type="image-kenburns"');
    expect(html).toContain('updateBackground(t)');
    expect(html).not.toContain('feTurbulence');
  });
});
