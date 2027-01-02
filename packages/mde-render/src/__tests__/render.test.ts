import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { transcriptOf, type Json } from '../../../mde-core/src/__tests__/fixtures.ts';
import { sha256File } from '../../../mde-core/src/node/load-project.ts';
import { TICKS_PER_SEC } from '../../../mde-core/src/ticks.ts';
import { openStage } from '../../../mde-stage/src/node/render.ts';
import { mixSfx, sfxEvents, subtitlesOf, wavInfo } from '../audio.ts';
import { SegmentCache } from '../cache.ts';
import { checkSync, countFrames, pruneClips, readFilm, renderFilm } from '../film.ts';

const HERE = import.meta.dirname;
let dir: string;
let audio: string;
const say = (q: number, i: number) => Array.from({ length: 10 }, (_, k) => `mot${'abcdefgh'[q]}${'abcdefgh'[i]}${'abcdefghij'[k]}`).join(' ');
/** Three sequences of 7 s, one segment each. */
function write(title = 'Une idée simple'): string {
  const sequences = [0, 1, 2].map((q) => ({ key: `q${q}`, scenes: [0, 1].map((i) => ({ key: `s${q}${i}`, idea: 'Idée', beats: [{
    key: `b${q}${i}`, say: say(q, i), function: 'statement', camera: { mode: 'hold', subject: `t${q}${i}`, framing: 'wide', continuity: 'reset' },
    show: [{ key: `t${q}${i}`, kind: 'text', text: q === 1 && i === 1 ? title : `Idée numéro ${q}${i}`, place: 'center', size: 'title', ...(i === 0 ? { lifecycle: 'morph-carrier' } : { exitMotion: 'dissolve' }), sharedKey: `k${q}` }],
  }] })) }));
  const project: Json = { $schema: 'mde/v8', title: 'Test', transcriptRef: './t.json', profile: 'documentary.no-actor', assets: {}, acts: [{ key: 'a', sequences }] };
  const t = transcriptOf([0, 1, 2].flatMap((q) => [say(q, 0), say(q, 1)]));
  if (!fs.existsSync(audio)) execFileSync('ffmpeg', ['-v', 'error', '-f', 'lavfi', '-i', `sine=f=200:r=48000:d=${t.durationSamples / 48000}`, '-af', 'volume=0.5', '-c:a', 'pcm_s16le', audio]);
  t.audioSha256 = sha256File(audio);
  fs.writeFileSync(path.join(dir, 't.json'), JSON.stringify(t));
  const file = path.join(dir, 'project.json');
  fs.writeFileSync(file, JSON.stringify(project));
  return file;
}
const render = (file: string, out: string, cache: string) => renderFilm(readFilm(file), { audio, out: path.join(dir, out), profile: 'draft', cacheDir: path.join(dir, cache, 'segments') });

beforeAll(() => { dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde8-render-')); audio = path.join(dir, 'voice.wav'); });
afterAll(() => fs.rmSync(dir, { recursive: true, force: true }));

describe('long render', () => {
  it('resumes after being killed, and only redraws what changed', async () => {
    const file = write();
    const cache = path.join(dir, 'a', 'segments');
    // A real process, killed for good in the middle of its work.
    const child = spawn(process.execPath, ['--experimental-strip-types', '--no-warnings', '--input-type=module', '-e', `
      import { readFilm, renderFilm } from ${JSON.stringify(new URL('../film.ts', import.meta.url).href)};
      await renderFilm(readFilm(${JSON.stringify(file)}), { audio: ${JSON.stringify(audio)}, out: ${JSON.stringify(path.join(dir, 'film.mp4'))}, profile: 'draft', cacheDir: ${JSON.stringify(cache)}, onSegment: (n) => { if (n === 2) process.kill(process.pid, 'SIGKILL'); } });`], { cwd: HERE, stdio: 'ignore' });
    await once(child, 'exit');
    expect(fs.existsSync(path.join(dir, 'film.mp4'))).toBe(false);
    const done = fs.readdirSync(cache).filter((f) => /^[0-9a-f]{24}\.mp4$/.test(f));
    expect(done).toHaveLength(2);
    const dates = done.map((f) => fs.statSync(path.join(cache, f)).birthtimeMs);

    const resumed = await render(file, 'film.mp4', 'a');
    expect(resumed.diagnostics.filter((d) => d.severity === 'error' && d.category !== 'narrative')).toEqual([]);
    expect(resumed.stats).toMatchObject({ segments: 3, rendered: 1, reused: 2, frames: 252 });
    expect(done.map((f) => fs.statSync(path.join(cache, f)).birthtimeMs)).toEqual(dates);
    expect(fs.existsSync(path.join(dir, 'film.srt'))).toBe(true);

    const again = await render(file, 'film.mp4', 'a');
    expect(again.stats).toMatchObject({ rendered: 0, reused: 3 });

    const edited = await render(write('Une autre idée'), 'film.mp4', 'a');
    expect(edited.stats).toMatchObject({ rendered: 1, reused: 2 });

    // A damaged segment is noticed and drawn again.
    write();
    const victim = path.join(cache, fs.readdirSync(cache).find((f) => f === done[0])!);
    const bytes = fs.readFileSync(victim);
    bytes[bytes.length >> 1]! ^= 0xff;
    fs.writeFileSync(victim, bytes);
    expect((await render(file, 'film.mp4', 'a')).stats).toMatchObject({ rendered: 1, reused: 2 });
    expect(countFrames(path.join(dir, 'film.mp4'))).toBe(252);
    expect(checkSync(path.join(dir, 'film.mp4'), { num: 12, den: 1 })).toBeLessThanOrEqual(1 / 12 + 0.001);
  }, 120_000);

  it('makes the same draft with the graphics chip or without it, at the announced size', async () => {
    const colours: number[][] = [];
    // The lossless picture is the judge: comparing two compressed films would only add up their errors.
    const plain = await openStage({ scale: 1 / 3 });
    const still = path.join(dir, 'still.png');
    try {
      const { ir } = await plain.compile(readFilm(write()).input);
      await plain.load(ir!, ir!.sequences[0]!);
      fs.writeFileSync(still, await plain.frame(48));
    } finally { await plain.close(); }
    const paper = [...execFileSync('ffmpeg', ['-v', 'error', '-i', still, '-vf', 'crop=40:40:300:120,format=gbrp,scale=1:1:flags=area,format=rgb24', '-f', 'rawvideo', '-'])];
    for (const chip of [true, false]) {
      const out = path.join(dir, `size-${chip}.mp4`);
      const res = await renderFilm(readFilm(write()), { audio, out, profile: 'draft', chip, cacheDir: path.join(dir, `size-${chip}`, 'segments') });
      expect(res.stats!.frames).toBe(252);
      if (!chip) expect(res.stats!.chip).toBeNull();
      expect(execFileSync('ffprobe', ['-v', 'error', '-select_streams', 'v', '-show_entries', 'stream=width,height,color_range,color_space', '-of', 'csv=p=0', out], { encoding: 'utf8' }).trim().replace(/,$/, '')).toBe('640,360,tv,bt709');
      // Paper and the red draft banner.
      for (const crop of ['40:40:300:120', '20:10:20:3']) colours.push([...execFileSync('ffmpeg', ['-v', 'error', '-ss', '2', '-i', out, '-frames:v', '1', '-vf', `crop=${crop},scale=in_color_matrix=bt709:flags=accurate_rnd+full_chroma_int,format=gbrp,scale=1:1:flags=area,format=rgb24`, '-f', 'rawvideo', '-'])]);
    }
    const gap = colours.map((c, k) => Math.max(...c.map((v, i) => Math.abs(v - (k % 2 ? [200, 62, 43] : paper)[i]!))));
    expect(gap.every((g) => g <= 3), `paper ${paper}, films ${JSON.stringify(colours)}`).toBe(true);
  }, 120_000);

  it('refuses a narration that is not the aligned one', async () => {
    const other = path.join(dir, 'other.wav');
    execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'lavfi', '-i', 'sine=d=1:r=48000', other]);
    await expect(renderFilm(readFilm(write()), { audio: other, out: path.join(dir, 'x.mp4') })).rejects.toThrow(/pas celle qui a été alignée/);
  });

  it('refuses a film whose sound and picture do not end together', () => {
    const bad = path.join(dir, 'bad.mp4');
    execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'lavfi', '-i', 'color=red:s=64x64:r=12:d=3', '-f', 'lavfi', '-i', 'sine=d=2:r=48000', bad]);
    expect(() => checkSync(bad, { num: 12, den: 1 })).toThrow(/d’écart/);
  });
});

describe('cache', () => {
  it('never deletes a pinned segment, and removes the oldest others', () => {
    const c = new SegmentCache(path.join(dir, 'c'));
    const keys = ['a', 'b', 'c'].map((k) => k.repeat(24));
    keys.forEach((k, i) => { fs.writeFileSync(c.file(k), Buffer.alloc(1000)); c.commit(k, 1); fs.utimesSync(c.file(k), i + 1, i + 1); });
    fs.writeFileSync(path.join(c.dir, 'autre.mp4'), 'not ours');
    c.pin(keys[0]!);
    expect(c.prune(2000)).toBe(1);
    expect(keys.map((k) => fs.existsSync(c.file(k)))).toEqual([true, false, true]);
    c.prune(0);
    expect(keys.map((k) => fs.existsSync(c.file(k)))).toEqual([true, false, false]);
    expect(fs.existsSync(path.join(c.dir, 'autre.mp4'))).toBe(true);
  });
  it('keeps the decoded clips of the current film', () => {
    const root = path.join(dir, 'clips');
    const [old, used] = ['1'.repeat(20), '2'.repeat(20)].map((k) => path.join(root, k));
    for (const d of [old!, used!]) { fs.mkdirSync(d, { recursive: true }); fs.writeFileSync(path.join(d, 'x.jpg'), Buffer.alloc(1000)); }
    fs.utimesSync(old!, 1, 1);
    pruneClips(root, Date.now() - 60_000, 0);
    expect([old!, used!].map((d) => fs.existsSync(d))).toEqual([false, true]);
  });
});

describe('sound and subtitles', () => {
  it('adds the sounds without changing the length, nor the voice elsewhere', () => {
    const voice = path.join(dir, 'v.wav');
    execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'lavfi', '-i', 'sine=f=200:r=48000:d=12', '-ac', '2', '-c:a', 'pcm_s16le', voice]);
    const out = path.join(dir, 'mix.wav');
    // On purpose across the ten-second blocks.
    expect(mixSfx(voice, [{ at: 9.9 * TICKS_PER_SEC, sfx: 'pop', gainDb: -20 }], out).clipped).toBe(0);
    const [a, b] = [wavInfo(voice), wavInfo(out)];
    expect(b.frames).toBe(a.frames);
    const [x, y] = [fs.readFileSync(voice).subarray(a.dataAt), fs.readFileSync(out).subarray(b.dataAt)];
    const at = 9.9 * 48000 * 4;
    expect(x.subarray(0, at).equals(y.subarray(0, at))).toBe(true);
    expect(x.subarray(at, 480_000 * 4).equals(y.subarray(at, 480_000 * 4))).toBe(false);
    expect(x.subarray(480_000 * 4, 490_000 * 4).equals(y.subarray(480_000 * 4, 490_000 * 4))).toBe(false);
  });
  it('gives a travel one sound, and never piles sounds up', () => {
    const o = (key: string, originX: number, slotEnter = {}) => ({ key, originX, slotEnter, life: { enter: 0 } });
    const S = TICKS_PER_SEC;
    const ir = { sequences: [{ objects: [o('a', 0), o('b', 2160, { x: 3.1 * S, y: 5 * S })], moves: [], cameraMoves: [{ subject: 'a', start: 0, end: S }, { subject: 'b.x', start: 3 * S, end: 4 * S }, { subject: 'b.y', start: 5 * S, end: 6 * S }] }] };
    expect(sfxEvents(ir as never).map((e) => [e.sfx, e.at / S])).toEqual([['whoosh-short', 3.2], ['click-soft', 5]]);
  });
  it('writes readable French subtitles', () => {
    const w = 'Le Japon a une dette de 7 260 euros , soit 207 % du PIB . Est -il en crise ? Oui'.split(' ');
    const srt = subtitlesOf({ audioSha256: 'x', sampleRate: 1000, durationSamples: 99_999, words: w.map((x, i) => ({ w: x, start: i * 300, end: i * 300 + 300, confidence: 1 })) } as never);
    expect(srt).toContain('207\u00a0% du PIB');
    expect(srt).toContain('7\u00a0260');
    expect(srt).toContain('Est-il en crise\u00a0?');
    expect(srt).not.toMatch(/,1000/);
  });
});
