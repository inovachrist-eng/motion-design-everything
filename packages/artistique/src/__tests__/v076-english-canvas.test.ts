import fs from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { getDimensions } from '../compiler.ts';
import { resolveCueSound } from '../sfx.ts';
import { checkUses } from '../scene-use.ts';
import { melange } from '../../../atelier-depart/scripts/drawing/drawing.ts';
import { composer } from '../../../atelier-depart/scripts/gestes/gestes.ts';

const REPO_ROOT = path.resolve(import.meta.dirname, '../../../..');

describe('v0.7.6 English standardization & Canvas2D fixes', () => {
  it('melange chains cleanly without NaN and preserves rgb(...) format for balle.ts', () => {
    const mid = melange('#ff0000', '#0000ff', 0.5);
    expect(mid).toMatch(/^rgb\(\d+ \d+ \d+\)$/);
    expect(mid.replace(')', ' / 0.6)')).toMatch(/^rgb\(\d+ \d+ \d+ \/ 0\.6\)$/);

    const chained = melange(mid, '#00ff00', 0.5);
    expect(chained).toMatch(/^rgb\(\d+ \d+ \d+\)$/);
    expect(chained).not.toContain('NaN');
  });

  it('composer restores fontStretch and letterSpacing on Canvas2D context', () => {
    const state: Record<string, unknown> = {
      font: '16px sans-serif',
      fontStretch: 'normal',
      letterSpacing: '0px',
      textAlign: 'left',
      textBaseline: 'alphabetic',
    };
    const stack: Array<Record<string, unknown>> = [];
    const ctx = {
      get font() {
        return state.font;
      },
      set font(v) {
        state.font = v;
      },
      get fontStretch() {
        return state.fontStretch;
      },
      set fontStretch(v) {
        state.fontStretch = v;
      },
      get letterSpacing() {
        return state.letterSpacing;
      },
      set letterSpacing(v) {
        state.letterSpacing = v;
      },
      get textAlign() {
        return state.textAlign;
      },
      set textAlign(v) {
        state.textAlign = v;
      },
      get textBaseline() {
        return state.textBaseline;
      },
      set textBaseline(v) {
        state.textBaseline = v;
      },
      save() {
        stack.push({ ...state });
      },
      restore() {
        Object.assign(state, stack.pop() || {});
      },
      measureText(text: string) {
        return {
          width: text.length * 10,
          actualBoundingBoxAscent: 40,
          actualBoundingBoxDescent: 10,
        };
      },
    } as unknown as CanvasRenderingContext2D;

    const layout = composer(ctx, 'HI', 48, { police: 'Inter', poids: 700 });
    expect(layout.lettres.length).toBe(2);
    expect(typeof layout.lettres[0]?.cx).toBe('number');
    expect(layout.lettres[0]!.cx).toBeCloseTo(layout.lettres[0]!.x + layout.lettres[0]!.largeur / 2);
    expect(state.fontStretch).toBe('normal');
    expect(state.letterSpacing).toBe('0px');
  });

  it('getDimensions supports arbitrary W:H aspect ratios rounded to even integers', () => {
    expect(getDimensions('16:9')).toEqual({ width: 1920, height: 1080 });
    expect(getDimensions('9:16')).toEqual({ width: 1080, height: 1920 });
    expect(getDimensions('1:1')).toEqual({ width: 1080, height: 1080 });

    const r78 = getDimensions('7:8');
    expect(r78.width % 2).toBe(0);
    expect(r78.height % 2).toBe(0);
    expect(r78).toEqual({ width: 944, height: 1080 });

    const r45 = getDimensions('4:5');
    expect(r45.width % 2).toBe(0);
    expect(r45.height % 2).toBe(0);
    expect(r45).toEqual({ width: 864, height: 1080 });
  });

  it('resolveCueSound resolves the English sound IDs, and only them', () => {
    // English only, without a French name kept in reserve (0.7.7): the former names are unknown sounds.
    for (const frId of ['impact-sub-sismique', 'verin-hydraulique', 'montee-tension', 'choc-metal-lourd', 'whoosh-cinematique', 'impulsion-128', 'pulsation-100', 'ambiance-ville-vent']) {
      const resolved = resolveCueSound(frId, { specDir: REPO_ROOT, repoRoot: REPO_ROOT });
      expect(resolved === undefined || !resolved.includes('atelier-depart'), frId).toBe(true);
    }
    for (const enId of [
      'sub-seismic-impact',
      'hydraulic-piston',
      'tension-riser',
      'heavy-metal-clang',
      'cinematic-whoosh',
      'impulse-128',
      'pulse-100',
      'urban-wind-ambience',
    ]) {
      const resolved = resolveCueSound(enId, { specDir: REPO_ROOT, repoRoot: REPO_ROOT });
      expect(resolved, `English sound id '${enId}' should resolve`).toBeTruthy();
      expect(fs.existsSync(resolved!)).toBe(true);
    }
  });

  it('checkUses rejects removed French component IDs, props, and gesture values with canonical English hints', () => {
    const compProblems = checkUses(
      { use: 'mot-qui-agit', props: { word: 'SNAP' } },
      undefined,
      REPO_ROOT,
    );
    expect(compProblems.length).toBe(1);
    expect(compProblems[0]!.message).toContain('mot-qui-agit');
    expect(compProblems[0]!.fix).toContain('kinetic-word');

    // Stage kinetic-word in a temp dir to test prop and gesture rejections.
    const tmp = fs.mkdtempSync(path.join(path.resolve(REPO_ROOT, 'target'), 'atelier-en-test-'));
    try {
      const dst = path.join(tmp, 'atelier', 'kinetic-word');
      fs.mkdirSync(dst, { recursive: true });
      fs.copyFileSync(
        path.join(REPO_ROOT, 'packages', 'atelier-depart', 'composants', 'kinetic-word', 'kinetic-word.tsx'),
        path.join(dst, 'kinetic-word.tsx'),
      );
      fs.copyFileSync(
        path.join(REPO_ROOT, 'packages', 'atelier-depart', 'composants', 'kinetic-word', 'reglages.json'),
        path.join(dst, 'reglages.json'),
      );

      // Canonical English passes cleanly.
      const ok = checkUses(
        {
          use: 'kinetic-word',
          props: { word: 'SNAP', gesture: 'slam', start: 0.2, background: '#111111', color: '#ffffff' },
        },
        undefined,
        tmp,
      );
      expect(ok).toEqual([]);

      // Removed French props and gesture values fail with clear English suggestions.
      const bad = checkUses(
        {
          use: 'kinetic-word',
          props: { mot: 'SNAP', gesture: 'claque', debut: 0.2, fond: '#111111', couleur: '#ffffff' },
        },
        undefined,
        tmp,
      );
      expect(bad.some((p) => p.message.includes('"mot"') && p.fix.includes('"word"'))).toBe(true);
      expect(bad.some((p) => p.message.includes('"claque"') && p.fix.includes('"slam"'))).toBe(true);
      expect(bad.some((p) => p.message.includes('"debut"') && p.fix.includes('"start"'))).toBe(true);
      expect(bad.some((p) => p.message.includes('"fond"') && p.fix.includes('"background"'))).toBe(true);
      expect(bad.some((p) => p.message.includes('"couleur"') && p.fix.includes('"color"'))).toBe(true);
    } finally {
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });
});
