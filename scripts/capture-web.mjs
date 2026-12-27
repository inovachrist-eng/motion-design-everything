#!/usr/bin/env node
/**
 * Playwright-Core Web Explorer & Live Site Capture for Motion Studio V4/V5 (.mde.json).
 * - Uses system Chrome binary (zero 300MB duplicate Chromium download).
 * - Every request of the page goes through the guarded proxy of packages/mde-web: public machines only.
 * - SHA-256 content-addressed caching in .media-cache/web/.
 */
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { openGuardedBrowser } from '../packages/mde-web/src/guarded-browser.ts';
import { parsePublicUrl, publicAddresses } from '../packages/mde-web/src/safe-fetch.ts';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');

/** Same rule as every other MDE request: only public machines. */
export async function assertSafePublicUrl(rawUrl) {
  const url = parsePublicUrl(rawUrl);
  await publicAddresses(url.hostname);
  return url.href;
}

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

async function main() {
  const URL_ARG = arg('url');
  const OUT = arg('out', '');
  const WIDTH = Number(arg('width', '1440'));
  const HEIGHT = Number(arg('height', '900'));
  const MAX_HEIGHT = Math.max(HEIGHT, Number(arg('max-height', '2400')));
  const FULL_PAGE = process.argv.includes('--full-page') || arg('full-page', 'false') === 'true';
  const COLOR_SCHEME = arg('color-scheme', 'light');
  const ACTIONS_JSON = arg('actions', '[]');
  const CHROME = arg('chrome', '');
  const CACHE_DIR = arg('cache-dir', path.join(process.env.MDE_CACHE_DIR ?? path.join(ROOT, '.media-cache'), 'web'));

  if (!URL_ARG) {
    console.error('Usage: node scripts/capture-web.mjs --url <https://...> [--full-page] [--width 1440] [--height 900]');
    process.exit(2);
  }

  const safeUrl = await assertSafePublicUrl(URL_ARG);

  fs.mkdirSync(CACHE_DIR, { recursive: true });
  const key = crypto
    .createHash('sha256')
    .update(`${safeUrl}|${WIDTH}x${HEIGHT}|${FULL_PAGE}|${COLOR_SCHEME}|${ACTIONS_JSON}`)
    .digest('hex')
    .slice(0, 16);

  const targetPath = OUT || path.join(CACHE_DIR, `web-${key}.png`);
  fs.mkdirSync(path.dirname(targetPath), { recursive: true });

  if (fs.existsSync(targetPath) && fs.statSync(targetPath).size > 4096 && !process.argv.includes('--force')) {
    console.log(
      JSON.stringify({
        ok: true,
        cached: true,
        url: safeUrl,
        path: targetPath,
        width: WIDTH,
        height: HEIGHT,
        fullPage: FULL_PAGE,
      }),
    );
    process.exit(0);
  }

  let actions = [];
  try {
    actions = JSON.parse(ACTIONS_JSON);
  } catch {
    actions = [];
  }

  const { browser, close } = await openGuardedBrowser({ chrome: CHROME });

  try {
    const context = await browser.newContext({
      viewport: { width: WIDTH, height: HEIGHT },
      colorScheme: COLOR_SCHEME === 'dark' ? 'dark' : 'light',
      deviceScaleFactor: 1,
    });
    const page = await context.newPage();

    await page.goto(safeUrl, { waitUntil: 'networkidle', timeout: 30_000 }).catch(async () => {
      await page.goto(safeUrl, { waitUntil: 'domcontentloaded', timeout: 25_000 });
    });
    await page.waitForTimeout(900);

    for (const act of actions) {
      if (act.type === 'wait') {
        await page.waitForTimeout(Number(act.ms || 500));
      } else if (act.type === 'click' && act.selector) {
        await page.locator(act.selector).first().click({ timeout: 5000 }).catch(() => {});
      } else if (act.type === 'hover' && act.selector) {
        await page.locator(act.selector).first().hover({ timeout: 5000 }).catch(() => {});
      } else if (act.type === 'scrollTo') {
        await page.evaluate((y) => window.scrollTo({ top: y, behavior: 'instant' }), Number(act.y || 0));
        await page.waitForTimeout(400);
      } else if (act.type === 'dismissCookies') {
        const btn = page
          .locator('button:has-text("Accept"), button:has-text("Accepter"), button:has-text("OK"), button:has-text("Got it")')
          .first();
        await btn.click({ timeout: 2000 }).catch(() => {});
      }
    }

    const title = await page.title().catch(() => safeUrl);
    if (FULL_PAGE) {
      const docHeight = await page.evaluate(() => document.documentElement.scrollHeight).catch(() => HEIGHT);
      const clippedH = Math.min(Math.max(HEIGHT, docHeight), MAX_HEIGHT);
      await page.screenshot({
        path: targetPath,
        clip: { x: 0, y: 0, width: WIDTH, height: clippedH },
        type: 'png',
      });
    } else {
      await page.screenshot({ path: targetPath, fullPage: false, type: 'png' });
    }
    const sizeBytes = fs.statSync(targetPath).size;

    console.log(
      JSON.stringify({
        ok: true,
        cached: false,
        url: safeUrl,
        title,
        path: targetPath,
        width: WIDTH,
        height: HEIGHT,
        fullPage: FULL_PAGE,
        sizeBytes,
      }),
    );
  } finally {
    await close();
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch((err) => {
    console.error(err?.message || err);
    process.exit(1);
  });
}
