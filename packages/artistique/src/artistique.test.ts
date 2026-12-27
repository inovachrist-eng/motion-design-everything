import { describe, expect, it } from 'vitest';
import {
  compileSceneHtml,
  formatFrenchTypography,
  getDimensions,
  highlightCodeLine,
  patchMdeScene,
  renderLucideIcon,
  resolveMdeProject,
  runStaticQa,
} from './index.ts';
import { assertSafePublicUrl } from '../../../scripts/capture-web.mjs';
import { isPublicIp } from '../../mde-web/src/safe-fetch.ts';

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

  it('eliminates per-frame SVG feTurbulence, fixes French orphan punctuation, and highlights code', () => {
    expect(formatFrenchTypography('Est-ce vrai ?')).toBe('Est-ce vrai&#8239;?');
    expect(highlightCodeLine('@import "tailwindcss";')).toContain('text-fuchsia-400');

    const html = compileSceneHtml(
      {
        id: 's-perf',
        layout: 'cinema-title',
        title: 'Pourquoi le CSS était faux ?',
        voiceover: 'Test narration.',
      },
      {
        theme: 'light-editorial',
        format: '16:9',
        durationSec: 6,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'gsap.min.js',
        timing: {
          durationSec: 5,
          sentences: [{ text: 'Test narration.', startSec: 0.35, endSec: 5.35 }],
          words: [],
        },
        captions: true,
        useXfade: true,
      },
    );
    expect(html).not.toContain('feTurbulence');
    expect(html).toContain('text-wrap:balance');
    expect(html).toContain('faux&#8239;?');
    expect(html).toContain('id="art-caption"');
  });

  it('supports partial scene patching and static QA detection', () => {
    const spec = {
      $schema: 'mde/v5',
      scenes: [
        { id: 's1', title: 'Intro', voiceover: 'Courte phrase.', minDuration: 25 },
        { id: 's2', title: 'Suite', voiceover: 'Autre phrase.', mediaRef: 'web.missing' },
      ],
    };
    const patched = patchMdeScene(spec, 's1', { title: 'Intro V2' });
    expect(patched.changedFields).toEqual(['title']);
    expect(patched.spec.scenes[0].title).toBe('Intro V2');

    const qa = runStaticQa(spec);
    expect(qa.ok).toBe(false);
    expect(qa.issues.some((i) => i.code === 'DEAD_SILENCE_RISK')).toBe(true);
    expect(qa.issues.some((i) => i.code === 'UNRESOLVED_WEB_REF')).toBe(true);
  });

  it('blocks private IPs and local schemes in capture-web SSRF guard', async () => {
    expect(isPublicIp('127.0.0.1')).toBe(false);
    expect(isPublicIp('169.254.169.254')).toBe(false);
    expect(isPublicIp('192.168.1.10')).toBe(false);
    expect(isPublicIp('::1')).toBe(false);
    expect(isPublicIp('8.8.8.8')).toBe(true);

    await expect(assertSafePublicUrl('http://127.0.0.1:4789/api/health')).rejects.toThrow(/SSRF blocked/);
    await expect(assertSafePublicUrl('http://localhost:3000')).rejects.toThrow(/SSRF blocked/);
    await expect(assertSafePublicUrl('file:///C:/Windows/win.ini')).rejects.toThrow(/SSRF blocked/);
    await expect(assertSafePublicUrl('http://169.254.169.254/latest/meta-data/')).rejects.toThrow(/SSRF blocked/);
  });
});
