import { describe, it, expect } from 'vitest';
import {
  renderSmartIcon,
  getBrandIcon,
  searchAvailableIcons,
  highlightBlockWithShiki,
  compileSceneHtml,
  runStaticQa,
} from './index.ts';
import type { ArtistiqueSpec } from './types.ts';

describe('MDE v5 Living Motion Cinema Upgrades', () => {
  it('resolves official brand icons from simple-icons with brand hex colors and falls back to Lucide', () => {
    const rust = getBrandIcon('rust');
    expect(rust).not.toBeNull();
    expect(rust?.hex).toBeTruthy();

    const rustSvg = renderSmartIcon('rust', 32);
    expect(rustSvg).toContain('<svg');
    expect(rustSvg).toContain(`#${rust!.hex}`);

    const discordSvg = renderSmartIcon('discord', 28);
    expect(discordSvg).toContain('<svg');
    expect(discordSvg).toContain('#5865F2');

    const laravelSvg = renderSmartIcon('laravel', 28);
    expect(laravelSvg).toContain('<svg');
    expect(laravelSvg).toContain('#FF2D20');

    const pythonSvg = renderSmartIcon('python', 28);
    expect(pythonSvg).toContain('<svg');
    expect(pythonSvg).toContain('#3776AB');

    // Generic Lucide fallback
    const shieldSvg = renderSmartIcon('shield', 28, '#EA580C');
    expect(shieldSvg).toContain('<svg');
    expect(shieldSvg).toContain('stroke="currentColor"');

    const search = searchAvailableIcons('rust', 5);
    expect(search.some((s) => s.name === 'rust' && s.source === 'simple-icons')).toBe(true);
  });

  it('highlights Rust and PHP code blocks offline via Shiki', async () => {
    const rustHtml = await highlightBlockWithShiki(
      ['fn main() {', '    println!("Hello Rust");', '}'],
      'main.rs',
      'dark'
    );
    expect(rustHtml).toContain('art-code-line');
    expect(rustHtml).toContain('<span');
    expect(rustHtml).toContain('fn');

    const phpHtml = await highlightBlockWithShiki(
      ['<?php', 'echo "Laravel";'],
      'index.php',
      'light'
    );
    expect(phpHtml).toContain('art-code-line');
    expect(phpHtml).toContain('<span');
  });

  it('compiles all 4 living diagram layouts, paper-dot-grid background, and directional cameraMove', () => {
    const spec: ArtistiqueSpec = {
      title: 'Rust AI v2 Test',
      theme: 'light-editorial',
      fps: 30,
      width: 1920,
      height: 1080,
      background: { preset: 'paper-dot-grid' },
      scenes: [
        {
          id: 's-flow',
          layout: 'flow-diagram',
          title: 'Claude API Pipeline',
          voiceover: 'Test',
          background: { type: 'paper-dot-grid' },
          cameraMove: 'pan-up',
          flowDiagram: {
            sources: [
              { id: 'n1', label: 'Prompt', icon: 'anthropic' },
              { id: 'n2', label: 'Python', icon: 'python' },
            ],
            edgeLabel: 'JSON → 0.4ms',
            target: { id: 't1', label: 'Rust Core', icon: 'rust', accent: '#EA580C' },
          },
          minDuration: 8,
        },
        {
          id: 's-cycle',
          layout: 'cycle-loop',
          title: 'Cargo Check Loop',
          voiceover: 'Test',
          cameraMove: 'pan-left',
          cycleLoop: {
            centerLabel: 'ITÉRATION 1',
            steps: [
              { label: 'Write Code', icon: 'rust' },
              { label: 'Cargo Check', icon: 'terminal', highlight: true },
              { label: 'Compiler Error', icon: 'shield' },
              { label: 'AI Fix', icon: 'sparkles' },
            ],
          },
          minDuration: 8,
        },
        {
          id: 's-timeline',
          layout: 'timeline-rail',
          title: 'Rust Evolution',
          voiceover: 'Test',
          cameraMove: 'zoom-in',
          timelineRail: {
            milestones: [
              { year: '2015', label: 'Rust 1.0', detail: 'Memory safety without GC', icon: 'rust' },
              { year: '2026', label: 'AI Rewrites', detail: 'Agents ship Rust natively', icon: 'anthropic', highlight: true },
            ],
          },
          minDuration: 8,
        },
        {
          id: 's-arena',
          layout: 'comparison-arena',
          title: 'Ecosystem Showdown',
          voiceover: 'Test',
          cameraMove: 'pan-right',
          comparisonArena: {
            mode: 'languages',
            items: [
              { label: 'Python', icon: 'python', value: '1x', detail: 'Dynamic typing' },
              { label: 'Rust', icon: 'rust', value: '40x', detail: 'Zero-cost abstractions', highlight: true },
            ],
          },
          minDuration: 8,
        },
      ],
    };

    const baseOpts = {
      theme: 'light-editorial' as const,
      format: '16:9' as const,
      durationSec: 8,
      totalScenes: 4,
      tailwindCss: '',
      gsapPath: 'gsap.min.js',
    };

    const htmlFlow = compileSceneHtml(spec.scenes[0], { ...baseOpts, sceneIndex: 0 });
    expect(htmlFlow).toContain('paper-dot-grid');
    expect(htmlFlow).toContain('art-packet');
    expect(htmlFlow).toContain('const camMove = "pan-up"');

    const htmlCycle = compileSceneHtml(spec.scenes[1], { ...baseOpts, sceneIndex: 1 });
    expect(htmlCycle).toContain('art-orbit-arc');
    expect(htmlCycle).toContain('const camMove = "pan-left"');

    const htmlTimeline = compileSceneHtml(spec.scenes[2], { ...baseOpts, sceneIndex: 2 });
    expect(htmlTimeline).toContain('art-rail-fill');
    expect(htmlTimeline).toContain('const camMove = "zoom-in"');

    const htmlArena = compileSceneHtml(spec.scenes[3], { ...baseOpts, sceneIndex: 3 });
    expect(htmlArena).toContain('art-card');
    expect(htmlArena).toContain('const camMove = "pan-right"');
  });

  it('flags TOO_MANY_STATIC_KPI_SCENES when more than 40% of scenes are stats/features', () => {
    const spec: ArtistiqueSpec = {
      title: 'Too Static',
      theme: 'light-editorial',
      fps: 30,
      width: 1920,
      height: 1080,
      scenes: [
        { id: 's1', layout: 'stats', title: 'A', items: [{ label: 'X', value: '1' }], minDuration: 4 },
        { id: 's2', layout: 'stats', title: 'B', items: [{ label: 'Y', value: '2' }], minDuration: 4 },
        { id: 's3', layout: 'features', title: 'C', items: [{ title: 'Z', desc: 'D' }], minDuration: 4 },
        { id: 's4', layout: 'hero', title: 'D', minDuration: 4 },
      ],
    };

    const report = runStaticQa(spec);
    expect(report.issues.some((i) => i.code === 'TOO_MANY_STATIC_KPI_SCENES')).toBe(true);
  });
});
