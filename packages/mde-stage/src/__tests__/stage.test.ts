import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { film, manifest, saysOf, transcriptOf, validInput, beat, textObj, type Json } from '../../../mde-core/src/__tests__/fixtures.ts';
import type { IrProject } from '../../../mde-core/src/ir.ts';
import { nearestFrame, ticksPerFrame } from '../../../mde-core/src/ticks.ts';
import { psnr } from '../node/compare.ts';
import { openStage, type Stage } from '../node/render.ts';

let dir: string;
let files: Record<string, string>;
let stage: Stage;
const SHOWN = 24;

/** Number → bar → photo → diagram, plus a clip whose brightness tells which frame is shown. */
function tour(): { project: Json; transcript: Json; assets: Json } {
  const x = validInput();
  const scenes = x.project.acts[0].sequences[0].scenes;
  scenes[1].beats.pop();
  scenes.push({ key: 'place', idea: 'Un lieu', beats: [{ key: 'street', say: 'Et pourtant, à Tokyo, personne ne panique.', function: 'context', show: [{ key: 'tokyo', kind: 'photo', asset: 'still', place: 'full', exitMotion: 'cut-with-scene' }], camera: { mode: 'track', subject: 'tokyo', framing: 'wide' } }] });
  scenes.push({ key: 'why', idea: 'Le mécanisme', beats: [{ key: 'flow', say: 'La dette et la richesse donnent un simple ratio.', function: 'mechanism', show: [{ key: 'schema', kind: 'flow', place: 'main', exitMotion: 'cut-with-scene', nodes: [{ id: 'a', label: 'Dette', on: 'dette' }, { id: 'b', label: 'PIB', on: 'richesse' }, { id: 'c', label: '207 %', on: 'ratio' }], links: [['a', 'c'], ['b', 'c']] }], camera: { mode: 'track', subject: 'schema', framing: 'wide' } }] });
  scenes.push({ key: 'life', idea: 'Le quotidien', beats: [{ key: 'clip', say: 'Dans la rue la vie continue comme avant.', function: 'context', show: [{ key: 'film', kind: 'clip', asset: 'clip', place: 'full', exitMotion: 'cut-with-scene' }], camera: { mode: 'track', subject: 'film', framing: 'wide' } }] });
  x.project.assets = { still: { src: 'a', manifest: 'a' }, clip: { src: 'b', manifest: 'b' } };
  x.transcript = transcriptOf(saysOf(x.project));
  x.assets = { still: { exists: true, manifest: manifest() }, clip: { exists: true, durationSec: 6, manifest: manifest() } };
  return x;
}
let ir: IrProject;
const seq = () => ir.sequences[0]!;
const at = (t: number) => stage.page.evaluate((x) => window.mde8.renderAt(x), t);
const boxes = (s: string) => stage.page.evaluate((x) => window.mde8.inspect(x), s);

beforeAll(async () => {
  dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde8-stage-'));
  files = { still: path.join(dir, 'still.png'), clip: path.join(dir, 'clip.mp4') };
  execFileSync('ffmpeg', ['-v', 'error', '-f', 'lavfi', '-i', 'testsrc2=s=1920x1080', '-frames:v', '1', files.still!]);
  execFileSync('ffmpeg', ['-v', 'error', '-f', 'lavfi', '-i', 'color=black:s=320x180:r=24:d=6,format=yuv420p,geq=lum=30+mod(N\\,16)*12:cb=128:cr=128', '-c:v', 'libx264', '-qp', '0', files.clip!]);
  stage = await openStage({ files, cacheDir: path.join(dir, 'frames') });
  const res = await stage.compile(tour());
  expect(res.diagnostics.filter((d) => d.severity === 'error')).toEqual([]);
  ir = res.ir!;
  await stage.load(ir, seq());
}, 60_000);
afterAll(async () => {
  await stage?.close();
  fs.rmSync(dir, { recursive: true, force: true });
});

describe('stage, in a real Chrome', { timeout: 60_000 }, () => {
  it('measures real text widths, and draws exactly what was measured', async () => {
    expect(ir.measuredBy).toBe('browser');
    const chart = seq().objects.find((o) => o.key === 'chart')!;
    await at(chart.life.exitStart - 1);
    const drawn = (await boxes('[data-obj="chart"] [data-text="fr.value"]'))[0]!;
    const plan = chart.texts.find((t) => t.id === 'fr.value')!.box;
    const cam = await stage.page.evaluate(() => new DOMMatrix(getComputedStyle(document.querySelector('[data-world]')!).transform).a);
    expect(Math.abs(drawn.w / cam - plan.w)).toBeLessThan(0.5);
  });

  it('a carried figure lands within 1 px of its destination, without a jump', async () => {
    expect(seq().moves).toHaveLength(1);
    for (const m of seq().moves) {
      await at(m.end - 1);
      const traveler = (await boxes(`[data-move="${m.sharedKey}"] div`)).at(-1)!;
      await at(m.end);
      const [key, part] = m.to.split('.');
      const landed = (await boxes(`[data-obj="${key}"] [data-text="${part}.value"]`))[0]!;
      expect(landed.opacity).toBe(1);
      for (const k of ['x', 'y', 'w', 'h'] as const) expect(Math.abs(traveler[k] - landed[k]), k).toBeLessThanOrEqual(1);
      expect((await boxes(`[data-move="${m.sharedKey}"]`))[0]!.shown).toBe(false);
    }
  });

  it('never cuts: from one frame to the next, the camera moves by a small step', async () => {
    let last: DOMMatrix | null = null;
    let worst = 0;
    const total = nearestFrame(ir.totalTicks, ir.fps);
    for (let i = 0; i < total; i++) {
      await stage.seek(i);
      const m = await stage.page.evaluate(() => { const x = new DOMMatrix(getComputedStyle(document.querySelector('[data-world]')!).transform); return { a: x.a, e: x.e, f: x.f } as DOMMatrix; });
      if (last) worst = Math.max(worst, Math.hypot(m.e - last.e, m.f - last.f) / m.a);
      last = m;
    }
    expect(worst).toBeGreaterThan(1);
    expect(worst).toBeLessThan(110);
  }, 60_000);

  it('a clip shows its exact frame', async () => {
    const o = seq().objects.find((x) => x.key === 'film')!;
    const first = nearestFrame(o.life.enter, ir.fps);
    const last = nearestFrame(o.life.exit, ir.fps) - 1;
    for (const n of [SHOWN, SHOWN + 1, SHOWN + 7, last - first]) {
      await stage.seek(first + n);
      const level = await stage.page.evaluate(() => {
        const c = document.createElement('canvas').getContext('2d')!;
        c.drawImage(document.querySelector<HTMLImageElement>('[data-obj="film"] img')!, 0, 0, 1, 1);
        return c.getImageData(0, 0, 1, 1).data[0]!;
      });
      const luma = 30 + (n % 16) * 12;
      expect(Math.abs(level - (luma - 16) * (255 / 219)), `frame ${n}`).toBeLessThan(5);
    }
  });

  it('draws the same picture from a fresh browser as in the middle of a run (≥ 50 dB)', async () => {
    const other = await openStage({ files, cacheDir: path.join(dir, 'frames') });
    try {
      await other.load(ir, seq());
      const m = seq().moves[0]!;
      const travel = seq().cameraMoves.find((c) => c.mode === 'track')!;
      for (const t of [(m.start + m.end) / 2, (travel.start + travel.end) / 2, seq().objects.at(-2)!.life.exit - 1]) {
        const i = nearestFrame(t, ir.fps);
        for (let k = Math.max(0, i - 5); k < i; k++) await stage.seek(k);
        expect(psnr(await stage.frame(i), await other.frame(i))).toBeGreaterThanOrEqual(50);
      }
    } finally { await other.close(); }
  }, 60_000);

  it('draws quotes, lines and text-to-text moves', async () => {
    const input = film([
      beat(0, [textObj(0, { lifecycle: 'morph-carrier', sharedKey: 'idee', exitMotion: undefined })]),
      beat(1, [textObj(1, { text: 'Une autre idée', sharedKey: 'idee' })]),
      beat(2, [{ key: 't2', kind: 'quote', text: 'Une phrase', author: 'Une économiste', source: 'Entretien, 2025', place: 'main', exitMotion: 'recede' }]),
      beat(3, [{ key: 't3', kind: 'line-chart', unit: '%', source: 'FMI', place: 'main', exitMotion: 'recede', data: [1990, 2000, 2010].map((y, i) => ({ id: `y${y}`, label: String(y), value: 60 + i * 60 })) }]),
    ]);
    const res = await stage.compile(input);
    expect(res.ir!.sequences[0]!.moves).toHaveLength(1);
    await stage.load(res.ir!, res.ir!.sequences[0]!);
    for (const o of res.ir!.sequences[0]!.objects) {
      await at(Math.round((o.life.settled + o.life.exitStart) / 2));
      expect((await boxes(`[data-obj="${o.key}"]`))[0]!.shown, o.key).toBe(true);
    }
  });

  it('reuses a picture only when the page has not changed at all', async () => {
    await stage.load(ir, seq());
    const total = nearestFrame(ir.totalTicks, ir.fps);
    let reused = 0;
    let before: Buffer | null = null;
    for (let i = 0; i < total; i += 1) {
      const png = await stage.frame(i);
      if (png === before) {
        reused += 1;
        if (reused % 12 === 1) expect(psnr(png, await stage.page.screenshot({ type: 'png' })), `frame ${i}`).toBeGreaterThanOrEqual(50);
      }
      before = png;
    }
    expect(reused).toBeGreaterThan(20);
  }, 120_000);

  it('draws the same picture into the canvas that Chrome encodes', async () => {
    const other = await openStage({ files, cacheDir: path.join(dir, 'frames'), capture: 'canvas' });
    try {
      await stage.load(ir, seq());
      await other.load(ir, seq());
      const m = seq().moves[0]!;
      const film = seq().objects.find((o) => o.key === 'film')!;
      // Measured on one machine: 63 to 69 dB with its graphics chip, 49.0 at worst when Chrome draws without one, as on GitHub.
      const chip = await other.page.evaluate(() => {
        const gl = document.createElement('canvas').getContext('webgl');
        const info = gl?.getExtension('WEBGL_debug_renderer_info');
        return Boolean(gl && info && !/SwiftShader|Basic Render|llvmpipe/i.test(String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL))));
      });
      const least = chip ? 50 : 48;
      for (const t of [(m.start + m.end) / 2, ...seq().cameraMoves.map((c) => (c.start + c.end) / 2), (film.life.settled + film.life.exitStart) / 2]) {
        const i = nearestFrame(t, ir.fps);
        const drawn = Buffer.from(await other.page.evaluate((x) => window.mde8.canvasPicture(x), i * ticksPerFrame(ir.fps)), 'base64');
        expect(psnr(await stage.frame(i), drawn), `frame ${i}`).toBeGreaterThanOrEqual(least);
      }
    } finally { await other.close(); }
  }, 60_000);

  it('draws a ring, a timeline and their icons', async () => {
    const res = await stage.compile(film([
      beat(0, [{ key: 't0', kind: 'donut', place: 'main', unit: '%', source: 'Test', data: [{ id: 'a', label: 'Japon', value: 87 }, { id: 'b', label: 'Étranger', value: 13 }], exitMotion: 'recede' }]),
      beat(1, [{ key: 't1', kind: 'timeline', place: 'main', nodes: [{ id: 'a', label: '1990', icon: 'house' }, { id: 'b', label: '2022', detail: 'reprise' }], exitMotion: 'recede' }]),
    ]));
    const s = res.ir!.sequences[0]!;
    await stage.load(res.ir!, s);
    for (const [i, count] of [[0, 4], [1, 2]] as const) {
      const life = s.objects.find((o) => o.key === `t${i}`)!.life;
      await stage.seek(nearestFrame((life.settled + life.exitStart) / 2, res.ir!.fps));
      expect(await stage.page.evaluate((k) => document.querySelectorAll(`[data-obj="${k}"] svg circle`).length, `t${i}`)).toBe(count);
    }
    expect(await stage.page.evaluate(() => [...document.querySelectorAll('[data-obj="t1"] svg g path')].every((e) => Number(e.getAttribute('stroke-dashoffset')) < 1))).toBe(true);
  });

  it('refuses a kind it cannot draw, instead of leaving a hole', async () => {
    const res = await stage.compile(film([beat(0, [{ key: 't0', kind: 'tree', place: 'main', nodes: [{ id: 'a', label: '1990' }, { id: 'b', label: '2000' }], links: [['a', 'b']], exitMotion: 'recede' }])]));
    await expect(stage.load(res.ir!, res.ir!.sequences[0]!)).rejects.toThrow(/cannot draw "tree"/);
  });

  it('never reaches the network', async () => {
    const other = await openStage();
    try {
      const blocked = other.page.waitForEvent('requestfailed');
      await other.page.evaluate(() => { document.body.append(Object.assign(new Image(), { src: 'https://example.org/x.png' })); });
      expect((await blocked).url()).toBe('https://example.org/x.png');
      await expect(other.compile(film([beat(0, [textObj(0)])]))).rejects.toThrow(/Blocked request/);
    } finally { await other.close(); }
  }, 60_000);

  it('mde/v9: the credit of a full picture is in front of it', async () => {
    const other = await openStage({ files, credits: { still: 'Photo : essai' }, cacheDir: path.join(dir, 'frames') });
    try {
      const input = tour();
      (input.project as { $schema: string }).$schema = 'mde/v9';
      const film = (await other.compile(input)).ir!;
      const q = film.sequences.find((x) => x.objects.some((o) => o.props.asset === 'still'))!;
      const o = q.objects.find((x) => x.props.asset === 'still')!;
      await other.load(film, q);
      await other.page.evaluate((t) => (window as unknown as { mde8: { renderAt(t: number): Promise<void> } }).mde8.renderAt(t), Math.round((o.life.settled + o.life.exitStart) / 2));
      const top = await other.page.evaluate(() => {
        const c = [...document.querySelectorAll<HTMLElement>('[data-credit]')].find((e) => e.textContent === 'Photo : essai')!;
        const r = c.getBoundingClientRect();
        return { opacity: getComputedStyle(c).opacity, front: document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2) === c };
      });
      expect(top).toEqual({ opacity: '1', front: true });
    } finally { await other.close(); }
  }, 60_000);
});
