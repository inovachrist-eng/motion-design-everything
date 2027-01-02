import { describe, expect, it } from 'vitest';
import { compileSceneHtml } from '../compiler.ts';
import { buildResolvedTokens } from '../tokens-resolver.ts';
import { hydrateV6ToRuntime } from '../mde-v6.ts';
import { validateMdeStrict } from '../validate.ts';

describe('MDE v7.1 Intelligent Sync, Moods, Diverging Bars & Anti-Monotony', () => {
  it('blocks SIGN_CONTRADICTION, meta-prompt "Schéma 2D", and strictSync violations', () => {
    const report = validateMdeStrict({
      $schema: 'mde/v6',
      title: 'Strict sync test',
      direction: { strictSync: true, audioTrack: './ref.wav' },
      characters: { elise: { name: 'Élise' } },
      scenes: [
        {
          id: 's1',
          layout: 'data-chart',
          title: 'NFA',
          subtitle: 'Schéma 2D des revenus',
          durationSec: 16,
          mood: 'light-editorial',
          chart: {
            type: 'bar',
            title: 'NFA',
            points: [{ label: 'France', value: 28, note: '-28 % (débiteur net)' }],
          },
          cues: [{ atSec: 0.4, action: 'reveal' }],
        },
        {
          id: 's2',
          layout: 'character-stage',
          characterRef: 'elise',
          title: 'Interview',
          durationSec: 18,
          mood: 'light-editorial',
          dialogue: [{ speaker: 'elise', text: 'Bonjour', pose: 'wave' }],
        },
      ],
    });
    expect(report.ok).toBe(false);
    const codes = new Set(report.issues.map((i) => i.code));
    expect(codes.has('SIGN_CONTRADICTION')).toBe(true);
    expect(codes.has('META_PROMPT_LEAK')).toBe(true);
    expect(codes.has('CUES_WITHOUT_TARGET')).toBe(true);
    expect(codes.has('DEAD_RHYTHM_GAP')).toBe(true);
    expect(codes.has('STATIC_CHARACTER_POSE')).toBe(true);
    expect(codes.has('VOICE_SOURCE_CONFLICT')).toBe(true);
  });

  it('lets a fast montage through with one warning, and refuses a scene that lasts nothing', () => {
    const film = (...secs: number[]) => validateMdeStrict({
      title: 'Montage',
      scenes: secs.map((durationSec, i) => ({ id: `p${i}`, layout: 'custom-tailwind', title: `Plan ${i}`, narrationMode: 'silent', durationSec, customHtml: '<div>x</div>' })),
    } as never).issues.filter((i) => /SHORT|DURATION/.test(i.code));
    expect(film(0.5, 0.5, 1, 4)).toEqual([expect.objectContaining({ severity: 'warn', code: 'NON_SPOKEN_SHORT', message: expect.stringContaining('"p0" 0.5s, "p1" 0.5s, "p2" 1s.') })]);
    expect(film(2, 4)).toEqual([]);
    expect(film(0)).toEqual([expect.objectContaining({ severity: 'error', code: 'SCENE_WITHOUT_DURATION' })]);
  });

  it('renders a true centered-zero diverging bar chart for negative values', () => {
    const html = compileSceneHtml(
      {
        id: 'nfa',
        layout: 'data-chart',
        title: 'Position extérieure nette',
        chart: {
          type: 'bar',
          title: 'NFA (% PIB)',
          unit: ' %',
          points: [
            { label: 'Japon', value: 82, note: 'Créancier net' },
            { label: 'France', value: -28, note: 'Débiteur net' },
          ],
        },
      },
      {
        theme: 'light-editorial',
        format: '16:9',
        durationSec: 14,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'gsap.js',
        palette: { canvas: '#F4EFE6', ink: '#181A20', accent: '#C83E2B' },
      },
    );
    expect(html).toContain('data-diverging="true"');
    expect(html).toContain('+82 %');
    expect(html).toContain('-28 %');
    expect(html).toContain('data-cue-target="bars[0]"');
    expect(html).toContain('data-cue-target="bars[1]"');
  });

  it('enforces genuinely distinct dark-editorial and warm-editorial token palettes', () => {
    const washi = { canvas: '#F4EFE6', ink: '#181A20', accent: '#C83E2B', cardDark: '#11151E', inkOnDark: '#F4EFE6' };
    const darkTok = buildResolvedTokens(washi, 'dark-editorial');
    const warmTok = buildResolvedTokens(washi, 'warm-editorial');
    const lightTok = buildResolvedTokens(washi, 'light-editorial');
    expect(darkTok.canvas).toBe('#11151E');
    expect(darkTok.ink).toBe('#F4EFE6');
    expect(warmTok.canvas).toBe('#ECE3D3');
    expect(lightTok.canvas).toBe('#F4EFE6');
  });

  it('hydrates unified scene.data key into legacy layout payloads cleanly', () => {
    const hydrated = hydrateV6ToRuntime({
      $schema: 'mde/v6',
      title: 'Unified data key',
      scenes: [
        {
          id: 'u1',
          layout: 'data-chart',
          title: 'Test',
          data: { type: 'bar', title: 'X', points: [{ label: 'A', value: 10 }] },
        },
      ],
    });
    expect(hydrated.scenes[0].chart?.points[0].value).toBe(10);
  });
});
