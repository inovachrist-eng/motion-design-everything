import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { compileSceneHtml } from '../compiler.ts';
import { resolveMdeProject } from '../resolver.ts';

const palette = { canvas: '#F5F5F6', ink: '#0A0A0B' };
const dark = { type: 'image-kenburns', src: 'photo.jpg', scrim: 0.86 } as const;
const html = (background: any, layout = 'hero') =>
  compileSceneHtml({ id: 's', layout, mood: 'midnight-blue', title: 'Titre', background, durationSec: 4 } as any, { index: 0, totalScenes: 1, durationSec: 4, format: '16:9', theme: 'mapper-editorial', palette } as any);
const LIGHT_INK = /<body[^>]*text-white/;

describe('titles stay readable with a light brand canvas', () => {
  it('keeps light text on a dark photo, dark colour or all-dark sequence', () => {
    for (const bg of [dark, { type: 'grid-pulse', color: '#080B12' }, '#080B12', { type: 'sequence', items: [{ ...dark, startSec: 0 }] }]) {
      expect(html(bg)).toMatch(LIGHT_INK);
    }
  });
  it('gives registry layouts such as spatial-3d the dark canvas too', () => {
    const title = (bg: any) => /<h1[^>]*color:\s*([^;"]+)/.exec(html(bg, 'spatial-3d'))?.[1];
    expect(title(dark)).toBe('#F4F6FA');
    expect(title(undefined)).toBe('#0A0A0B');
  });
  it('still switches to dark text when the background is light or partly light', () => {
    for (const bg of [undefined, { type: 'paper-dot-grid', color: '#F5F5F6' }, { type: 'sequence', items: [{ type: 'solid', color: '#F5F5F6', startSec: 0 }, { ...dark, startSec: 2 }] }]) {
      expect(html(bg)).not.toMatch(LIGHT_INK);
    }
  });
});

describe('failed web capture', () => {
  it('stops with the reason instead of drawing an empty browser', () => {
    const repo = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-cap-'));
    fs.mkdirSync(path.join(repo, 'scripts'));
    fs.writeFileSync(path.join(repo, 'scripts', 'capture-web.mjs'), 'console.error("site refused"); process.exit(1);');
    const spec = { $schema: 'mde/v5', title: 't', direction: { theme: 'mapper-editorial' }, imports: { web: { home: { url: 'https://example.com/' } } }, scenes: [{ id: 's', title: 'T', mediaRef: 'web.home' }] };
    try {
      expect(() => resolveMdeProject(spec as any, { baseDir: repo, repoRoot: repo } as any)).toThrow(/"home" failed.*site refused/);
    } finally {
      fs.rmSync(repo, { recursive: true, force: true });
    }
  });
});
