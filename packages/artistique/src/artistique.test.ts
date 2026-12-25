import { describe, expect, it } from 'vitest';
import { compileSceneHtml, renderLucideIcon } from './index.ts';

describe('@motion-studio/artistique SDK', () => {
  it('renders crisp Lucide SVG icons', () => {
    const svg = renderLucideIcon('shield-check', 24, '#2563EB');
    expect(svg).toContain('<svg');
    expect(svg).toContain('stroke="#2563EB"');
  });

  it('compiles a light-editorial scene with Tailwind classes and Lucide icons', () => {
    const html = compileSceneHtml(
      {
        id: 'hook',
        badge: { icon: 'sparkles', text: 'MAPPER' },
        title: 'Arrêtez de recoder vos backends.',
        highlight: 'vos backends.',
        voiceover: 'Test voiceover',
        features: [{ icon: 'database', label: '16 types natifs' }],
      },
      {
        theme: 'light-editorial',
        format: '16:9',
        durationSec: 6,
        sceneIndex: 0,
        totalScenes: 1,
        tailwindCss: '',
        gsapPath: 'gsap.min.js',
      },
    );
    expect(html).toContain('bg-white text-[#0A0A0B]');
    expect(html).toContain('text-[#2563EB]');
    expect(html).toContain('<svg');
    expect(html).toContain('window.seekTo');
  });
});
