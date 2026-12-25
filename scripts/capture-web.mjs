#!/usr/bin/env node
/**
 * Playwright-Core Web Explorer & Live Site Capture for Motion Studio V4 (.mde.json).
 * Uses the system Chrome binary (zero 300MB duplicate Chromium download).
 * Supports declarative navigation actions (click, hover, scrollTo, dismissCookies, setColorScheme, wait)
 * and SHA-256 content-addressed caching in .media-cache/web/.
 */
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

const URL = arg('url');
const OUT = arg('out', '');
const WIDTH = Number(arg('width', '1440'));
const HEIGHT = Number(arg('height', '900'));
const FULL_PAGE = process.argv.includes('--full-page') || arg('full-page', 'false') === 'true';
const COLOR_SCHEME = arg('color-scheme', 'light');
const ACTIONS_JSON = arg('actions', '[]');
const CHROME = arg(
  'chrome',
  process.env.CHROME_PATH || 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
);
const CACHE_DIR = arg('cache-dir', path.join(ROOT, '.media-cache', 'web'));

if (!URL) {
  console.error('Usage: node scripts/capture-web.mjs --url <https://...> [--full-page] [--width 1440] [--height 900]');
  process.exit(2);
}

fs.mkdirSync(CACHE_DIR, { recursive: true });
const key = crypto
  .createHash('sha256')
  .update(`${URL}|${WIDTH}x${HEIGHT}|${FULL_PAGE}|${COLOR_SCHEME}|${ACTIONS_JSON}`)
  .digest('hex')
  .slice(0, 16);

const targetPath = OUT || path.join(CACHE_DIR, `web-${key}.png`);
fs.mkdirSync(path.dirname(targetPath), { recursive: true });

if (fs.existsSync(targetPath) && fs.statSync(targetPath).size > 4096 && !process.argv.includes('--force')) {
  console.log(
    JSON.stringify({
      ok: true,
      cached: true,
      url: URL,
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

const browser = await chromium.launch({
  executablePath: CHROME,
  headless: true,
  args: ['--no-first-run', '--no-default-browser-check', '--disable-gpu-sandbox'],
});

try {
  const context = await browser.newContext({
    viewport: { width: WIDTH, height: HEIGHT },
    colorScheme: COLOR_SCHEME === 'dark' ? 'dark' : 'light',
    deviceScaleFactor: 1,
  });
  const page = await context.newPage();
  await page.goto(URL, { waitUntil: 'networkidle', timeout: 30_000 }).catch(async () => {
    await page.goto(URL, { waitUntil: 'domcontentloaded', timeout: 25_000 });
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

  const title = await page.title().catch(() => URL);
  await page.screenshot({ path: targetPath, fullPage: FULL_PAGE, type: 'png' });
  const sizeBytes = fs.statSync(targetPath).size;

  console.log(
    JSON.stringify({
      ok: true,
      cached: false,
      url: URL,
      title,
      path: targetPath,
      width: WIDTH,
      height: HEIGHT,
      fullPage: FULL_PAGE,
      sizeBytes,
    }),
  );
} finally {
  await browser.close();
}
