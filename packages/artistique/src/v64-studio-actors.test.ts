import { describe, expect, it } from 'vitest';
import { buildDialogueTurnWindows, renderEditorialCharacterSvg } from './character-editorial-svg.ts';
import { compileSceneHtml } from './compiler.ts';
import { resolveExternalTokensAndVision } from './contracts.ts';
import { buildParallaxRuntimeJs, renderParallaxBackdropHtml } from './parallax-stage.ts';
import { buildRiveActorRuntimeJs, stepRiveActorTimeline } from './rive-actor.ts';
import { buildResolvedTokens, resolveTokenColor } from './tokens-resolver.ts';
import { validateMdeStrict } from './validate.ts';
import { generateMouthCues } from './vector-story.ts';

describe('MDE v6.4 Studio Actors, Rive Determinism, 3-Layer Parallax & Zero-Hex QA', () => {
  it('resolves semantic token roles cleanly with zero hardcoded hex required', () => {
    const tokens = buildResolvedTokens({ accent: '#C83E2B', secondary: '#2C4A6E', ink: '#181A20' });
    expect(resolveTokenColor('accent', tokens, 'ink')).toBe('#C83E2B');
    expect(resolveTokenColor('secondary', tokens, 'ink')).toBe('#2C4A6E');
    expect(resolveTokenColor(undefined, tokens, 'ink')).toBe('#181A20');
  });

  it('renders Editorial Flat Vector v3 characters with ink outlines, props, and dialogue turn windows', () => {
    const tokens = buildResolvedTokens({ accent: '#C83E2B', secondary: '#2C4A6E', ink: '#181A20', amber: '#B88A44' });
    const svg = renderEditorialCharacterSvg(
      {
        name: 'Élise',
        hairStyle: 'wavy-bun',
        outfit: 'blazer-checked',
        prop: 'coffee',
        glasses: 'round',
        paletteRole: 'secondary',
        accentRole: 'accent',
      },
      'elise-v3',
      320,
      400,
      tokens,
    );
    expect(svg).toContain('stroke="#181A20"');
    expect(svg).toContain('elise-v3-plaid');
    expect(svg).toContain('data-viseme="M"');

    const turns = buildDialogueTurnWindows(
      [
        { speaker: 'elise', text: 'Si la France avait cette dette la panique serait immédiate.', pose: 'wave' },
        { speaker: 'redactrice', text: 'Alors quelle est la recette ?', pose: 'point' },
      ],
      8,
    );
    expect(turns.length).toBe(2);
    expect(turns[0].endSec).toBeLessThanOrEqual(turns[1].startSec + 0.01);
  });

  it('stepRiveActorTimeline advances deterministically across 120 frames with pose & viseme transitions', () => {
    const mouthCues = generateMouthCues([{ text: 'Bonjour', startSec: 0.5, endSec: 1.5 }], 'elise');
    const frames = stepRiveActorTimeline({
      fps: 24,
      totalFrames: 120,
      mouthCues,
      turns: [
        { speaker: 'elise', startSec: 0, endSec: 2.5, pose: 'wave' },
        { speaker: 'economiste', startSec: 2.5, endSec: 5.0, pose: 'point' },
      ],
      speakerId: 'elise',
    });
    expect(frames.length).toBe(120);
    expect(frames[0].dt).toBeCloseTo(1 / 24, 5);
    expect(frames.some((f) => f.isTalking)).toBe(true);
    // After 2.5s (frame 65), elise is no longer the active speaker
    expect(frames[65].isTalking).toBe(false);
    expect(frames[10].poseIndex).toBe(1); // wave
    expect(frames[65].poseIndex).toBe(0); // idle

    const riveJs = buildRiveActorRuntimeJs(24);
    expect(riveJs).toContain('disposeRiveActors');
    expect(() => new Function(riveJs)).not.toThrow();
  });

  it('renders 3-layer parallax backdrop driven purely by tokens with valid JS', () => {
    const tokens = buildResolvedTokens({ accent: '#C83E2B', secondary: '#2C4A6E', ink: '#181A20', amber: '#B88A44' });
    const html = renderParallaxBackdropHtml('studio-warm', tokens);
    expect(html).toContain('data-depth="0.25"');
    expect(html).toContain('data-depth="0.65"');
    expect(html).toContain('data-depth="1.20"');
    const js = buildParallaxRuntimeJs(8, 'pan-left');
    expect(() => new Function(js)).not.toThrow();
  });

  it('validateMdeStrict blocks MDE v6.3 meta-prompt leaks and warns on hardcoded hex when tokensRef is set', () => {
    const report = validateMdeStrict({
      $schema: 'mde/v6',
      title: 'QA Strict v6.4',
      tokensRef: './tokens.mde.json',
      scenes: [
        {
          id: 's1',
          layout: 'donut-breakdown',
          title: 'Détenteurs',
          voiceover: 'Test QA.',
          content: {
            callouts: [{ text: 'MDE v6.3 • Tokyo Washi' }],
            segments: [{ label: 'BoJ', value: 41.2, color: '#C83E2B' }],
          },
        },
      ],
    });
    expect(report.ok).toBe(false);
    expect(report.issues.some((i) => i.code === 'META_PROMPT_LEAK')).toBe(true);
    expect(report.issues.some((i) => i.code === 'HARDCODED_HEX_IN_STORYBOARD')).toBe(true);
  });

  it('compileSceneHtml integrates Editorial v3, 3-layer parallax, and Rive runtime cleanly', () => {
    const html = compileSceneHtml(
      {
        id: 'cs-v3',
        layout: 'character-stage',
        characterRef: 'elise',
        backdrop: 'studio-warm',
        title: 'Studio Tokyo',
        dialogue: [{ speaker: 'elise', text: 'Bienvenue dans notre enquête.', prop: 'mic', pose: 'wave' }],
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
            name: 'Élise',
            hairStyle: 'wavy-bun',
            outfit: 'blazer-checked',
            paletteRole: 'secondary',
            accentRole: 'accent',
          },
        },
      },
    );
    expect(html).toContain('art-parallax-stage');
    expect(html).toContain('updateParallaxStage(t)');
    expect(html).toContain('updateRiveActors(t)');
    expect(() => new Function(html.match(/<script>([\s\S]*?)<\/script>/)![1])).not.toThrow();
    // Ensure resolveExternalTokensAndVision is exported and safe
    expect(typeof resolveExternalTokensAndVision).toBe('function');
  });
});
