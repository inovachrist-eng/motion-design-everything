#!/usr/bin/env node
/**
 * Playwright-Core Web Explorer & Live Site Capture for Motion Studio V4/V5 (.mde.json).
 * - Uses system Chrome binary (zero 300MB duplicate Chromium download).
 * - Full SSRF protection: scheme check, hostname blocklist, DNS private IP check, redirect route guard.
 * - SHA-256 content-addressed caching in .media-cache/web/.
 */
import crypto from 'node:crypto';
import dns from 'node:dns/promises';
import fs from 'node:fs';
import net from 'node:net';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { chromium } from 'playwright-core';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');

export function isPrivateIp(rawIp) {
  const ip = String(rawIp || '').trim().toLowerCase().replace(/^\[|\]$/g, '');
  if (!ip) return true;
  if (ip === '::1' || ip === '::' || ip === '0.0.0.0') return true;
  if (ip.startsWith('fc') || ip.startsWith('fd') || ip.startsWith('fe80:')) return true;

  const v4 = ip.startsWith('::ffff:') ? ip.slice(7) : ip;
  if (net.isIPv4(v4)) {
    const parts = v4.split('.').map(Number);
    const [a, b] = parts;
    if (a === 0 || a === 10 || a === 127) return true;
    if (a === 169 && b === 254) return true;
    if (a === 172 && b >= 16 && b <= 31) return true;
    if (a === 192 && b === 168) return true;
    if (a === 100 && b >= 64 && b <= 127) return true;
    return false;
  }
  return false;
}

export async function assertSafePublicUrl(rawUrl, opts = {}) {
  let parsed;
  try {
    parsed = new URL(rawUrl);
  } catch {
    throw new Error(`SSRF blocked: invalid URL "${rawUrl}"`);
  }

  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') {
    throw new Error(`SSRF blocked: disallowed protocol "${parsed.protocol}"`);
  }

  const host = parsed.hostname.toLowerCase().replace(/^\[|\]$/g, '');
  if (
    !host ||
    host === 'localhost' ||
    host.endsWith('.localhost') ||
    host.endsWith('.local') ||
    host.endsWith('.internal')
  ) {
    throw new Error(`SSRF blocked: disallowed local hostname "${host}"`);
  }

  if (net.isIP(host)) {
    if (isPrivateIp(host)) {
      throw new Error(`SSRF blocked: private/loopback IP "${host}"`);
    }
    return parsed.href;
  }

  if (!opts.skipDns) {
    const records = await dns.lookup(host, { all: true }).catch(() => {
      throw new Error(`SSRF blocked: DNS lookup failed for "${host}"`);
    });
    if (!records.length) {
      throw new Error(`SSRF blocked: no DNS records for "${host}"`);
    }
    for (const rec of records) {
      if (isPrivateIp(rec.address)) {
        throw new Error(`SSRF blocked: "${host}" resolved to private IP "${rec.address}"`);
      }
    }
  }

  return parsed.href;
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
  const CHROME = arg(
    'chrome',
    process.env.CHROME_PATH || 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
  );
  const CACHE_DIR = arg('cache-dir', path.join(ROOT, '.media-cache', 'web'));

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

    await page.route('**/*', async (route) => {
      const reqUrl = route.request().url();
      if (reqUrl.startsWith('data:') || reqUrl.startsWith('blob:')) {
        await route.continue();
        return;
      }
      try {
        await assertSafePublicUrl(reqUrl, { skipDns: !route.request().isNavigationRequest() });
        await route.continue();
      } catch {
        await route.abort('blockedbyclient');
      }
    });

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
    await browser.close();
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch((err) => {
    console.error(err?.message || err);
    process.exit(1);
  });
}
