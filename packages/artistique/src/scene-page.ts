import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { readPage } from './scene-react.ts';
import { filesOf } from './moteur-3d.ts';
import { checkUses, pageOfUses, usesOf, type SceneWithUse, scene3dOf } from './scene-use.ts';
import { extractFrames } from '../../mde-stage/src/node/frames.ts';

/** Images above this size would make each scene page slow to open. */
const MAX_IMAGE_BYTES = 12 * 1024 * 1024;
const MIME: Record<string, string> = { '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.png': 'image/png', '.webp': 'image/webp', '.svg': 'image/svg+xml' };
const CLIP = /\.(mp4|webm|mov)$/i;
/** Longer clips are cut before: a page scene never lasts more. */
const MAX_CLIP_SEC = 20;
const CLIP_FPS = 30;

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
  spec: { scenes?: SceneWithUse[]; imports?: { assets?: Record<string, unknown>; data?: Record<string, string> } },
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
  const pages: string[] = [];
  for (const ref of new Set((spec.scenes ?? []).flatMap((s) => s.customHtmlRef ?? []))) {
    const file = path.resolve(baseDir, ref);
    if (fs.existsSync(file)) pages.push(readPage(file, baseDir));
  }
  // One that is wrong is reported by its own check.
  for (const s of spec.scenes ?? []) if (usesOf(s) && !checkUses(s, spec.imports, baseDir).length) pages.push(pageOfUses(s, spec.imports, baseDir));
  for (const s of spec.scenes ?? []) for (const k of filesOf(scene3dOf(s))) used.add(`assets.${k}`);
  for (const page of pages) {
    for (const k of Object.keys(spec.imports?.assets ?? {})) if (pageUses(page, 'media', k)) used.add(`assets.${k}`);
    for (const [k, value] of data) if (pageUses(page, 'data', k, value)) used.add(`data.${k}`);
  }
  return used;
}

/**
 * Runs before the author's page. The clock is the engine's own `seekTo`, defined later in the document:
 * the page only declares what to draw at a given second.
 */
function runtime(this: void, given: { data: unknown; media: unknown; words: { w: string; start: number; end: number }[]; startSec: number; durationSec: number | null; bpm: number | null }) {
  const plain = (s: string) => s.toLowerCase().replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}%]+$/gu, '');
  const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
  const draws: ((t: number) => void)[] = [];
  // Pictures of clips still being decoded: the engine photographs the page only once they are drawn.
  // What an earlier call started and has not finished still counts: the page draws second 0 by itself before the engine asks for it.
  const pending = new Set<Promise<void>>();
  const hold = (work: Promise<void>) => { pending.add(work); work.then(() => pending.delete(work), () => {}); };
  const settled = () => Promise.all(pending).catch((e) => { pending.clear(); throw e; });
  const shown = new WeakMap<HTMLCanvasElement, string>();
  const ready = new Map<string, Promise<HTMLImageElement>>();
  const picture = (url: string) => {
    let p = ready.get(url);
    if (!p) {
      const img = new Image();
      img.src = url;
      p = img.decode().then(() => img, () => { throw new Error(`Clip picture not readable: ${url}`); });
      ready.set(url, p);
      if (ready.size > 24) ready.delete(ready.keys().next().value!);
    }
    return p;
  };
  let broken: unknown;
  window.addEventListener('error', (e) => { broken ??= e.error ?? e.message; });
  let engine: ((t: number) => unknown) | undefined;
  Object.defineProperty(window, 'seekTo', {
    configurable: true,
    get: () => engine,
    set: (seek: (t: number) => void) => { engine = (t) => { if (broken) throw broken; seek(t); for (const draw of draws) draw(t); return pending.size ? settled() : undefined; }; },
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
    /** Draws a clip (`MDE.media.shop`) in a canvas at the given second of the clip. Past its end is an error, not a frozen picture. */
    play: (canvas: HTMLCanvasElement, clip: { url: string; count: number; fps: number }, sec: number) => {
      // The engine gives the second with four decimals: 0.0333 is still the second picture.
      const n = Math.floor(sec * clip.fps + 4e-3) + 1;
      if (!clip?.url) throw new Error('MDE.play: this media is not a clip');
      if (n < 1 || n > clip.count) throw new Error(`MDE.play: second ${sec.toFixed(2)} is outside the clip (${(clip.count / clip.fps).toFixed(2)} s)`);
      const at = (i: number) => `${clip.url}${String(i).padStart(5, '0')}.jpg`;
      if (shown.get(canvas) === at(n)) return;
      shown.set(canvas, at(n));
      if (n < clip.count) picture(at(n + 1)).catch(() => {});
      hold(picture(at(n)).then((img) => {
        if (shown.get(canvas) !== at(n)) return;
        if (canvas.width !== img.naturalWidth) { canvas.width = img.naturalWidth; canvas.height = img.naturalHeight; }
        canvas.getContext('2d')!.drawImage(img, 0, 0);
      }));
    },
    /** The picture is taken only once this is done: for what a scene loads or prepares by itself. */
    wait: (work: Promise<unknown>) => { hold(work.then(() => undefined)); },
    onTime: (draw: (t: number) => void) => { draws.push(draw); },
  };
}

/** Width and height of a JPEG, read in its first bytes: a component frames a face without waiting for the picture. */
function sizeOfJpeg(file: string): { width: number; height: number } | undefined {
  if (!fs.existsSync(file)) return undefined;
  const b = fs.readFileSync(file);
  for (let i = 2; i + 9 < b.length && b[i] === 0xff; i += 2 + b.readUInt16BE(i + 2)) {
    const kind = b[i + 1]!;
    if (kind >= 0xc0 && kind <= 0xcf && ![0xc4, 0xc8, 0xcc].includes(kind)) return { width: b.readUInt16BE(i + 7), height: b.readUInt16BE(i + 5) };
  }
  return undefined;
}

/** Reads the page of a `custom-tailwind` scene and gives it the project's data, pictures and spoken words. */
export function loadScenePage(from: string | { page: string }, given: { data: Record<string, unknown>; assets: Record<string, string>; startSec: number; durationSec?: number | undefined; bpm?: number | undefined; root?: string }): string {
  if (typeof from === 'string' && !fs.existsSync(from)) throw new Error(`Scene page not found: ${from}`);
  const page = typeof from === 'string' ? readPage(from, given.root ?? path.dirname(from)) : from.page;
  const media: Record<string, string | { url: string; count: number; fps: number; width?: number; height?: number }> = {};
  for (const [id, src] of Object.entries(given.assets)) {
    if (!pageUses(page, 'media', id)) continue;
    if (CLIP.test(src)) {
      const dir = extractFrames(src, MAX_CLIP_SEC * CLIP_FPS, { num: CLIP_FPS, den: 1 }, path.resolve(process.env.MDE_CACHE_DIR ?? '.media-cache', 'mde8/clips'));
      // The render server turns file:/// links into its own, so the folder link stays whole.
      media[id] = { url: `${pathToFileURL(dir).href}/`, count: fs.readdirSync(dir).filter((f) => f.endsWith('.jpg')).length, fps: CLIP_FPS, ...sizeOfJpeg(path.join(dir, '00001.jpg')) };
      continue;
    }
    const mime = MIME[path.extname(src).toLowerCase()];
    if (!mime) continue;
    const size = fs.statSync(src).size;
    if (size > MAX_IMAGE_BYTES) throw new Error(`Image "${id}" is too heavy for a scene page (${Math.round(size / 1048576)} MB, 12 at most)`);
    media[id] = `data:${mime};base64,${fs.readFileSync(src).toString('base64')}`;
  }
  // A scene written in JSON names what it reads: it only carries that, so a change elsewhere does not draw it again.
  const reads = ([k, v]: [string, unknown]) => typeof from === 'string' || pageUses(page, 'data', k, v) || (!isTranscript(v) && /\bMDE\s*\.\s*data\b(?!\s*(\.|\[\s*["'`]))/.test(page));
  const carried = Object.entries(given.data).filter(reads);
  const words = carried.map(([, v]) => v).filter(isTranscript)
    .flatMap((t) => t.words.map((w) => ({ w: w.w, start: w.start / t.sampleRate - given.startSec, end: w.end / t.sampleRate - given.startSec })));
  const data = Object.fromEntries(carried.filter(([, v]) => !isTranscript(v)));
  const json = JSON.stringify({ data, media, words, startSec: given.startSec, durationSec: given.durationSec ?? null, bpm: given.bpm ?? null }).replace(/</g, '\\u003c').replace(/\u2028|\u2029/g, ' ');
  return `<script>(${runtime.toString()})(${json})</script>\n${page}`;
}
