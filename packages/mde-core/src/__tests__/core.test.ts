import fs from 'node:fs';
import { describe, expect, it } from 'vitest';
import { compileProject, evalTrack, fpsOf, frameToTick, lint, lintInputOf, migrateLegacy, readLegacy, registerShares, RULES, SUPPORTED_FPS, TICKS_PER_SEC, ticksPerFrame, ticksPerSample, tokenize } from '../index.ts';
import { Diagnostics } from '../diagnostics.ts';
import { PLACE_RECT, SAFE, SIZE_PX, contains, overlapArea } from '../layout.ts';
import { saysOf, sequence, transcriptOf, validInput, type Json } from './fixtures.ts';

const codes = (r: { diagnostics: { code: string; severity: string }[] }, severity?: string) => [...new Set(r.diagnostics.filter((d) => !severity || d.severity === severity).map((d) => d.code))];

describe('ticks', () => {
  it('are exact for every supported frame rate and for 48 kHz', () => {
    for (const f of SUPPORTED_FPS) expect(Number.isInteger(ticksPerFrame(fpsOf(f)))).toBe(true);
    expect(ticksPerSample(48_000)).toBe(5);
    expect(ticksPerSample(44_100)).toBeNull();
  });
  it('do not drift over 60 minutes', () => {
    for (const f of [24, 25, 30, 60]) expect(frameToTick(f * 3600, fpsOf(f))).toBe(3600 * TICKS_PER_SEC);
    expect(3600 * 48_000 * 5).toBe(3600 * TICKS_PER_SEC);
  });
});

describe('tokenize', () => {
  it('ignores typography but not content', () => {
    expect(tokenize('L’audio : 207 %, 7 260 €')).toEqual(tokenize("l'audio 207% 7260 euros"));
    expect(tokenize('1,3 million')).toEqual(['1,3', 'million']);
    expect(tokenize('déjà')).not.toEqual(tokenize('deja'));
  });
});

describe('a valid project', () => {
  const res = compileProject(validInput());
  it('compiles without any diagnostic', () => {
    expect(res.diagnostics).toEqual([]);
    expect(res.ok).toBe(true);
  });
  it('turns the number into its bar, across the scene boundary', () => {
    const seq = res.ir!.sequences[0]!;
    const move = seq.moves[0]!;
    expect(move).toMatchObject({ from: 'debt-jp', to: 'chart.jp', sharedKey: 'jp-debt' });
    const boundary = seq.scenes[1]!.start;
    expect(move.start).toBeLessThan(boundary);
    expect(move.end).toBeGreaterThan(boundary);
    const label = seq.objects.find((o) => o.key === 'chart')!.texts.find((x) => x.id === 'jp.value')!;
    expect(evalTrack(move.path, move.end)).toEqual(label.box);
    expect(new Set(seq.objects.map((o) => o.originX)).size).toBe(1);
  });
  it('enters on the quoted word, on a frame', () => {
    const o = res.ir!.sequences[0]!.objects.find((x) => x.key === 'debt-jp')!;
    expect(Math.abs(o.life.enter - 6 * 0.35 * TICKS_PER_SEC)).toBeLessThanOrEqual(ticksPerFrame(res.ir!.fps) / 2);
    expect(o.life.enter % ticksPerFrame(res.ir!.fps)).toBe(0);
  });
  it('interludes share the silence between two words', () => {
    const input = validInput();
    const at = saysOf(input.project)[0]!.split(' ').filter((w) => /[\p{L}\p{N}%]/u.test(w)).length;
    const gap = 6 * 48_000;
    input.transcript.words.slice(at).forEach((w: Json) => { w.start += gap; w.end += gap; });
    input.transcript.durationSamples += gap;
    const scene = input.project.acts[0].sequences[0].scenes[0];
    const pause = (key: string) => ({ key, say: '', function: 'statement', show: [], camera: { mode: 'hold', subject: 'debt-jp', framing: 'close' } });
    scene.beats.push(pause('p1'), pause('p2'));
    const beats = compileProject(input as never).ir!.sequences[0]!.scenes[0]!.beats;
    expect(beats.map((b) => b.key)).toEqual(['number', 'p1', 'p2']);
    expect(beats[1]!.start).toBe(beats[0]!.end);
    expect(beats[2]!.start).toBe(beats[1]!.end);
    expect([1, 2].map((i) => (beats[i]!.end - beats[i]!.start) / 240_000)).toEqual([3, 3]);
  });
  it('is deterministic', () => {
    expect(compileProject(validInput()).ir).toEqual(res.ir);
  });
  it('changes the fingerprint of an edited segment only', () => {
    const x = validInput();
    x.project.acts[0].sequences.push(sequence('-b'));
    x.transcript = transcriptOf(saysOf(x.project));
    const before = compileProject(x).ir!;
    x.project.acts[0].sequences[1].scenes[1].beats[0].show[0].data[1].value = 113;
    const after = compileProject(x).ir!;
    const prints = (ir: typeof before) => ir.sequences.map((s) => s.segments.map((g) => g.fingerprint).join());
    expect(prints(after)[0]).toBe(prints(before)[0]);
    expect(prints(after)[1]).not.toBe(prints(before)[1]);
  });
});

describe('continuous stage', () => {
  const travel = () => {
    const x = validInput();
    const [, france] = x.project.acts[0].sequences[0].scenes;
    const street = france.beats.pop();
    street.camera.mode = 'track';
    x.project.acts[0].sequences[0].scenes.push({ key: 'street-scene', idea: 'Le quotidien', beats: [street] });
    return x;
  };
  it('gives an unlinked idea its own spot and travels to it, keeping both in view', () => {
    const res = compileProject(travel());
    expect(codes(res, 'error')).toEqual([]);
    const seq = res.ir!.sequences[0]!;
    const get = (k: string) => seq.objects.find((o) => o.key === k)!;
    const move = seq.cameraMoves.find((m) => m.subject === 'tokyo')!;
    expect(get('tokyo').originX).toBeGreaterThan(get('chart').originX);
    expect(get('chart').life.exit).toBe(move.end);
    expect(evalTrack(get('chart').opacity, move.end - 1)).toBe(1);
    expect(evalTrack(get('tokyo').opacity, move.start)).toBe(1);
  });
  it('refuses to hold the frame while the subject is on another spot', () => {
    const x = travel();
    x.project.acts[0].sequences[0].scenes[2].beats[0].camera.mode = 'hold';
    expect(codes(compileProject(x), 'error')).toContain('MDE8_FRAMING_IMPOSSIBLE');
  });
  it('a part reacts to a later word of its scene only if its object stays', () => {
    const x = validInput();
    const chart = x.project.acts[0].sequences[0].scenes[1].beats[0].show[0];
    chart.data[1].on = 'Tokyo';
    expect(codes(compileProject(x), 'error')).toContain('MDE8_WORD_NOT_FOUND');
    chart.until = 'scene';
    expect(codes(compileProject(x), 'error')).not.toContain('MDE8_WORD_NOT_FOUND');
  });
});

describe('guarantees that hold by construction', () => {
  it('text never goes below the minimum size: the camera never zooms out', () => {
    expect(Math.min(...Object.values(SIZE_PX))).toBeGreaterThanOrEqual(RULES.minTextPx);
    for (const s of compileProject(validInput()).ir!.sequences) for (const k of s.camera) expect(k.value.zoom).toBeGreaterThanOrEqual(1);
  });
  it('places sit in the safe area and leave enough free space together', () => {
    const { full: _full, center, main, ...rest } = PLACE_RECT;
    for (const r of [center, main, ...Object.values(rest)]) expect(contains(SAFE, r)).toBe(true);
    const area = (list: { w: number; h: number }[]) => list.reduce((s, r) => s + r.w * r.h, 0) / (1920 * 1080);
    for (const set of [[main, rest.inset, rest.lower], [rest.left, rest.right, rest.inset, rest.lower]]) {
      for (const [i, a] of set.entries()) for (const b of set.slice(i + 1)) expect(overlapArea(a, b)).toBe(0);
      expect(1 - area(set)).toBeGreaterThanOrEqual(RULES.minFreeSpace);
    }
  });
});

describe('the example of ARCHITECTURE_V8.md', () => {
  const md = fs.readFileSync(new URL('../../../../docs/architecture-v8/ARCHITECTURE_V8.md', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const project: Json = JSON.parse(md.match(/```json\n(\{\n {2}"\$schema": "mde\/v8"[\s\S]*?)```/)![1]!);
  const input = () => ({ project: structuredClone(project), transcript: transcriptOf(saysOf(project)), assets: validInput().assets });
  it('is refused as written, because its source is a placeholder', () => {
    expect(codes(compileProject(input()), 'error')).toEqual(['MDE8_PLACEHOLDER']);
  });
  it('compiles once the source is filled in', () => {
    const x = input();
    x.project.acts[0].sequences[0].scenes[1].beats[0].show[0].source = 'FMI 2025';
    expect(codes(compileProject(x), 'error')).toEqual([]);
  });
});

describe('60 minutes', () => {
  it('compile in under 2 s with no gap', () => {
    const x = validInput();
    x.project.acts = Array.from({ length: 12 }, (_, a) => ({ key: `acte-${a}`, sequences: Array.from({ length: 35 }, (_, i) => sequence(`-${a}-${i}`)) }));
    x.transcript = transcriptOf(saysOf(x.project));
    const t0 = performance.now();
    const res = compileProject(x);
    const ms = performance.now() - t0;
    expect(codes(res, 'error')).toEqual([]);
    expect(res.ir!.totalTicks / TICKS_PER_SEC).toBeGreaterThanOrEqual(3600);
    expect(res.ir!.sequences.at(-1)!.end).toBe(res.ir!.totalTicks);
    console.info(`[mde-core] ${(res.ir!.totalTicks / TICKS_PER_SEC / 60).toFixed(1)} min compiled in ${ms.toFixed(0)} ms`);
    expect(ms).toBeLessThan(2000);
  }, 20_000);
});

describe('legacy films', () => {
  const v6Scene = (key: string, kinds: string[]): Json => ({
    key, layout: 'spatial-world', durationSec: 30, title: key,
    content: {
      zones: kinds.map((kind, i) => ({ key: `${key}-z${i}`, kind, startSec: i * 10, endSec: (i + 1) * 10 })),
      cameraWaypoints: Array.from({ length: 13 }, (_, i) => ({ atSec: i * 2.4, eye: [i % 2 ? 40 : -40, 260, 900 - i * 10], target: [0, 260, 0], rollDeg: i % 2 ? 1.6 : -1.6 })),
      meshes: [{ key: `${key}-m`, type: 'monolith-tower', position: [0, 0, 0], enterSec: 0 }],
      callouts: [{ key: `${key}-c`, position: [0, 0, 0], enterSec: 0, exitSec: 6, headline: '207 %' }],
    },
  });
  const v6: Json = { $schema: 'mde/v7', title: 'Tout 3D', scenes: [v6Scene('a', ['portal', 'duel', 'tilt']), v6Scene('b', ['summit', 'echo', 'bridge'])] };

  it('an all-3D film is refused by at least 4 distinct rules', () => {
    const r = readLegacy(v6);
    expect(r.ok).toBe(false);
    expect(r.shares.spatial3d).toBe(1);
    expect(codes(r, 'error').length).toBeGreaterThanOrEqual(4);
    expect(codes(r, 'error')).toEqual(expect.arrayContaining(['MDE8_LINT_3D_SHARE', 'MDE8_LINT_MEDIA_TOO_LOW', 'MDE8_LINT_UNMOTIVATED_CAMERA', 'MDE8_LINT_CAMERA_OSCILLATION']));
  });
  it('renaming zones changes nothing', () => {
    const renamed = structuredClone(v6);
    for (const s of renamed.scenes) for (const z of s.content.zones) z.kind = 'same';
    expect(readLegacy(renamed).diagnostics).toEqual(readLegacy(v6).diagnostics);
  });
  it('a 2D-heavy film gets a warning on its proportions, never an error', () => {
    const layouts = ['data-chart', 'video-overlay-card', 'stats', 'timeline-rail', 'character-stage', 'quote-cinema', 'video-overlay-card', 'flow-diagram', 'comparison-matrix', 'stats'];
    const r = readLegacy({ scenes: layouts.map((layout, i) => ({ key: `s${i}`, layout, durationSec: 10 })) });
    expect(r.shares).toMatchObject({ editorial: 0.7, media: 0.2, actor: 0.1 });
    expect(codes(r, 'warn')).toContain('MDE8_LINT_EDITORIAL_SHARE');
    expect(codes(r, 'error').filter((c) => /SHARE|TOO_LOW/.test(c))).toEqual([]);
  });
  it('migration keeps data, never invents narration, and leaves the source untouched', () => {
    const doc: Json = { title: 'Ancien', scenes: [{ key: 'scene.balance', layout: 'metaphor-diagram', durationSec: 8, title: 'Deux fois', sourceTag: 'FMI 2025', content: { kind: 'balance-scale', left: { label: 'Japon', value: '207 % PIB' }, right: { label: 'France', value: '112 % PIB' } } }, ...v6.scenes] };
    const copy = structuredClone(doc);
    const m = migrateLegacy(doc);
    expect(doc).toEqual(copy);
    const scene = m.project.acts[0].sequences[0].scenes[0];
    expect(scene.beats[0].show[0]).toMatchObject({ kind: 'balance', unit: '% PIB', source: 'FMI 2025', data: [{ value: 207 }, { value: 112 }] });
    expect(JSON.stringify(m.project)).not.toMatch(/eye|rollDeg|monolith/);
    expect(m.notes.filter((n) => n.what === 'Texte prononcé')).toHaveLength(3);
    expect(codes(compileProject({ project: m.project, transcript: transcriptOf(['un deux']) }), 'error')).toContain('MDE8_PLACEHOLDER');
  });
  it('rejects a file that is not a storyboard', () => {
    expect(() => readLegacy({ title: 'x' })).toThrow(/Aucune scène/);
  });
});

it('register shares follow the largest visible object', () => {
  const s = registerShares(lintInputOf(compileProject(validInput()).ir!));
  expect(s.editorial + s.media + s.empty).toBeCloseTo(1);
  expect(s.media).toBeCloseTo(0.28, 1);
});

it('a missing transcript does not hide the other errors', () => {
  const x = validInput();
  delete x.project.acts[0].sequences[0].scenes[1].beats[0].show[0].source;
  expect(codes(compileProject({ ...x, transcript: null }), 'error').sort()).toEqual(['MDE8_CHART_MISSING_SOURCE', 'MDE8_TRANSCRIPT_INVALID']);
});

describe('camera oscillation', () => {
  const run = (sequences: string[]) => {
    const out = new Diagnostics();
    lint({
      profile: 'documentary.no-actor', total: 12 * TICKS_PER_SEC, beats: [], objects: [],
      scenes: sequences.map((sequenceKey, i) => ({ key: `s${i}`, sequenceKey, linkedToPrevious: false })),
      moves: sequences.map((_, i) => ({ sceneKey: `s${i}`, start: i * 3 * TICKS_PER_SEC, end: (i * 3 + 1) * TICKS_PER_SEC, motivated: true, delta: { x: i % 2 ? 0.2 : -0.2, y: 0, zoom: 0, roll: 0 } })),
    }, out);
    return out.items.some((d) => d.code === 'MDE8_LINT_CAMERA_OSCILLATION');
  };
  it('is refused inside a continuous sequence, even across scenes', () => expect(run(['a', 'a', 'a', 'a'])).toBe(true));
  it('does not count a cut between sequences as a reversal', () => expect(run(['a', 'b', 'c', 'd'])).toBe(false));
});
