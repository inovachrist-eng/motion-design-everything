import { describe, expect, it } from 'vitest';
import {
  autoDirectMdeSpec,
  autofixMdeSpec,
  buildSceneFromIntent,
  estimateVoiceDurationSec,
  type SceneIntent,
} from './autopilot.ts';
import { getBrandIcon } from './brand-icons.ts';
import { compileSceneHtml } from './compiler.ts';
import { instantiateTemplate, listVideoTemplates, VIDEO_TEMPLATES } from './templates.ts';
import { validateMdeStrict } from './validate.ts';

describe('MDE v5.4 Small-Model Autopilot', () => {
  it('estimateVoiceDurationSec scales with spoken word count within [3.5, 14]', () => {
    expect(estimateVoiceDurationSec('Bonjour.')).toBe(3.5);
    const mid = estimateVoiceDurationSec('Voici une phrase claire de douze mots pour tester le rythme vocal.');
    expect(mid).toBeGreaterThan(5);
    expect(mid).toBeLessThan(8);
    expect(estimateVoiceDurationSec('mot '.repeat(80))).toBe(14);
  });

  it('autoDirectMdeSpec fills motion defaults and breaks monotony on 6 identical scenes', () => {
    const raw = {
      $schema: 'mde/v5',
      title: 'Monotone Draft',
      direction: { theme: 'light-editorial' as const },
      scenes: Array.from({ length: 6 }, (_, i) => ({
        id: `s${i + 1}`,
        layout: 'features' as const,
        title: `Feature ${i + 1}`,
        voiceover: `Description unique et complète de la fonctionnalité numéro ${i + 1} pour le test.`,
      })),
    };
    const { spec, applied } = autoDirectMdeSpec(raw);
    expect(applied.length).toBeGreaterThan(10);
    expect(spec.direction?.motionBlur).toBe('auto');
    expect(spec.direction?.captions).toBe(false);
    expect(spec.scenes[0].cameraMove).toBeDefined();
    expect(spec.scenes[0].motionVerb).toBe('spring-pop');
    // Anti-monotony contrast break on index 1 and 4
    expect(spec.scenes[1].mood).toBe('dark-studio');
    expect(spec.scenes[4].mood).toBe('dark-studio');
    expect(validateMdeStrict(spec).ok).toBe(true);
  });

  it('autofixMdeSpec repairs duplicate IDs/titles/voiceovers, meta leaks, electric blues, orphan imports, and density', () => {
    const broken = {
      $schema: 'mde/v5',
      title: 'Broken Small-Model Spec',
      direction: { theme: 'light-editorial' as const },
      imports: { assets: { unusedPic: { type: 'image' as const, src: './unused.jpg' } } },
      scenes: [
        {
          id: 'dup',
          layout: 'code' as const,
          title: 'TODO Placeholder Same Title',
          voiceover: 'Même voix.',
          durationSec: 2,
          background: { type: 'solid' as const, color: '#2563EB' },
        },
        {
          id: 'dup',
          layout: 'flow-diagram' as const,
          title: 'TODO Placeholder Same Title',
          voiceover: 'Même voix.',
          durationSec: 8,
        },
      ],
    };
    const { spec, fixed, report } = autofixMdeSpec(broken);
    expect(fixed.length).toBeGreaterThan(5);
    expect(report.ok).toBe(true);
    expect(spec.imports?.assets?.unusedPic).toBeUndefined();
    expect(spec.scenes[0].id).not.toBe(spec.scenes[1].id);
    expect(spec.scenes[0].title).not.toBe(spec.scenes[1].title);
    expect(spec.scenes[0].voiceover).not.toBe(spec.scenes[1].voiceover);
    expect(spec.scenes[1].cues?.length).toBeGreaterThanOrEqual(2);
  });

  it('buildSceneFromIntent builds valid compilable scenes for all 12 intents', () => {
    const intents: SceneIntent[] = [
      'title', 'story', 'features', 'stats', 'compare', 'code',
      'chart', 'flow', 'quote', '3d', 'web', 'outro',
    ];
    for (const intent of intents) {
      const scene = buildSceneFromIntent({
        intent,
        title: `Test ${intent}`,
        voiceover: `Courte explication claire pour l'intention ${intent}.`,
        items: [
          { label: 'Item A', value: '10', detail: 'Detail A', icon: 'react' },
          { label: 'Item B', value: '40', detail: 'Detail B', icon: 'rust' },
        ],
      });
      const html = compileSceneHtml(scene, {
        theme: 'mapper-editorial',
        format: '16:9',
        durationSec: scene.durationSec || 5,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'file:///gsap.min.js',
      });
      const scriptMatch = html.match(/<script>([\s\S]*?)<\/script>/);
      expect(scriptMatch).toBeTruthy();
      expect(() => new Function(scriptMatch![1])).not.toThrow();
    }
  });

  it('all 6 VIDEO_TEMPLATES pass validateMdeStrict with ok=true', () => {
    expect(VIDEO_TEMPLATES.length).toBe(6);
    expect(listVideoTemplates().length).toBe(6);
    for (const tpl of listVideoTemplates()) {
      const spec = instantiateTemplate(tpl.id, { title: `Demo ${tpl.id}`, topic: 'MDE' });
      const report = validateMdeStrict(spec);
      expect(report.ok, `Template ${tpl.id} failed: ${JSON.stringify(report.issues)}`).toBe(true);
    }
  });

  it('fuzzy brand-icon resolution resolves common small-model aliases', () => {
    expect(getBrandIcon('reactjs')?.slug).toBe('react');
    expect(getBrandIcon('postgres')?.slug).toBe('postgresql');
    expect(getBrandIcon('tailwind')?.slug).toBe('tailwindcss');
    expect(getBrandIcon('k8s')?.slug).toBe('kubernetes');
    expect(getBrandIcon('py')?.slug).toBe('python');
  });

  it('validateMdeStrict emits copy-paste fixSnippet on actionable issues', () => {
    const report = validateMdeStrict({
      $schema: 'mde/v5',
      title: 'FixSnippet Test',
      direction: { theme: 'light-editorial' },
      scenes: [
        {
          id: 's1',
          layout: 'features',
          title: 'Long Static Scene',
          voiceover: 'Un texte normal mais la scène dure longtemps sans cues.',
          durationSec: 8,
        },
      ],
    });
    const cueIssue = report.issues.find((i) => i.code === 'LONG_SCENE_MISSING_CUES');
    expect(cueIssue?.fixSnippet).toContain('"cues"');
  });
});
