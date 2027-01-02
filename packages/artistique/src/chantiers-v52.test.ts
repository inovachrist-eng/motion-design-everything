import { describe, expect, it } from 'vitest';
import { compileSceneHtml } from './compiler.ts';
import { buildDiagramRuntimeJs, computeAnchoredBezier, computeAnchoredOrtho, renderFlowDiagramHtml } from './diagrams.ts';
import { renderArchetypeHtml } from './archetypes.ts';
import { buildPhysicsRuntimeJs, MOTION_VERBS } from './physics.ts';
import { getStylePack, listStylePacks, STYLE_PACKS } from './style-packs.ts';
import {
  parseEbur128,
  parseFreezeDetect,
  parseSilenceDetect,
} from '../../../scripts/audit-mp4.mjs';

describe('Chantier 1 — physics.ts + 10 motion verbs in compiler', () => {
  it('exposes exactly 10 motion verbs and emits valid JS for every verb', () => {
    expect(MOTION_VERBS.length).toBe(10);
    for (const meta of MOTION_VERBS) {
      const js = buildPhysicsRuntimeJs({
        verb: meta.id,
        accentHex: '#2563EB',
        canvasHex: '#F5F5F6',
        durationSec: 6,
      });
      expect(() => new Function(js)).not.toThrow();
      expect(js).toContain('function updateMotionVerb(t)');
    }
  });

  it('compileSceneHtml injects updateMotionVerb(t) and parses cleanly', () => {
    const html = compileSceneHtml(
      {
        id: 'verb-test',
        layout: 'hero',
        title: 'Spring Pop',
        voiceover: 'Test motion verb integration.',
        motionVerb: 'spring-pop',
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
    expect(html).toContain('function updateMotionVerb(t)');
    expect(html).toContain('updateMotionVerb(t);');
    const scriptMatch = html.match(/<script>([\s\S]*?)<\/script>/);
    expect(scriptMatch).toBeTruthy();
    expect(() => new Function(scriptMatch![1])).not.toThrow();
  });
});

describe('Chantier 2 — deep FFmpeg audit parsers', () => {
  it('parseSilenceDetect flags gaps >= threshold', () => {
    const res = parseSilenceDetect('silence_duration: 1.2\nsilence_duration: 3.45\n', 2.5);
    expect(res.silenceGaps).toEqual([3.45]);
    expect(res.warnings[0]?.code).toBe('DEAD_SILENCE_DETECTED');
  });

  it('parseEbur128 parses integrated loudness and warns when out of range', () => {
    const ok = parseEbur128('[Parsed_ebur128] I: -16.2 LUFS\nPeak: -1.4 dBFS\n');
    expect(ok.loudnessLufs).toBe(-16.2);
    expect(ok.truePeakDb).toBe(-1.4);
    expect(ok.warnings).toHaveLength(0);

    const bad = parseEbur128('[Parsed_ebur128] I: -30.5 LUFS\nPeak: -8.0 dBFS\n');
    expect(bad.warnings[0]?.code).toBe('AUDIO_LOUDNESS_OUT_OF_RANGE');
  });

  it('parseFreezeDetect flags static sequences >= threshold', () => {
    const res = parseFreezeDetect('freeze_duration: 7.5\n', 6.5);
    expect(res.freezeGaps).toEqual([7.5]);
    expect(res.warnings[0]?.code).toBe('STATIC_FREEZE_DETECTED');
  });
});

describe('Chantier 3 — 7 Style Packs', () => {
  it('provides 7 complete WCAG-ready style packs', () => {
    expect(STYLE_PACKS.length).toBeGreaterThanOrEqual(7);
    const list = listStylePacks();
    expect(list.length).toBe(STYLE_PACKS.length);
    for (const item of list) {
      const pack = getStylePack(item.id);
      expect(pack).toBeDefined();
      expect(pack!.colors.canvas).toMatch(/^#[0-9A-Fa-f]{6}$/);
      expect(pack!.colors.accent).toMatch(/^#[0-9A-Fa-f]{6}$/);
      expect(pack!.typography.display.length).toBeGreaterThan(2);
      expect(pack!.motion.enterEase.length).toBeGreaterThan(2);
      expect(pack!.safeZone.left).toBeGreaterThan(0);
    }
    expect(getStylePack('mapper-tech')?.colors.accent).toBe('#2563EB');
    expect(getStylePack('non-existent')).toBeUndefined();
  });
});

describe('Chantier 4 — anchored SVG connectors', () => {
  it('computes valid bezier and orthogonal SVG path commands', () => {
    const bez = computeAnchoredBezier({ x: 0, y: 50 }, { x: 240, y: 170 });
    expect(bez).toMatch(/^M 0\.0 50\.0 C .+ 240\.0 170\.0$/);
    const ortho = computeAnchoredOrtho({ x: 0, y: 200 }, { x: 260, y: 80 });
    expect(ortho).toBe('M 0.0 200.0 L 130.0 200.0 L 130.0 80.0 L 260.0 80.0');
  });

  it('emits shared anchor attributes in flow-diagram, decomposition-tree, and valid runtime JS', () => {
    const flowHtml = renderFlowDiagramHtml(
      {
        sources: [{ id: 's1', label: 'A' }, { id: 's2', label: 'B' }],
        target: { id: 't1', label: 'Target' },
      },
      { accentHex: '#2563EB' },
    );
    expect(flowHtml).toContain('data-flow-source="0"');
    expect(flowHtml).toContain('data-flow-target="0"');
    expect(flowHtml).toContain('data-anchor-from="source-0"');
    expect(flowHtml).toContain('art-flow-svg');

    const treeHtml = renderArchetypeHtml(
      {
        id: 'tree-1',
        layout: 'decomposition-tree',
        title: 'Tree',
        voiceover: 'Test tree.',
        archetypeData: {
          root: { label: 'Root' },
          branches: [{ label: 'B1' }, { label: 'B2' }],
        },
      },
      '#E85D22',
    );
    expect(treeHtml).toContain('data-tree-root="0"');
    expect(treeHtml).toContain('data-tree-branch="0"');
    expect(treeHtml).toContain('data-ortho-branch="0"');
    expect(treeHtml).toContain('art-tree-svg');

    const runtime = buildDiagramRuntimeJs(6);
    expect(() => new Function(runtime)).not.toThrow();
    expect(runtime).toContain('function syncAnchoredConnectors()');
  });
});
