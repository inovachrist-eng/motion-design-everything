#!/usr/bin/env node
/**
 * Free pictures, videos and sounds from the command line. Same code as the MCP tools search_stock_media and download_media.
 *   node scripts/search-stock-media.mjs --query "retro computer" [--kind image|video|audio] [--source commons|openverse|pexels] [--limit 8]
 *   node scripts/search-stock-media.mjs --download <id> --out <folder> [--name <file name>] [--max-mb 40]
 */
import { downloadMedia, searchMedia } from '../packages/mde-web/src/media.ts';

const arg = (name) => { const i = process.argv.indexOf(`--${name}`); return i >= 0 ? process.argv[i + 1] : undefined; };
const [query, id, out] = [arg('query'), arg('download'), arg('out')];
if (!query && !(id && out)) {
  console.error('Usage: --query "retro computer" [--kind image|video|audio] [--source …] [--limit 8]   or   --download <id> --out <folder> [--name …]');
  process.exit(2);
}
try {
  const result = id
    ? await downloadMedia(id, { outDir: out, name: arg('name'), ...(arg('max-mb') ? { maxMB: Number(arg('max-mb')) } : {}) })
    : await searchMedia(query, { kind: arg('kind'), source: arg('source'), limit: Number(arg('limit') ?? 8) });
  console.log(JSON.stringify({ ok: true, ...result }));
  if (result.items?.length === 0 && result.problems.length) process.exitCode = 1;
} catch (e) {
  console.error(e.message);
  process.exitCode = 1;
}
