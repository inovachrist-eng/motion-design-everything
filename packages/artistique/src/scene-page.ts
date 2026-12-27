import fs from 'node:fs';
import path from 'node:path';

/** Images above this size would make each scene page slow to open. */
const MAX_IMAGE_BYTES = 12 * 1024 * 1024;
const MIME: Record<string, string> = { '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.png': 'image/png', '.webp': 'image/webp', '.svg': 'image/svg+xml' };

type Transcript = { sampleRate: number; words: { w: string; start: number; end: number }[] };
const isTranscript = (x: unknown): x is Transcript =>
  typeof (x as Transcript)?.sampleRate === 'number' && Array.isArray((x as Transcript)?.words);

/** Does the page read this import? Written `MDE.data.sales`, `MDE.media['shop']`, or through the spoken words. */
export function pageUses(page: string, group: 'data' | 'media', id: string, value?: unknown): boolean {
  if (isTranscript(value)) return /\bMDE\s*\.\s*(at|words)\b/.test(page);
  const name = id.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return new RegExp(`\\b${group}\\s*(\\.\\s*${name}(?![\\w$])|\\[\\s*['"\`]${name}['"\`]\\s*\\])`).test(page);
}

/** Imports read by the pages of the scenes ("data.sales", "assets.shop"). A missing file is reported by the check of files. */
export function importsReadByPages(
  spec: { scenes?: { customHtmlRef?: string }[]; imports?: { assets?: Record<string, unknown>; data?: Record<string, string> } },
  baseDir: string,
): Set<string> {
  const used = new Set<string>();
  const data = Object.entries(spec.imports?.data ?? {}).map(([k, src]) => {
    try {
      return [k, JSON.parse(fs.readFileSync(path.resolve(baseDir, src), 'utf8')) as unknown] as const;
    } catch {
      return [k, undefined] as const;
    }
  });
  for (const ref of new Set((spec.scenes ?? []).flatMap((s) => s.customHtmlRef ?? []))) {
    const file = path.resolve(baseDir, ref);
    if (!fs.existsSync(file)) continue;
    const page = fs.readFileSync(file, 'utf8');
    for (const k of Object.keys(spec.imports?.assets ?? {})) if (pageUses(page, 'media', k)) used.add(`assets.${k}`);
    for (const [k, value] of data) if (pageUses(page, 'data', k, value)) used.add(`data.${k}`);
  }
  return used;
}

/**
 * Runs before the author's page. The clock is the engine's own `seekTo`, defined later in the document:
 * the page only declares what to draw at a given second.
 */
function runtime(this: void, given: { data: unknown; media: unknown; words: { w: string; start: number; end: number }[]; startSec: number; durationSec: number | null }) {
  const plain = (s: string) => s.toLowerCase().replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}%]+$/gu, '');
  const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
  const draws: ((t: number) => void)[] = [];
  let broken: unknown;
  window.addEventListener('error', (e) => { broken ??= e.error ?? e.message; });
  let engine: ((t: number) => void) | undefined;
  Object.defineProperty(window, 'seekTo', {
    configurable: true,
    get: () => engine,
    set: (seek: (t: number) => void) => { engine = (t) => { if (broken) throw broken; seek(t); for (const draw of draws) draw(t); }; },
  });
  (window as unknown as { MDE: unknown }).MDE = {
    ...given,
    clamp,
    lerp: (a: number, b: number, x: number) => a + (b - a) * x,
    /** 0 before `start`, 1 after `start + sec`, straight in between. */
    seg: (t: number, start: number, sec: number) => clamp((t - start) / sec),
    /** The same, arriving softly. */
    enter: (t: number, start: number, sec = 0.5) => 1 - (1 - clamp((t - start) / sec)) ** 3,
    /** The same, soft at both ends: for what travels. */
    move: (t: number, start: number, sec = 0.8) => { const x = clamp((t - start) / sec); return x * x * (3 - 2 * x); },
    /** Second of this scene at which the voice says the nth such word. */
    at: (word: string, nth = 1) => {
      const hit = given.words.filter((w) => plain(w.w) === plain(word))[nth - 1];
      if (!hit) throw new Error(`MDE.at: "${word}" (${nth}) is not in the transcript`);
      return hit.start;
    },
    onTime: (draw: (t: number) => void) => { draws.push(draw); },
  };
}

/** Reads the page of a `custom-tailwind` scene and gives it the project's data, pictures and spoken words. */
export function loadScenePage(file: string, given: { data: Record<string, unknown>; assets: Record<string, string>; startSec: number; durationSec?: number | undefined }): string {
  if (!fs.existsSync(file)) throw new Error(`Scene page not found: ${file}`);
  const page = fs.readFileSync(file, 'utf8');
  const media: Record<string, string> = {};
  for (const [id, src] of Object.entries(given.assets)) {
    const mime = MIME[path.extname(src).toLowerCase()];
    if (!mime || !pageUses(page, 'media', id)) continue;
    const size = fs.statSync(src).size;
    if (size > MAX_IMAGE_BYTES) throw new Error(`Image "${id}" is too heavy for a scene page (${Math.round(size / 1048576)} MB, 12 at most)`);
    media[id] = `data:${mime};base64,${fs.readFileSync(src).toString('base64')}`;
  }
  const words = Object.values(given.data).filter(isTranscript)
    .flatMap((t) => t.words.map((w) => ({ w: w.w, start: w.start / t.sampleRate - given.startSec, end: w.end / t.sampleRate - given.startSec })));
  const data = Object.fromEntries(Object.entries(given.data).filter(([, v]) => !isTranscript(v)));
  const json = JSON.stringify({ data, media, words, startSec: given.startSec, durationSec: given.durationSec ?? null }).replace(/</g, '\\u003c').replace(/\u2028|\u2029/g, ' ');
  return `<script>(${runtime.toString()})(${json})</script>\n${page}`;
}
