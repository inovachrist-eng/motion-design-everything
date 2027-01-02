import fs from 'node:fs';
import { createRequire } from 'node:module';
import { chromium, type Browser } from 'playwright-core';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { compileSceneHtml } from '../compiler.ts';

const CHROME = [
  process.env.CHROME_PATH,
  'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
  '/usr/bin/google-chrome',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
].find((p) => p && fs.existsSync(p));

const GSAP = fs.readFileSync(createRequire(import.meta.url).resolve('gsap/dist/gsap.min.js'), 'utf8');

function sceneHtml(cues: unknown[]): string {
  const html = compileSceneHtml(
    {
      id: 'loop',
      layout: 'metaphor-diagram',
      title: 'Boucle',
      cues,
      content: {
        kind: 'closed-circuit',
        centerMetric: '0 %',
        centerLabel: 'SPIRALE',
        nodes: [{ label: 'A' }, { label: 'B' }, { label: 'C' }, { label: 'D' }],
        flows: ['1', '2', '3', '4'],
      },
    } as never,
    {
      theme: 'light-editorial', format: '16:9', durationSec: 6, sceneIndex: 0, totalScenes: 1,
      tailwindCss: '', gsapPath: 'gsap.js', useXfade: true,
    },
  );
  return html.replace('<script src="gsap.js"></script>', () => `<script>${GSAP}</script>`);
}

// Needs a real browser: GSAP reads SVG transforms from the DOM. Skipped (and reported as such) without Chrome.
describe.skipIf(!CHROME)('MDE v8 lot 0 — a cue never erases the authored SVG position (V5-01)', () => {
  let browser: Browser;
  beforeAll(async () => {
    browser = await chromium.launch({ executablePath: CHROME, headless: true });
  }, 60_000);
  afterAll(() => browser?.close());

  async function badgeAt(cues: unknown[], sec: number) {
    const page = await browser.newPage({ viewport: { width: 1920, height: 1080 } });
    await page.setContent(sceneHtml(cues), { waitUntil: 'load' });
    const box = await page.evaluate((t) => {
      (window as unknown as { seekTo(t: number): void }).seekTo(t);
      const el = document.querySelector('[data-cue-target="content.center"]')!;
      const r = el.getBoundingClientRect();
      return { x: r.x, y: r.y, w: r.width, h: r.height, opacity: Number(getComputedStyle(el).opacity) };
    }, sec);
    await page.close();
    return box;
  }

  for (const action of ['reveal', 'focus', 'zoom']) {
    it(`"${action}" ends exactly where the element was authored`, async () => {
      const rest = await badgeAt([], 5.9);
      const moved = await badgeAt([{ key: 'c', target: 'content.center', action, atSec: 1.25 }], 5.9);
      expect(rest.w).toBeGreaterThan(0);
      for (const k of ['x', 'y', 'w', 'h'] as const) expect(Math.abs(moved[k] - rest[k])).toBeLessThanOrEqual(1);
      expect(moved.opacity).toBe(1);
    }, 60_000);
  }

  it('"reveal" keeps the element hidden before its cue', async () => {
    const before = await badgeAt([{ key: 'c', target: 'content.center', action: 'reveal', atSec: 3 }], 1);
    expect(before.opacity).toBe(0);
  }, 60_000);
});
