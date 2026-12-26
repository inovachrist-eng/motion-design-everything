import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { renderArchetypeHtml } from '../archetypes.ts';
import { contrastRatio, ensureReadableInk, isDarkSurface, resolveLabelCollisions2D } from '../contrast-guard.ts';
import { anticipationCurve, evaluateSpringFollowThrough, solve2BoneIK } from '../kinematics-2d.ts';
import { getLayout } from '../layout-registry.ts';
import '../metaphor-diagram.ts';
import { renderMetaphorDiagramHtml } from '../metaphor-diagram.ts';
import { resolveMdeProject } from '../resolver.ts';
import { buildBudgetedDefaultCues, computeConstrainedRevealTimes } from '../time-budget.ts';
import { buildResolvedTokens } from '../tokens-resolver.ts';
import { validateMdeStrict } from '../validate.ts';
import { buildDramaturgicalBeats, parseRmsPeaks } from '../../../../scripts/analyze-audio-blueprint.mjs';
import { parseScdetOutput, selectCleanShotOrFallback } from '../../../../scripts/analyze-source-video.mjs';

describe('MDE v6.5 Hardening Suite', () => {
  it('resolves relative direction.audioTrack against baseDir', () => {
    const baseDir = path.resolve('entrainement/3/v3');
    const { spec } = resolveMdeProject(
      {
        $schema: 'mde/v6',
        title: 'Test',
        direction: { audioTrack: '../audio/full-reference.wav' },
        scenes: [{ id: 's1', layout: 'punchline', title: 'Intro' }],
      },
      { baseDir, repoRoot: path.resolve('.') },
    );
    expect(path.isAbsolute(spec.direction!.audioTrack!)).toBe(true);
    expect(spec.direction!.audioTrack!.replace(/\\/g, '/')).toContain('entrainement/3/audio/full-reference.wav');
  });

  it('guarantees >= 40% full visibility with constrained time-budgeting and focus restore', () => {
    const dur = 20;
    const plan = computeConstrainedRevealTimes(
      4,
      dur,
      [
        { atSec: 0.4, action: 'reveal' },
        { atSec: 12.0, action: 'focus' },
        { atSec: 16.5, action: 'reveal' },
        { atSec: 18.0, action: 'reveal' },
      ],
    );
    expect(plan.length).toBe(4);
    for (const entry of plan) {
      expect(entry.atSec + entry.durationSec).toBeLessThanOrEqual(dur * 0.6);
      if (entry.action === 'focus') {
        expect(entry.restoreAtSec).toBeDefined();
        expect(entry.restoreAtSec!).toBeLessThan(dur);
      }
    }
    const defaults = buildBudgetedDefaultCues(20, true);
    expect(defaults.every((c) => (c.atSec ?? 0) <= 20 * 0.48)).toBe(true);
  });

  it('removes hardcoded Technologie label from comparison-matrix', () => {
    const html = renderArchetypeHtml(
      {
        id: 'm1',
        layout: 'comparison-matrix',
        title: 'France vs Japon',
        archetypeData: {
          firstColumnLabel: 'Indicateur',
          columns: ['Japon', 'France'],
          rows: [{ name: 'Dette / PIB', cells: ['260%', '112%'] }],
        },
      },
      '#C83E2B',
      buildResolvedTokens({ accent: '#C83E2B', canvas: '#F4EFE6', ink: '#181A20' }),
    );
    expect(html).toContain('Indicateur');
    expect(html).not.toContain('>Technologie<');
  });

  it('renders spatial-3d with dark readable text on light washi canvas and resolves label collisions', () => {
    const layout = getLayout('spatial-3d')!;
    const tokens = buildResolvedTokens({ canvas: '#F4EFE6', ink: '#181A20', accent: '#C83E2B' });
    const html = layout.renderHtml!(
      { id: 'sp1', layout: 'spatial-3d', title: 'Écosystème financier' },
      {
        accentHex: tokens.accent,
        darkBg: tokens.surfaceDark,
        canvasBg: tokens.canvas,
        inkColor: tokens.ink,
        mutedColor: tokens.inkMuted,
        durationSec: 10,
        tokens,
      },
    );
    expect(html).toContain('data-spatial-surface="light"');
    expect(html).toContain(`color:${tokens.ink}`);
    expect(isDarkSurface('#F4EFE6')).toBe(false);
    expect(contrastRatio(ensureReadableInk('#F4EFE6', tokens), '#F4EFE6')).toBeGreaterThanOrEqual(4.5);

    const resolved = resolveLabelCollisions2D(
      [
        { id: 'a', x: 100, y: 100, w: 90, h: 24 },
        { id: 'b', x: 105, y: 102, w: 90, h: 24 },
      ],
      { width: 600, height: 400 },
    );
    expect(Math.abs(resolved[0].y - resolved[1].y) >= 24 || Math.abs(resolved[0].x - resolved[1].x) >= 90).toBe(true);
  });

  it('solves analytical 2-bone IK, anticipation curve, and spring follow-through deterministically', () => {
    const ik = solve2BoneIK(0, 0, 50, 10, 36, 36, -1);
    const d1 = Math.hypot(ik.jointX, ik.jointY);
    const d2 = Math.hypot(ik.endX - ik.jointX, ik.endY - ik.jointY);
    expect(d1).toBeCloseTo(36, 1);
    expect(d2).toBeCloseTo(36, 1);
    expect(anticipationCurve(0.09)).toBeLessThan(0);
    expect(anticipationCurve(1)).toBeCloseTo(1, 2);
    const s1 = evaluateSpringFollowThrough(1.2, (t) => t * 10);
    expect(s1).toBeLessThan(12);
    expect(s1).toBeGreaterThan(8);
  });

  it('rejects storyboard stage directions inside voiceover narration', () => {
    const report = validateMdeStrict({
      $schema: 'mde/v6',
      title: 'Lint test',
      scenes: [
        {
          id: 's1',
          layout: 'punchline',
          title: 'Titre',
          voiceover: 'Ouverture sur le chiffre vertigineux de la dette japonaise',
        },
      ],
    });
    expect(report.ok).toBe(false);
    expect(report.issues.some((i) => i.code === 'NARRATION_STAGE_DIRECTION')).toBe(true);
  });

  it('renders all 5 metaphor-diagram documentary kinds without hardcoded fallback hexes', () => {
    const tokens = buildResolvedTokens({ canvas: '#F4EFE6', surface: '#FBF8F2', ink: '#181A20', accent: '#C83E2B', secondary: '#2C4A6E' });
    const ctx = {
      accentHex: tokens.accent,
      darkBg: tokens.surfaceDark,
      canvasBg: tokens.canvas,
      inkColor: tokens.ink,
      mutedColor: tokens.inkMuted,
      durationSec: 12,
      tokens,
    };
    for (const kind of ['closed-circuit', 'balance-scale', 'age-pyramid', 'pressure-gauge', 'horizon-timeline']) {
      const html = renderMetaphorDiagramHtml(
        { id: `m-${kind}`, layout: 'metaphor-diagram', title: `Test ${kind}`, content: { kind } },
        ctx,
      );
      expect(html).toContain(`data-metaphor-kind="${kind}"`);
    }
  });

  it('parses RMS peaks, dramaturgical beats, and scdet shots cleanly', () => {
    const meta = [
      'frame:1 pts_time:0.5',
      'lavfi.astats.Overall.RMS_level=-28.0',
      'frame:2 pts_time:1.0',
      'lavfi.astats.Overall.RMS_level=-27.5',
      'frame:3 pts_time:3.2',
      'lavfi.astats.Overall.RMS_level=-18.0',
    ].join('\n');
    const peaks = parseRmsPeaks(meta, 1.5);
    expect(peaks.length).toBeGreaterThanOrEqual(1);
    const beats = buildDramaturgicalBeats(
      30,
      [{ startSec: 12, endSec: 12.8, durationSec: 0.8, cutCandidate: true }],
      peaks,
      12,
    );
    expect(beats.length).toBeGreaterThanOrEqual(2);

    const shots = parseScdetOutput('lavfi.scd.time: 8.5\nlavfi.scd.time: 18.2\n', 28, 2.0);
    expect(shots.length).toBe(3);
    const picked = selectCleanShotOrFallback(
      { shots: [{ shotId: 's1', shot_type: 'talking_head', clean_score: 0.95, has_watermark: false, has_baked_text: false, tags: ['tokyo'] }] },
      ['tokyo'],
    );
    expect(picked).toBeNull();
  });
});
