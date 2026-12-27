import { describe, expect, it } from 'vitest';
import { compileSceneHtml } from './compiler.ts';
import { validateMdeStrict } from './validate.ts';
import { generateMouthCues } from './vector-story.ts';
import { computeAdaptiveCacheMb } from '../../../scripts/render-artistique.mjs';

describe('MDE v6.2 Vector Storytelling & Multi-Voice Suite', () => {
  it('generateMouthCues produces sorted deterministic visemes from TTS word boundaries', () => {
    const cues = generateMouthCues(
      [
        { text: 'Bonjour', startSec: 0.4, endSec: 0.9 },
        { text: 'monde', startSec: 1.0, endSec: 1.5 },
      ],
      'hero',
    );
    expect(cues.length).toBeGreaterThanOrEqual(2);
    expect(cues[0].speaker).toBe('hero');
    expect(cues.some((c) => c.viseme === 'M' || c.viseme === 'O' || c.viseme === 'A' || c.viseme === 'E')).toBe(true);
    for (let i = 1; i < cues.length; i++) {
      expect(cues[i].startSec).toBeGreaterThanOrEqual(cues[i - 1].startSec);
    }
  });

  it('compiles all 4 kinetic-text modes with valid browser JS', () => {
    for (const mode of ['word-pop', 'char-spring', 'mask-rise', 'outline-draw'] as const) {
      const html = compileSceneHtml(
        {
          id: `kt-${mode}`,
          layout: 'kinetic-text',
          kineticMode: mode,
          title: 'Vitesse Pure',
          subtitle: 'Typographie vectorielle.',
          voiceover: 'Découvrez la vitesse pure.',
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
      expect(html).toContain(`data-kinetic-mode="${mode}"`);
      expect(html).toContain('updateKineticText(t)');
      const scriptMatch = html.match(/<script>([\s\S]*?)<\/script>/);
      expect(scriptMatch).toBeTruthy();
      expect(() => new Function(scriptMatch![1])).not.toThrow();
    }
  });

  it('compiles character-stage with persistent character rig, poses, and lip-sync visemes', () => {
    const html = compileSceneHtml(
      {
        id: 'char-1',
        layout: 'character-stage',
        characterRef: 'leo',
        pose: 'wave',
        title: 'Salut !',
        voiceover: 'Bonjour à tous.',
      },
      {
        theme: 'light-editorial',
        format: '16:9',
        durationSec: 5,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'file:///gsap.min.js',
        characters: {
          leo: { id: 'leo', name: 'Léo', primaryColor: '#E85D22', voice: 'fr-FR-HenriNeural' },
        },
        timing: {
          durationSec: 2,
          sentences: [],
          words: [{ text: 'Bonjour', startSec: 0.4, endSec: 0.9 }],
        },
      },
    );
    expect(html).toContain('data-character-id="leo"');
    expect(html).toContain('data-pose="wave"');
    expect(html).toContain('data-viseme="M"');
    expect(html).toContain('updateCharacterStage(t)');
    const scriptMatch = html.match(/<script>([\s\S]*?)<\/script>/);
    expect(scriptMatch).toBeTruthy();
    expect(() => new Function(scriptMatch![1])).not.toThrow();
  });

  it('validateMdeStrict accepts multi-speaker dialogue[] without root voiceover', () => {
    const report = validateMdeStrict({
      $schema: 'mde/v6',
      title: 'Dialogue Test',
      characters: {
        hero: { id: 'hero', name: 'Héros', voice: 'fr-FR-HenriNeural' },
        guide: { id: 'guide', name: 'Guide', voice: 'fr-FR-DeniseNeural' },
      },
      scenes: [
        {
          id: 'dlg-1',
          layout: 'character-stage',
          title: 'La Rencontre',
          voiceover: '',
          dialogue: [
            { speaker: 'hero', text: 'Comment fonctionne ce moteur ?' },
            { speaker: 'guide', text: 'Il transforme quelques lignes JSON en vidéo.' },
          ],
        },
      ],
    });
    expect(report.ok).toBe(true);
  });

  it('computeAdaptiveCacheMb scales safely for 1 min, 10 min, and 30 min projects', () => {
    expect(computeAdaptiveCacheMb(60)).toBe(400);
    expect(computeAdaptiveCacheMb(600)).toBe(840);
    expect(computeAdaptiveCacheMb(1800)).toBe(2520);
    expect(computeAdaptiveCacheMb(1800, 1024)).toBe(1024);
  });
});
