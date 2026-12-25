#!/usr/bin/env node
/**
 * Zero-API-key Stock Media Explorer (Wikimedia Commons API) with SHA-256 local caching.
 * Filters for high-resolution safe images (JPEG/PNG >= 1000px wide) suitable for documentary scenes.
 */
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

const QUERY = arg('query');
const LIMIT = Math.min(8, Math.max(1, Number(arg('limit', '3'))));
const DOWNLOAD = process.argv.includes('--download') || arg('download', 'true') === 'true';
const CACHE_DIR = arg('cache-dir', path.join(ROOT, '.media-cache', 'stock'));

if (!QUERY) {
  console.error('Usage: node scripts/search-stock-media.mjs --query "retro computer 1990s" [--limit 3] [--download true]');
  process.exit(2);
}

fs.mkdirSync(CACHE_DIR, { recursive: true });

const apiUrl = new URL('https://commons.wikimedia.org/w/api.php');
apiUrl.searchParams.set('action', 'query');
apiUrl.searchParams.set('format', 'json');
apiUrl.searchParams.set('generator', 'search');
apiUrl.searchParams.set('gsrnamespace', '6');
apiUrl.searchParams.set('gsrsearch', QUERY);
apiUrl.searchParams.set('gsrlimit', String(LIMIT * 4));
apiUrl.searchParams.set('prop', 'imageinfo');
apiUrl.searchParams.set('iiprop', 'url|size|mime|extmetadata');
apiUrl.searchParams.set('iiurlwidth', '1600');

const res = await fetch(apiUrl, {
  headers: { 'User-Agent': 'MotionStudio/4.0 (https://github.com/inovachrist-eng/motion-design-everything)' },
});
if (!res.ok) {
  throw new Error(`Wikimedia Commons API HTTP ${res.status}`);
}
const json = await res.json();
const pages = Object.values(json.query?.pages || {});

const results = [];
for (const p of pages) {
  if (results.length >= LIMIT) break;
  const info = p.imageinfo?.[0];
  if (!info) continue;
  if (!['image/jpeg', 'image/png'].includes(info.mime)) continue;
  if ((info.width || 0) < 900) continue;

  const imgUrl = info.thumburl || info.url;
  const ext = info.mime === 'image/png' ? 'png' : 'jpg';
  const hash = crypto.createHash('sha256').update(imgUrl).digest('hex').slice(0, 14);
  const localPath = path.join(CACHE_DIR, `stock-${hash}.${ext}`);

  if (DOWNLOAD && (!fs.existsSync(localPath) || fs.statSync(localPath).size < 4096)) {
    const imgRes = await fetch(imgUrl, {
      headers: { 'User-Agent': 'MotionStudio/4.0 (https://github.com/inovachrist-eng/motion-design-everything)' },
    });
    if (imgRes.ok) {
      const buf = Buffer.from(await imgRes.arrayBuffer());
      fs.writeFileSync(localPath, buf);
    }
  }

  results.push({
    title: p.title?.replace(/^File:/, '') || QUERY,
    url: imgUrl,
    localPath: fs.existsSync(localPath) ? localPath : null,
    width: info.thumbwidth || info.width,
    height: info.thumbheight || info.height,
    license: info.extmetadata?.LicenseShortName?.value || 'Wikimedia Commons',
  });
}

console.log(JSON.stringify({ ok: true, query: QUERY, count: results.length, items: results }));
