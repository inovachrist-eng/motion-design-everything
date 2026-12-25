import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, it, expect } from 'vitest';
import {
  compileSceneHtml,
  discoverLayouts,
  resolveExternalTokensAndVision,
  validateMdeStrict,
} from './index.ts';

describe('MDE v5 Restructuring: 3-File DI, LayoutRegistry, 3D Stage & Strict Anti-Orphan/Monotony QA', () => {
  it('resolves external tokens.mde.json and vision.mde.json into direction.palette/fonts/motion', () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-di-'));
    fs.writeFileSync(
      path.join(tmp, 'tokens.mde.json'),
      JSON.stringify({
        name: 'Custom Brand',
        colors: {
          canvas: '#F2F4F8',
          surface: '#FFFFFF',
          surfaceDark: '#111827',
          ink: '#0F172A',
          inkMuted: '#475569',
          inkOnDark: '#F8FAFC',
          accent: '#7C3AED',
          success: '#16A34A',
          warning: '#D97706',
          danger: '#DC2626',
          connector: '#94A3B8',
        },
        typography: { display: 'Space Grotesk', body: 'Inter', mono: 'JetBrains Mono', source: 'google' },
        motion: { enterEase: 'expo.out', panEase: 'power2.inOut' },
        safeZone: { top: 64, right: 96, bottom: 64, left: 96 },
      }),
    );
    fs.writeFileSync(
      path.join(tmp, 'vision.mde.json'),
      JSON.stringify({
        mode: 'keynote',
        tokensRef: './tokens.mde.json',
        acts: [{ id: 'a1', title: 'Intro', mood: 'cinema-dark', visualWorld: 'webgl-3d', paceSec: [4, 8] }],
      }),
    );
    const { spec, tokens, vision } = resolveExternalTokensAndVision(
      {
        title: 'DI Test',
        visionRef: './vision.mde.json',
        scenes: [],
      },
      tmp,
    );
    expect(tokens?.name).toBe('Custom Brand');
    expect(vision?.mode).toBe('keynote');
    expect(spec.direction?.palette?.accent).toBe('#7C3AED');
    expect(spec.direction?.fonts?.display).toBe('Space Grotesk');
    expect(spec.direction?.motion?.enterEase).toBe('expo.out');
    fs.rmSync(tmp, { recursive: true, force: true });
  });

  it('discovers spatial-3d via LayoutRegistry and compiles valid deterministic 3D JS', () => {
    const found = discoverLayouts('3d', 'spatial-3d');
    expect(found.some((l) => l.id === 'spatial-3d')).toBe(true);

    const html = compileSceneHtml(
      {
        id: 's3d',
        layout: 'spatial-3d',
        title: 'Oxide 3D Architecture',
        subtitle: 'Orbital stage driven by seekTo(t)',
        voiceover: 'Visualisation spatiale 3D.',
      },
      {
        theme: 'mapper-editorial',
        format: '16:9',
        durationSec: 8,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'gsap.min.js',
        hideFooter: true,
      },
    );
    expect(html).toContain('art-spatial-3d');
    expect(html).toContain('updateSpatial3D');
    const script = html.match(/<script>([\s\S]*?)<\/script>/)![1];
    expect(() => new Function(script)).not.toThrow();
  });

  it('flags ORPHAN_IMPORT, >6s scenes without cues, and VISUAL_MONOTONY', () => {
    const report = validateMdeStrict({
      title: 'Monotone Spec',
      direction: { theme: 'mapper-editorial' },
      imports: {
        assets: { unusedPhoto: { type: 'image', src: './a.jpg' } },
        data: { unusedData: './d.json' },
      },
      scenes: Array.from({ length: 6 }, (_, i) => ({
        id: `m-${i}`,
        layout: 'decomposition-tree',
        mood: 'mapper-editorial',
        background: { type: 'paper-dot-grid' },
        title: `Unique Title ${i}`,
        voiceover: `Unique narration line number ${i}.`,
        durationSec: 7.5,
        archetypeData: { branches: [{ label: `B${i}` }] },
      })),
    });
    expect(report.ok).toBe(false);
    const codes = new Set(report.issues.map((x) => x.code));
    expect(codes.has('ORPHAN_IMPORT')).toBe(true);
    expect(codes.has('LONG_SCENE_MISSING_CUES')).toBe(true);
    expect(codes.has('VISUAL_MONOTONY')).toBe(true);
  });
});
