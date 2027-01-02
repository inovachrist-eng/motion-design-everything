import { describe, expect, it } from 'vitest';
import { compileSceneHtml } from './compiler.ts';
import { getStylePack } from './style-packs.ts';

describe('MDE v6.3 Editorial Vector & Documentary Coexistence', () => {
  it('registers tokyo-washi-econ style pack with Shippori Mincho and kurenai palette', () => {
    const pack = getStylePack('tokyo-washi-econ');
    expect(pack).toBeDefined();
    expect(pack!.typography.display).toBe('Shippori Mincho');
    expect(pack!.typography.mono).toBe('IBM Plex Mono');
    expect(pack!.colors.canvas).toBe('#F4EFE6');
    expect(pack!.colors.accent).toBe('#C83E2B');
  });

  it('compiles character-stage v2 with hair/glasses/outfit, studio-warm backdrop, and 2-character dialogue', () => {
    const html = compileSceneHtml(
      {
        id: 'cs-v2',
        layout: 'character-stage',
        characterRef: 'elise',
        secondaryCharacterRef: 'economiste',
        pose: 'wave',
        title: 'Pourquoi la dette japonaise tient ?',
        voiceover: '',
        dialogue: [
          { speaker: 'elise', text: 'Comment le Japon finance-t-il tout ça ?' },
          { speaker: 'economiste', text: 'Parce que la dette est surtout détenue localement.' },
        ],
      },
      {
        theme: 'light-editorial',
        format: '16:9',
        durationSec: 6,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'file:///gsap.min.js',
        characters: {
          elise: {
            id: 'elise',
            name: 'Élise',
            hairStyle: 'wavy',
            outfit: 'denim-jacket',
            primaryColor: '#2C4A6E',
            backdrop: 'studio-warm',
          },
          economiste: {
            id: 'economiste',
            name: 'Économiste',
            hairStyle: 'short',
            glasses: 'round',
            beard: true,
            outfit: 'blazer-tie',
            primaryColor: '#4B5563',
            backdrop: 'tokyo-office',
          },
        },
      },
    );
    expect(html).toContain('art-character-rig');
    expect(html).toContain('art-character-rig-2');
    expect(html).toContain('data-parallax-mode="studio-warm"');
    expect(html).toContain('data-depth="0.25"');
    const scriptMatch = html.match(/<script>([\s\S]*?)<\/script>/);
    expect(scriptMatch).toBeTruthy();
    expect(() => new Function(scriptMatch![1])).not.toThrow();
  });

  it('compiles video-overlay-card (archive-frame + fullscreen) and donut-breakdown with valid JS', () => {
    const archiveHtml = compileSceneHtml(
      {
        id: 'vo-arch',
        layout: 'video-overlay-card',
        title: '1990 : la bulle éclate',
        voiceover: 'En 1990, la bulle japonaise éclate brutalement.',
        content: {
          frameMode: 'archive-frame',
          yearBadge: '1990',
          videoSrc: 'file:///archive.mp4',
          callouts: [{ text: 'Crise immobilière', tone: 'accent' }],
          trendLine: 'down',
        },
      },
      {
        theme: 'light-editorial',
        format: '16:9',
        durationSec: 6,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'file:///gsap.min.js',
      },
    );
    expect(archiveHtml).toContain('data-vo-mode="archive-frame"');
    expect(archiveHtml).toContain('updateVideoOverlay(t)');
    expect(() => new Function(archiveHtml.match(/<script>([\s\S]*?)<\/script>/)![1])).not.toThrow();

    const donutHtml = compileSceneHtml(
      {
        id: 'dn-1',
        layout: 'donut-breakdown',
        title: 'Les détenteurs de la dette',
        voiceover: 'Plus de quarante pour cent est détenu par la banque centrale.',
        content: {
          centerValue: '41,2%',
          centerLabel: 'Banque centrale',
          segments: [
            { label: 'Banque centrale', value: 41.2, color: '#181A20' },
            { label: 'Banques', value: 17.8, color: '#C83E2B' },
          ],
        },
      },
      {
        theme: 'light-editorial',
        format: '16:9',
        durationSec: 6,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'file:///gsap.min.js',
      },
    );
    expect(donutHtml).toContain('art-donut-seg');
    expect(donutHtml).toContain('updateDonutBreakdown(t)');
    expect(() => new Function(donutHtml.match(/<script>([\s\S]*?)<\/script>/)![1])).not.toThrow();
  });
});
