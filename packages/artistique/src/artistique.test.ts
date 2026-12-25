import { describe, expect, it } from 'vitest';
import { compileSceneHtml, getDimensions, renderLucideIcon, resolveMdeProject } from './index.ts';

describe('@motion-studio/artistique V4 (.mde.json)', () => {
  it('renders crisp Lucide SVG icons and supports 16:9 / 9:16 dimensions', () => {
    const svg = renderLucideIcon('rocket', 24, '#2563EB');
    expect(svg).toContain('<svg');
    expect(svg).toContain('stroke="#2563EB"');
    expect(getDimensions('16:9')).toEqual({ width: 1920, height: 1080 });
    expect(getDimensions('9:16')).toEqual({ width: 1080, height: 1920 });
  });

  it('compiles light-editorial, 3D browser-tour, code-evolution, and data-chart layouts', () => {
    const baseOpts = {
      theme: 'light-editorial' as const,
      format: '16:9' as const,
      durationSec: 10,
      sceneIndex: 0,
      totalScenes: 3,
      tailwindCss: '.bg-white{background:#fff}',
      gsapPath: 'gsap.min.js',
    };

    const browserHtml = compileSceneHtml(
      {
        id: 's1',
        layout: 'browser-tour',
        title: 'Live Site Tour',
        browserUrl: 'https://tailwindcss.com/',
        browserScroll: true,
        imagePath: 'C:/tmp/site.png',
        voiceover: 'Test',
      },
      baseOpts,
    );
    expect(browserHtml).toContain('art-browser-3d');
    expect(browserHtml).toContain('perspective-[1600px]');
    expect(browserHtml).toContain('https://tailwindcss.com/');

    const chartHtml = compileSceneHtml(
      {
        id: 's2',
        layout: 'data-chart',
        mood: 'oxide-rust',
        title: 'Growth',
        chart: {
          type: 'line',
          title: 'Weekly npm downloads',
          unit: 'M',
          points: [
            { label: '2020', value: 1 },
            { label: '2025', value: 15, highlight: true },
          ],
        },
        voiceover: 'Test',
      },
      baseOpts,
    );
    expect(chartHtml).toContain('art-chart-line');
    expect(chartHtml).toContain('Weekly npm downloads');

    const diffHtml = compileSceneHtml(
      {
        id: 's3',
        layout: 'code-evolution',
        mood: 'nostalgia-warm',
        title: 'CSS Evolution',
        codeDiff: {
          beforeLabel: 'styles.css (2012)',
          beforeLines: ['.btn-primary { padding: 12px; }'],
          afterLabel: 'Button.tsx (Tailwind v4)',
          afterLines: ['<button className="px-4 py-2 bg-blue-600" />'],
        },
        voiceover: 'Test',
      },
      baseOpts,
    );
    expect(diffHtml).toContain('art-3d-left');
    expect(diffHtml).toContain('styles.css (2012)');
  });

  it('resolves .mde.json DI references without eval', () => {
    const resolved = resolveMdeProject(
      {
        $schema: 'mde/v4',
        id: 'test-doc',
        imports: {
          web: { tw: { url: 'https://tailwindcss.com/', fullPage: true } },
        },
        direction: { format: '16:9', fps: 30, voice: 'fr-FR-HenriNeural' },
        scenes: [
          {
            id: 'c1',
            layout: 'browser-tour',
            title: 'Tailwind',
            mediaRef: 'web.tw',
            voiceover: 'Hello',
          },
        ],
      },
      { baseDir: process.cwd(), skipWebCapture: true },
    );
    expect(resolved.spec.format).toBe('16:9');
    expect(resolved.spec.scenes[0].browserUrl).toBe('https://tailwindcss.com/');
    expect(resolved.spec.scenes[0].browserScroll).toBe(true);
  });
});
