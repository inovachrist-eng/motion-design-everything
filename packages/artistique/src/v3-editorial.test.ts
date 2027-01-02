import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, it, expect } from 'vitest';
import {
  compileSceneHtml,
  renderBrandShowcaseIcon,
  inferCodeLanguage,
  highlightBlockWithShiki,
  renderCodeSurfaceShell,
  ensureSfxLibrary, soundFile,
  collectSceneSfxEvents,
  runStaticQa,
} from './index.ts';
import type { ArtistiqueSceneSpec } from './types.ts';

describe('MDE v5 → v3 Editorial Tech Living Motion Engine', () => {
  it('renders unboxed brand showcase icons without grey square wrappers', () => {
    const svg = renderBrandShowcaseIcon('rust', { size: 58 });
    expect(svg).toContain('<svg');
    expect(svg).toContain('width="58"');
    expect(svg).toContain('drop-shadow');
    expect(svg).not.toContain('bg-black/5');
  });

  it('infers language from filename + content and wraps long lines in CodeSurface', async () => {
    expect(inferCodeLanguage('snippet', 'pub fn main() -> Result<()> {}')).toBe('rust');
    expect(inferCodeLanguage('snippet', '<?php echo 1;')).toBe('php');
    expect(inferCodeLanguage('data.json', '')).toBe('json');

    const linesHtml = await highlightBlockWithShiki(
      ['pub fn charge_user(wallet: &mut Wallet, amount: Cents) -> Result<Receipt, BillingError> {'],
      'billing.rs',
      'dark-plus',
      { focusLines: [1] },
    );
    expect(linesHtml).toContain('whitespace-pre-wrap');
    expect(linesHtml).toContain('break-words');
    expect(linesHtml).toContain('text-[14px]');

    const shell = renderCodeSurfaceShell(linesHtml, { filename: 'billing.rs', badge: 'APRÈS', badgeVariant: 'success' });
    expect(shell).toContain('#1E1E1E');
    expect(shell).toContain('#252526');
    expect(shell).toContain('billing.rs');
  });

  it('compiles WebGL grain-gradient & mesh-gradient shaders, Google Fonts, hideFooter, fixed cycle-loop, and new archetypes', () => {
    const baseOpts = {
      theme: 'light-editorial' as const,
      format: '16:9' as const,
      durationSec: 5,
      sceneIndex: 1,
      totalScenes: 12,
      tailwindCss: '',
      gsapPath: 'gsap.min.js',
      hideFooter: true,
    };

    const sChapter: ArtistiqueSceneSpec = {
      id: 'c1',
      layout: 'chapter-card',
      title: 'POURQUOI RUST DOMINE',
      highlight: 'RUST',
      voiceover: 'Test',
      background: { type: 'grain-gradient', colors: ['#12000A', '#E85D22', '#FF9770', '#FAF7F2'] },
      archetypeData: { chapter: 'CHAPITRE 01' },
    };
    const html1 = compileSceneHtml(sChapter, baseOpts);
    expect(html1).toContain('fonts.googleapis.com');
    expect(html1).toContain('art-bg-shader');
    expect(html1).toContain('renderWebglShaderLayer');
    expect(html1).toContain('title-pill');
    expect(html1).not.toContain('02 / 12');

    const sCycle: ArtistiqueSceneSpec = {
      id: 'c2',
      layout: 'cycle-loop',
      title: 'Cargo Loop',
      voiceover: 'Test',
      cycleLoop: {
        centerLabel: 'ITÉRATION 1',
        steps: [
          { label: 'Write', icon: 'rust' },
          { label: 'Check', icon: 'terminal', highlight: true },
          { label: 'Error', icon: 'shield' },
          { label: 'Fix', icon: 'anthropic' },
        ],
      },
    };
    const htmlCycle = compileSceneHtml(sCycle, baseOpts);
    // Outer wrapper holds -translate-x-1/2, inner holds art-cycle-step
    expect(htmlCycle).toContain('class="absolute top-0 left-1/2 -translate-x-1/2 z-10"');
    expect(htmlCycle).toContain('class="art-cycle-step');

    const sStrike: ArtistiqueSceneSpec = {
      id: 'c3',
      layout: 'strikethrough-stamp',
      title: 'Rust est trop lent à coder',
      voiceover: 'Test',
      archetypeData: { stamp: 'MYTHE RÉFUTÉ', reality: 'Les agents itèrent en 18s' },
    };
    expect(compileSceneHtml(sStrike, baseOpts)).toContain('art-strike-line');

    const sVoxel: ArtistiqueSceneSpec = {
      id: 'c4',
      layout: 'isometric-voxel',
      title: 'Architecture en couches',
      voiceover: 'Test',
    };
    expect(compileSceneHtml(sVoxel, baseOpts)).toContain('art-voxel');
  });

  it('computes every recorded sound when the program does not carry them', () => {
    const recorded = path.resolve(import.meta.dirname, '../../mde-render/sfx');
    const cache = fs.mkdtempSync(path.join(os.tmpdir(), 'ms-sons-'));
    const names = fs.readdirSync(recorded).filter((f) => f.endsWith('.mp3'));
    expect(names.length).toBeGreaterThan(15);
    for (const n of names) {
      expect(soundFile(n, recorded, cache)).toBe(path.join(recorded, n));
      const own = soundFile(n, path.join(cache, 'absent'), cache)!;
      const wav = fs.readFileSync(own);
      let peak = 0;
      for (let i = 44; i < wav.length; i += 2) peak = Math.max(peak, Math.abs(wav.readInt16LE(i)));
      expect(peak / 32767, n).toBeGreaterThan(0.35);
      expect(peak / 32767, n).toBeLessThan(0.95);
    }
    expect(soundFile('inconnu.mp3', cache, cache)).toBeUndefined();
    expect(soundFile('', cache, cache)).toBeUndefined();
    fs.rmSync(cache, { recursive: true, force: true });
  });

  it('synthesizes offline PCM WAV SFX files and collects scene SFX events', () => {
    const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'ms-sfx-test-'));
    const lib = ensureSfxLibrary(tmpDir);
    expect(fs.existsSync(lib['whoosh-pan'])).toBe(true);
    expect(fs.statSync(lib['stamp-thud']).size).toBeGreaterThan(1000);

    const events = collectSceneSfxEvents(
      [
        { id: 's1', layout: 'chapter-card', title: 'A', voiceover: 'A', cameraMove: 'pan-up' },
        { id: 's2', layout: 'strikethrough-stamp', title: 'B', voiceover: 'B' },
      ],
      [3, 5],
    );
    expect(events.some((e) => e.sfx === 'whoosh-pan')).toBe(true);
    expect(events.some((e) => e.sfx === 'strike-red')).toBe(true);
    expect(events.some((e) => e.sfx === 'stamp-thud')).toBe(true);
    fs.rmSync(tmpDir, { recursive: true, force: true });
  });

  it('flags SCENE_TOO_LONG_WITHOUT_BEATS and CODE_LINE_TOO_LONG in static QA', () => {
    const report = runStaticQa({
      title: 'QA Test',
      scenes: [
        {
          id: 'long-scene',
          layout: 'code',
          title: 'Long',
          voiceover: 'Test',
          minDuration: 22,
          code: { filename: 'a.rs', lines: ['x'.repeat(90)] },
        },
      ],
    });
    expect(report.issues.some((i) => i.code === 'SCENE_TOO_LONG_WITHOUT_BEATS')).toBe(true);
    expect(report.issues.some((i) => i.code === 'CODE_LINE_TOO_LONG')).toBe(true);
  });
});
