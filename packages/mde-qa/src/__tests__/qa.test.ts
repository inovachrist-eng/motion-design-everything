import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { beat, film, manifest, textObj, type Json } from '../../../mde-core/src/__tests__/fixtures.ts';
import type { IrObject, IrProject } from '../../../mde-core/src/ir.ts';
import { openStage, type Stage } from '../../../mde-stage/src/node/render.ts';
import { inspectFilm, QA_CODES, type QaCode } from '../qa.ts';

let dir: string;
let files: Record<string, string>;
let stage: Stage;
let healthy: IrProject;
const make = (name: string, ...args: string[]) => { const f = path.join(dir, name); execFileSync('ffmpeg', ['-v', 'error', '-f', 'lavfi', '-i', ...args, f]); return f; };

beforeAll(async () => {
  dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde8-qa-'));
  files = {
    photo: make('photo.png', 'testsrc2=s=1920x1080', '-frames:v', '1'),
    clip: make('clip.mp4', 'testsrc2=s=640x360:r=24:d=8', '-pix_fmt', 'yuv420p'),
    still: make('still.mp4', 'testsrc2=s=640x360:r=24:d=8', '-vf', 'trim=end_frame=1,loop=loop=191:size=1', '-pix_fmt', 'yuv420p'),
    black: make('black.mp4', 'color=black:s=640x360:r=24:d=8', '-pix_fmt', 'yuv420p'),
    tiny: make('tiny.png', 'testsrc2=s=320x180', '-frames:v', '1'),
  };
  stage = await openStage({ files, cacheDir: path.join(dir, 'frames') });
  const input = film([
    beat(0, [textObj(0)]),
    beat(1, [{ key: 't1', kind: 'photo', asset: 'photo', place: 'full', exitMotion: 'cut-with-scene' }], { camera: { mode: 'track', subject: 't1', framing: 'wide' } }),
    beat(2, [{ key: 't2', kind: 'clip', asset: 'clip', place: 'full', exitMotion: 'cut-with-scene' }], { camera: { mode: 'track', subject: 't2', framing: 'wide' } }),
    beat(3, [{ key: 't3', kind: 'bar-chart', unit: '%', source: 'FMI', place: 'main', exitMotion: 'recede', data: [{ id: 'a', label: 'Japon', value: 207 }, { id: 'b', label: 'France', value: 112 }] }], { camera: { mode: 'track', subject: 't3', framing: 'wide' } }),
  ]);
  (input.project as Json).assets = { photo: { src: 'a', manifest: 'a' }, clip: { src: 'b', manifest: 'b' } };
  Object.assign(input.assets!, { photo: { exists: true, manifest: manifest() }, clip: { exists: true, durationSec: 8, manifest: manifest() } });
  const res = await stage.compile(input);
  healthy = res.ir!;
  // Only the storytelling rules may complain about such a short test film.
  expect(res.diagnostics.filter((d) => d.severity === 'error' && d.category !== 'narrative')).toEqual([]);
}, 60_000);
afterAll(async () => { await stage?.close(); fs.rmSync(dir, { recursive: true, force: true }); });

/** Breaks one thing in a copy of a healthy film. */
const broken = (change: (o: (k: string) => IrObject, ir: IrProject) => void): IrProject => {
  const ir = structuredClone(healthy);
  change((k) => ir.sequences[0]!.objects.find((o) => o.key === k)!, ir);
  return ir;
};
const codes = async (ir: IrProject) => (await inspectFilm(stage, ir)).diagnostics.filter((d) => d.severity === 'error').map((d) => d.code);

const DEFECTS: [string, QaCode, () => IrProject][] = [
  ['text partly out of the picture', 'MDE8_QA_TEXT_CUT', () => broken((o) => { o('t0').texts[0]!.box.x = -200; })],
  ['tiny text', 'MDE8_QA_TEXT_TOO_SMALL', () => broken((o) => { const x = o('t0').texts[0]!; x.px = 16; x.box.h = 18; })],
  ['two texts on each other', 'MDE8_QA_TEXT_COLLISION', () => broken((o) => { const x = o('t0').texts[0]!; o('t0').texts.push({ ...x, id: 'again', box: { ...x.box, x: x.box.x + 40 } }); })],
  ['text behind a shape', 'MDE8_QA_TEXT_HIDDEN', () => broken((o, ir) => { const x = o('t0'); ir.sequences[0]!.objects.push({ ...structuredClone(o('t3')), key: 'cover', life: x.life, opacity: x.opacity, slotEnter: { a: 0 }, texts: [], shapes: [{ type: 'bar', part: 'a', rect: x.texts[0]!.box, tone: 'accent' }], z: 9 } as IrObject); })],
  ['dark text on a dark ground', 'MDE8_QA_CONTRAST', () => broken((o) => { o('t0').props.tone = 'accent'; o('t0').shapes.push({ type: 'bar', part: 'a', rect: o('t0').texts[0]!.box, tone: 'warning' } as never); o('t0').slotEnter.a = 0; })],
  ['nothing on screen', 'MDE8_QA_EMPTY_PICTURE', () => broken((_o, ir) => { const q = ir.sequences[0]!; q.objects = q.objects.filter((o) => o.key !== 't0'); q.scenes[0]!.beats[0]!.function = 'context'; })],
  ['camera looking elsewhere', 'MDE8_QA_SUBJECT_OUT_OF_FRAME', () => broken((_o, ir) => { for (const k of ir.sequences[0]!.camera) k.value.cy += 1500; })],
  ['invisible object', 'MDE8_QA_OBJECT_MISSING', () => broken((o) => { o('t0').opacity = [{ at: 0, value: 0, ease: 'linear' }]; })],
  ['black clip', 'MDE8_QA_MEDIA_BLANK', () => broken((o) => { o('t2').props.asset = 'black'; })],
  ['clip that does not move', 'MDE8_QA_CLIP_FROZEN', () => broken((o) => { o('t2').props.asset = 'still'; })],
];

describe('visual control', () => {
  it('finds nothing to refuse in a healthy film', async () => {
    const report = await inspectFilm(stage, healthy);
    expect(report.diagnostics.filter((d) => d.severity === 'error')).toEqual([]);
    expect(report.pictures).toBe(12);
    expect(report.sheets).toHaveLength(1);
  }, 60_000);

  it.each(DEFECTS)('finds: %s', async (_name, code, make) => {
    expect(await codes(make())).toContain(code);
  }, 60_000);

  it('finds an object that stays after its time', async () => {
    await stage.page.evaluate(() => {
      const real = window.mde8;
      (window as unknown as { real: typeof real }).real = real;
      window.mde8 = { ...real, load: async (x) => { await real.load(x); const e = document.createElement('div'); e.textContent = 'oubli'; document.querySelector('[data-world]')!.append(e); } };
    });
    try { expect(await codes(healthy)).toContain('MDE8_QA_OBJECT_LEFTOVER'); } finally {
      await stage.page.evaluate(() => { window.mde8 = (window as unknown as { real: typeof window.mde8 }).real; });
    }
  }, 60_000);

  it('warns about a picture blown up too much', async () => {
    const report = await inspectFilm(stage, broken((o) => { o('t1').props.asset = 'tiny'; }));
    expect(report.diagnostics.map((d) => d.code)).toContain('MDE8_QA_MEDIA_BLURRY');
  }, 60_000);

  it('has a test for every code', () => {
    expect(new Set([...DEFECTS.map((d) => d[1]), 'MDE8_QA_OBJECT_LEFTOVER', 'MDE8_QA_MEDIA_BLURRY'])).toEqual(new Set(Object.keys(QA_CODES)));
  });
});
