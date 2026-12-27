import { describe, expect, it } from 'vitest';
import { compileSceneHtml } from '../compiler.ts';
import { createLivePropSession } from '../live-patch.ts';
import { renderMetaphorDiagramHtml } from '../metaphor-diagram.ts';
import { buildResolvedTokens } from '../tokens-resolver.ts';
import { validateMdeStrict } from '../validate.ts';
import { renderKineticTextHtml } from '../vector-story.ts';

describe('MDE v7 Oxide Hybrid & Editorial QA Fixes', () => {
  it('blocks hallucinated flowDiagram.target.subtitle and unknown metaphor-diagram kinds', () => {
    const report = validateMdeStrict({
      $schema: 'mde/v6',
      title: 'Hallucination test',
      scenes: [
        {
          id: 's1',
          layout: 'flow-diagram',
          title: 'Flow',
          voiceover: 'Test audio',
          flowDiagram: {
            sources: [{ id: 'a', label: 'A' }],
            target: { id: 't', label: 'T', subtitle: 'hallucinated' },
          },
        },
        {
          id: 's2',
          layout: 'metaphor-diagram',
          title: 'Meta',
          voiceover: 'Test audio 2',
          content: { kind: 'non-existent-kind' },
        },
      ],
    });
    expect(report.ok).toBe(false);
    expect(report.issues.some((i) => i.code === 'HALLUCINATED_FIELD')).toBe(true);
    expect(report.issues.some((i) => i.code === 'UNKNOWN_METAPHOR_KIND')).toBe(true);
  });

  it('prevents orphan French question mark in kinetic-text', () => {
    const tokens = buildResolvedTokens({ canvas: '#F4EFE6', ink: '#181A20', accent: '#C83E2B' });
    const html = renderKineticTextHtml(
      { id: 'k1', layout: 'kinetic-text', title: 'La dette japonaise est-elle magique ?', kineticMode: 'mask-rise' },
      { accentHex: tokens.accent, darkBg: tokens.surfaceDark, canvasBg: tokens.canvas, inkColor: tokens.ink, mutedColor: tokens.inkMuted, durationSec: 10, tokens },
    );
    expect(html).toContain('magique&#8239;?');
    expect(html).toContain('text-wrap:balance');
  });

  it('renders closed-circuit edge labels at 19px bold inside 216x42 pills for mobile legibility', () => {
    const tokens = buildResolvedTokens({ canvas: '#F4EFE6', ink: '#181A20', accent: '#C83E2B' });
    const html = renderMetaphorDiagramHtml(
      { id: 'm1', layout: 'metaphor-diagram', title: 'Boucle', content: { kind: 'closed-circuit' } },
      { accentHex: tokens.accent, darkBg: tokens.surfaceDark, canvasBg: tokens.canvas, inkColor: tokens.ink, mutedColor: tokens.inkMuted, durationSec: 12, tokens },
    );
    expect(html).toContain('width="216" height="42"');
    expect(html).toContain('font-size="19"');
  });

  it('uses dynamic grid columns and high-contrast ink on 3-card stats scenes', () => {
    const html = compileSceneHtml(
      {
        id: 'st1',
        layout: 'stats',
        title: 'Équation sociale',
        mood: 'dark-studio', // Should still adapt to light Washi canvas!
        stats: [
          { value: '29 %', label: 'Plus de 65 ans' },
          { value: '1,2', label: 'Fécondité' },
          { value: '≈ 25 %', label: 'Service de dette' },
        ],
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
    expect(html).toContain('grid-template-columns:repeat(3, minmax(0, 1fr))');
    expect(html).toContain('text-[#3A3730]');
    expect(html).not.toContain('scale: 1.022');
  });

  it('supports Live Prop Patching indexed by stable key (latency budget: scripts/bench-mde.mjs)', () => {
    const session = createLivePropSession({
      $schema: 'mde/v6',
      title: 'Live Test',
      scenes: [
        {
          key: 'scene.act1.intro',
          id: 's1',
          layout: 'punchline',
          title: 'Initial',
          durationSec: 10,
        },
      ],
    });
    expect(session.keyCount).toBe(1);
    const res = session.applyPatch('scene.act1.intro', 'title', 'Patched!', 2.0);
    expect(res.frameState).toBeInstanceOf(Float32Array);
    expect(res.frameState[0]).toBeGreaterThan(0.99);
    expect(Number.isFinite(res.latencyMs)).toBe(true);
    expect(session.getNode('scene.act1.intro')?.title).toBe('Patched!');
  });
});
