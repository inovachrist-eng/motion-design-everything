import { describe, expect, it } from 'vitest';
import { beat, film, saysOf, textObj, transcriptOf } from '../../../mde-core/src/__tests__/fixtures.ts';
import { compileProject } from '../../../mde-core/src/compile.ts';
import type { IrProject, IrSequence } from '../../../mde-core/src/ir.ts';
import { tickToSec } from '../../../mde-core/src/ticks.ts';
import { syncLivePreview } from '../../../mde-render/src/film.ts';
import { previewFrameAt, type Stage } from '../node/render.ts';

function compileTwoSequences(): { input: ReturnType<typeof film>; ir: IrProject } {
  const base = film([
    beat(0, [textObj(0, { text: 'Ouverture' })]),
    beat(1, [textObj(1, { text: 'Développement' })]),
  ]);
  const firstSeq = (base.project.acts as Array<{ sequences: Array<Record<string, unknown>> }>)[0]!.sequences[0]!;
  const secondSeq = {
    key: 'q2',
    scenes: [
      {
        key: 's-end',
        idea: 'Conclusion',
        beats: [
          beat(2, [textObj(2, { text: 'Conclusion' })]),
        ],
      },
    ],
  };
  (base.project.acts as Array<{ sequences: Array<Record<string, unknown>> }>)[0]!.sequences = [firstSeq, secondSeq];
  base.transcript = transcriptOf(saysOf(base.project));
  const res = compileProject(base);
  expect(res.diagnostics.filter((d) => d.severity === 'error' && d.category !== 'narrative')).toEqual([]);
  expect(res.ir).not.toBeNull();
  expect(res.ir!.sequences.length).toBeGreaterThanOrEqual(2);
  return { input: base, ir: res.ir! };
}

function makeTestStage(inputCompiled: { ir: IrProject }) {
  const calls: string[] = [];
  let lastFrame = -1;
  let lastBanner = '';
  const pngBytes = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  const jpegBytes = Buffer.from([0xff, 0xd8, 0xff, 0xe0]);
  let closed = false;

  const stage: Stage = {
    page: {
      screenshot: async (opts?: { type?: 'png' | 'jpeg' }) => {
        calls.push(`screenshot:${opts?.type ?? 'png'}`);
        return opts?.type === 'jpeg' ? jpegBytes : pngBytes;
      },
    } as Stage['page'],
    version: 'test-stage-v1',
    compile: async () => {
      calls.push('compile');
      return { ok: true, diagnostics: [], ir: inputCompiled.ir };
    },
    load: async (_ir: IrProject, sequence: IrSequence) => {
      calls.push(`load:${sequence.key}`);
    },
    seek: async (index: number) => {
      lastFrame = index;
      calls.push(`seek:${index}`);
    },
    frame: async (index: number) => {
      lastFrame = index;
      calls.push(`frame:${index}`);
      return pngBytes;
    },
    encode: async () => Buffer.alloc(0),
    chip: async () => null,
    banner: async (text: string) => {
      lastBanner = text;
      calls.push(`banner:${text}`);
    },
    close: async () => {
      closed = true;
      calls.push('close');
    },
  };

  return {
    stage,
    calls,
    get lastFrame() { return lastFrame; },
    get lastBanner() { return lastBanner; },
    get closed() { return closed; },
    pngBytes,
    jpegBytes,
  };
}

describe('live preview', () => {
  it('previewFrameAt selects the sequence covering timeSec, loads lazily, and skips redundant reloads', async () => {
    const compiled = compileTwoSequences();
    const { ir } = compiled;
    const h = makeTestStage(compiled);

    const first = await previewFrameAt(h.stage, ir, 0, {
      format: 'png',
      banner: 'APERCU',
    });
    expect(first.loaded).toBe(true);
    expect(first.sequenceKey).toBe(ir.sequences[0]!.key);
    expect(first.frame).toBe(0);
    expect(first.format).toBe('png');
    expect(first.buffer.equals(h.pngBytes)).toBe(true);
    expect(h.lastBanner).toBe('APERCU');
    expect(h.calls).toEqual(['banner:APERCU', `load:${ir.sequences[0]!.key}`, 'seek:0', 'frame:0']);

    // Same sequence: no reload.
    h.calls.length = 0;
    const second = await previewFrameAt(h.stage, ir, tickToSec(ir.sequences[0]!.end) * 0.5, {
      format: 'jpeg',
      loadedSequence: first.sequence,
    });
    expect(second.loaded).toBe(false);
    expect(second.sequenceKey).toBe(ir.sequences[0]!.key);
    expect(second.format).toBe('jpeg');
    expect(second.buffer.equals(h.jpegBytes)).toBe(true);
    expect(h.calls.some((c) => c.startsWith('load:'))).toBe(false);
    expect(h.calls.at(-1)).toBe('screenshot:jpeg');

    // Second sequence: triggers reload.
    h.calls.length = 0;
    const seq2MidSec = tickToSec(Math.round((ir.sequences[1]!.start + ir.sequences[1]!.end) / 2));
    const third = await previewFrameAt(h.stage, ir, seq2MidSec, {
      format: 'png',
      loadedSequence: second.sequence,
    });
    expect(third.loaded).toBe(true);
    expect(third.sequenceKey).toBe(ir.sequences[1]!.key);
    expect(third.frame).toBeGreaterThan(second.frame);
    expect(h.calls[0]).toBe(`load:${ir.sequences[1]!.key}`);

    // Past end clamps to last frame of last sequence.
    const clamped = await previewFrameAt(h.stage, ir, 99_999, {
      format: 'png',
      loadedSequence: third.sequence,
    });
    expect(clamped.loaded).toBe(false);
    expect(clamped.sequenceKey).toBe(ir.sequences.at(-1)!.key);
    expect(clamped.frame).toBeGreaterThanOrEqual(third.frame);
  });

  it('previewFrameAt rejects an IR with no sequences', async () => {
    const compiled = compileTwoSequences();
    const h = makeTestStage(compiled);
    const emptyIr: IrProject = { ...compiled.ir, sequences: [] };
    await expect(previewFrameAt(h.stage, emptyIr, 0)).rejects.toThrow(/no sequences/i);
  });

  it('syncLivePreview reuses an open stage and compiled IR across multiple timestamps without closing the stage', async () => {
    const compiled = compileTwoSequences();
    const { input, ir } = compiled;
    const h = makeTestStage(compiled);
    const seq2Sec = tickToSec(ir.sequences[1]!.start + 1);

    const res = await syncLivePreview(
      { input, files: {}, credits: {} },
      {
        stage: h.stage,
        ir,
        format: 'jpeg',
        timestampsSec: [0, 0.25, seq2Sec],
      },
    );

    expect(res.ok).toBe(true);
    expect(res.reusedStage).toBe(true);
    expect(res.ir).toBe(ir);
    expect(res.frames).toHaveLength(3);
    expect(res.frames[0]!.loaded).toBe(true);
    expect(res.frames[1]!.loaded).toBe(false);
    expect(res.frames[2]!.loaded).toBe(true);
    expect(res.loadedSequence).toBe(ir.sequences[1]);
    expect(h.closed).toBe(false);
    expect(h.calls).not.toContain('compile');
  });

  it('syncLivePreview stops on blocking compile errors and returns diagnostics', async () => {
    const compiled = compileTwoSequences();
    const h = makeTestStage(compiled);
    h.stage.compile = async () => ({
      ok: false,
      ir: compiled.ir,
      diagnostics: [{ severity: 'error', category: 'schema', code: 'TEST_ERR', message: 'invalid beat' }],
    });

    const res = await syncLivePreview(
      { input: compiled.input, files: {}, credits: {} },
      { stage: h.stage, profile: 'preview', timeSec: 0 },
    );

    expect(res.ok).toBe(false);
    expect(res.frames).toEqual([]);
    expect(res.diagnostics).toHaveLength(1);
    expect(res.diagnostics[0]!.code).toBe('TEST_ERR');
    expect(h.closed).toBe(false);
  });
});
