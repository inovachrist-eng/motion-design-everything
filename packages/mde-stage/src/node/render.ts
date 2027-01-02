import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';
import { chromium, type Browser, type CDPSession, type Page } from 'playwright-core';
import { compileProject, type CompileResult } from '../../../mde-core/src/compile.ts';
import type { IrProject, IrSequence } from '../../../mde-core/src/ir.ts';
import { estimateProbe, type Face, type MeasureProbe } from '../../../mde-core/src/layout.ts';
import type { CompileInput } from '../../../mde-core/src/structure.ts';
import { frameToTick, nearestFrame, secToTick, tickToSec, ticksPerFrame } from '../../../mde-core/src/ticks.ts';
import type { Plans } from '../../../mde-core/src/node/load-project.ts';
import type * as StageApi from '../stage.ts';
import type { StageAsset } from '../stage.ts';
import { FONT_FACES } from '../theme.ts';
import { drawingFlags, findChrome } from './chrome.ts';
import { extractFrames } from './frames.ts';

declare global { interface Window { mde8: typeof StageApi } }

const HERE = path.dirname(fileURLToPath(import.meta.url));
const FONTS = path.resolve(HERE, '../../fonts');
const ORIGIN = 'http://mde8.localhost';
const CHROME = findChrome();
const MIME: Record<string, string> = { '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.png': 'image/png', '.webp': 'image/webp', '.woff2': 'font/woff2' };

const CODEC = 'avc1.640028';
let bundle: Promise<string> | null = null;
const stageBundle = () => (bundle ??= build({
  // Paths appear in the bundle, and the bundle is part of the cache keys: never depend on the current folder.
  absWorkingDir: HERE,
  entryPoints: [path.resolve(HERE, '../stage.ts')], bundle: true, write: false, format: 'iife', globalName: 'mde8', target: 'chrome120', logLevel: 'silent',
}).then((r) => r.outputFiles[0]!.text));

export interface Stage {
  page: Page;
  /** Compiles with real text widths. */
  compile(input: CompileInput): Promise<CompileResult>;
  load(ir: IrProject, sequence: IrSequence): Promise<void>;
  frame(index: number): Promise<Buffer>;
  seek(index: number): Promise<void>;
  /** Encodes these pictures inside Chrome (capture "canvas" only). */
  encode(frames: number[], rate: number, quantizer: number): Promise<Buffer>;
  /** Graphics chip able to do it, or null. */
  chip(): Promise<string | null>;
  /** A visible notice on every picture (drafts with errors). */
  banner(text: string): Promise<void>;
  /** Everything but the project that can change a picture. */
  version: string;
  close(): Promise<void>;
}

/** `files`: asset id → absolute path. Nothing is ever fetched from the network. */
export async function openStage(options: { files?: Record<string, string>; /** Pictures cut into depth planes. */ plans?: Record<string, Plans>; credits?: Record<string, string>; cacheDir?: string; scale?: number; capture?: 'png' | 'jpeg' | 'canvas' } = {}): Promise<Stage> {
  const files = options.files ?? {};
  const served = new Map<string, string>(FONT_FACES.map((f) => [`/fonts/${f.file}`, path.join(FONTS, f.file)]));
  const js = await stageBundle();
  const browser: Browser = await chromium.launch({ executablePath: CHROME, args: ['--incognito', '--force-device-scale-factor=1', '--hide-scrollbars', '--font-render-hinting=none', '--disable-lcd-text', '--force-color-profile=srgb', '--disable-frame-rate-limit', '--disable-gpu-vsync', ...drawingFlags(CHROME)] });
  try {
    const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: options.scale ?? 1 });
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const css = FONT_FACES.map((f) => `@font-face{font-family:"${f.family}";src:url(/fonts/${f.file}) format("woff2");font-weight:${f.weight}}`).join('');
    await page.route('**/*', (route) => {
      const { origin, pathname } = new URL(route.request().url());
      if (origin === ORIGIN && pathname === '/') return route.fulfill({ contentType: 'text/html; charset=utf-8', body: `<!doctype html><meta charset="utf-8"><style>${css}</style><body></body>` });
      const file = served.get(decodeURIComponent(pathname)) ?? [...served].filter(([k]) => k.endsWith('/*') && pathname.startsWith(k.slice(0, -1))).map(([k, dir]) => path.join(dir, path.basename(pathname.slice(k.length - 1))))[0];
      if (origin !== ORIGIN || !file || !fs.existsSync(file)) {
        errors.push(`Blocked request: ${route.request().url()}`);
        return route.abort();
      }
      return route.fulfill({ contentType: MIME[path.extname(file).toLowerCase()] ?? 'application/octet-stream', body: fs.readFileSync(file) });
    });
    await page.goto(`${ORIGIN}/`);
    await page.addScriptTag({ content: js });
    // A missing font would silently change every width.
    const missing = await page.evaluate(async (faces) => {
      const bad: string[] = [];
      for (const f of faces) {
        const got = await document.fonts.load(`${f.weight.split(' ').at(-1)} 40px "${f.family}"`, '207 % é');
        if (!got.length) bad.push(f.family);
      }
      return bad;
    }, FONT_FACES);
    if (missing.length) throw new Error(`Police absente : ${missing.join(', ')}`);
    const cdp: CDPSession = await page.context().newCDPSession(page);
    let fps = { num: 24, den: 1 };
    const check = () => { if (errors.length) throw new Error(`Plateau : ${errors.join(' | ')}`); };

    const seek = async (index: number) => {
      await page.evaluate((t) => window.mde8.renderAt(t), frameToTick(index, fps));
      check();
    };
    let last: Buffer | null = null;
    let notice = '';
    const showNotice = () => page.evaluate((text) => {
      document.querySelector('[data-banner]')?.remove();
      if (!text) return;
      const b = document.createElement('div');
      b.dataset.banner = '';
      b.textContent = text;
      b.style.cssText = 'position:absolute;left:0;top:0;width:1920px;padding:14px 0;background:#C83E2B;color:#fff;font:700 34px "MDE Text";text-align:center;z-index:99';
      (document.querySelector('[data-stage]') ?? document.body).append(b);
    }, notice);
    const fonts = FONT_FACES.map((f) => fs.readFileSync(path.join(FONTS, f.file)));
    const version = `chrome ${browser.version()} stage ${[js, ...fonts].reduce((h, x) => h.update(x), crypto.createHash('sha256')).digest('hex').slice(0, 16)}`;
    return {
      page,
      version,
      seek,
      async banner(text) { notice = text; await showNotice(); },
      async compile(input) {
        const widths = new Map<string, number>();
        // The compiler is pure: run it, measure what it asked for, and repeat until nothing is missing.
        for (let pass = 0; pass < 12; pass++) {
          const wanted = new Map<string, { text: string; px: number; face: Face }>();
          const probe: MeasureProbe = {
            basis: 'browser',
            width(text, px, face) {
              const k = `${face}|${px}|${text}`;
              const w = widths.get(k);
              if (w !== undefined) return w;
              wanted.set(k, { text, px, face });
              return estimateProbe.width(text, px, face);
            },
          };
          const result = compileProject(input, { probe });
          if (!wanted.size) return result;
          const got = await page.evaluate((items) => window.mde8.measure(items), [...wanted.values()]);
          [...wanted.keys()].forEach((k, i) => widths.set(k, got[i]!));
          check();
        }
        throw new Error('Text measurement does not converge');
      },
      async load(ir, sequence) {
        fps = ir.fps;
        const assets: Record<string, StageAsset> = {};
        const serve = (id: string, f: string) => { const url = `/plans/${encodeURIComponent(id)}/${f}`; served.set(decodeURIComponent(url), path.join(options.plans![id]!.dir, f)); return url; };
        for (const o of sequence.objects.filter((x) => x.register === 'media')) {
          const id = String(o.props.asset);
          const file = files[id];
          if (!file) throw new Error(`Fichier absent pour « ${id} »`);
          const credit = options.credits?.[id];
          if (o.kind === 'clip') {
            const count = nearestFrame(o.life.exit, fps) - nearestFrame(o.life.enter, fps);
            const dir = extractFrames(file, count, fps, options.cacheDir ?? path.join(path.dirname(file), '.mde8-frames'));
            served.set(`/clips/${encodeURIComponent(id)}/*`, dir);
            assets[id] = { frames: { url: `/clips/${encodeURIComponent(id)}/%05d.jpg`, count: fs.readdirSync(dir).filter((f) => f.endsWith('.jpg')).length }, ...(credit ? { credit } : {}) };
          } else {
            const url = `/media/${encodeURIComponent(id)}${path.extname(file)}`;
            served.set(decodeURIComponent(url), file);
            const plans = ir.look === 'depth' ? options.plans?.[id] : undefined;
            assets[id] = { url: plans ? serve(id, plans.plans[0]!.file) : url, ...(credit ? { credit } : {}), ...(plans ? { planes: plans.plans.map((p) => ({ url: serve(id, p.file), depth: p.depth })) } : {}) };
          }
        }
        for (const { decor: id } of sequence.stations) {
          if (!id) continue;
          const plans = options.plans?.[id];
          if (!plans) throw new Error(`Décor absent pour « ${id} »`);
          const credit = options.credits?.[id];
          assets[id] = { ...assets[id], ...(credit ? { credit } : {}), decor: Object.fromEntries(Object.entries(plans.decor).map(([mood, f]) => [mood, serve(id, f)])) };
        }
        await page.evaluate((x) => window.mde8.load(x), { sequence, assets, ticksPerFrame: ticksPerFrame(fps), canvas: options.capture === 'canvas' });
        await showNotice();
        check();
      },
      async encode(frames, rate, quantizer) {
        const { data, space } = await page.evaluate((o) => window.mde8.encode(o), { ticks: frames.map((f) => frameToTick(f, fps)), fps: rate, codec: CODEC, quantizer });
        check();
        // Written in the film: a player that guesses the colours gets the reds wrong.
        if (space?.matrix !== 'bt709' || space.fullRange !== false) throw new Error(`Couleurs inattendues : ${JSON.stringify(space)}`);
        return Buffer.from(data, 'base64');
      },
      chip: () => page.evaluate((c) => window.mde8.chip(c), CODEC),
      async frame(index) {
        const changed = await page.evaluate(async (t) => { await window.mde8.renderAt(t); return window.mde8.changedSinceCapture(); }, frameToTick(index, fps));
        check();
        if (!changed && last) return last;
        const { data } = await cdp.send('Page.captureScreenshot', {
          ...(options.capture === 'jpeg' ? { format: 'jpeg', quality: 98 } : { format: 'png', optimizeForSpeed: true }),
          // Left alone, Chrome ignores the smaller size of drafts.
          ...(options.scale && options.scale !== 1 ? { clip: { x: 0, y: 0, width: 1920, height: 1080, scale: options.scale } } : {}),
        });
        return (last = Buffer.from(data, 'base64'));
      },
      close: () => browser.close(),
    };
  } catch (e) {
    await browser.close();
    throw e;
  }
}

export interface PreviewFrameOptions {
  /** Image format returned in the buffer (defaults to `'png'`). */
  format?: 'png' | 'jpeg';
  /** JPEG quality (1-100) when `format` is `'jpeg'`. */
  quality?: number;
  /** Previously loaded sequence, to skip redundant `stage.load` calls. */
  loadedSequence?: IrSequence | null;
  /** Force reloading the sequence even if `loadedSequence` matches. */
  forceReload?: boolean;
  /** Optional banner message shown on the captured frame. */
  banner?: string;
}

export interface PreviewFrameResult {
  buffer: Buffer;
  format: 'png' | 'jpeg';
  frame: number;
  timeSec: number;
  sequenceKey: string;
  sequence: IrSequence;
  loaded: boolean;
}

/**
 * Finds the sequence covering `timeSec`, loads it into `stage` when needed,
 * seeks to the exact frame, and captures a PNG/JPEG `Buffer`.
 */
export async function previewFrameAt(
  stage: Stage,
  ir: IrProject,
  timeSec: number,
  opts: PreviewFrameOptions = {},
): Promise<PreviewFrameResult> {
  if (!ir.sequences.length) {
    throw new Error('Film has no sequences to preview');
  }
  const safeSec = Number.isFinite(timeSec) ? Math.max(0, timeSec) : 0;
  const maxTick = Math.max(0, ir.totalTicks);
  const clampedTick = Math.min(secToTick(safeSec), maxTick);
  const sequence =
    ir.sequences.find((s) => clampedTick >= s.start && clampedTick < s.end) ??
    (clampedTick >= maxTick ? ir.sequences.at(-1)! : ir.sequences[0]!);

  const loaded = Boolean(opts.forceReload || opts.loadedSequence !== sequence);
  if (loaded) {
    if (opts.banner) await stage.banner(opts.banner);
    await stage.load(ir, sequence);
  }

  const maxFrame = Math.max(0, nearestFrame(maxTick, ir.fps) - 1);
  const frame = Math.min(Math.max(0, nearestFrame(clampedTick, ir.fps)), maxFrame);
  await stage.seek(frame);

  const format = opts.format ?? 'png';
  let buffer: Buffer;
  if (format === 'jpeg') {
    buffer = await stage.page.screenshot({ type: 'jpeg', quality: opts.quality ?? 90 });
  } else {
    buffer = await stage.frame(frame);
  }
  return {
    buffer,
    format,
    frame,
    timeSec: tickToSec(frameToTick(frame, ir.fps)),
    sequenceKey: sequence.key,
    sequence,
    loaded,
  };
}
