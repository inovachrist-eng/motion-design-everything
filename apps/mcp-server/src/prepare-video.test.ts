import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { validateMdeProjectMultilevel } from '../../../packages/artistique/src/validator-v7.ts';
// @ts-expect-error -- plain JavaScript, run by itself too
import { alignWords, combine, filmOf, FPS, joinSound, onPictures, piecesOf, RATE, speech, spreadWords } from '../../../scripts/prepare-video.mjs';

/** A voice between silences, over the noise of a room. `parts`: seconds of silence, then of voice, and so on. */
function recording(parts: number[], noise = 40, voice = 9000): Int16Array {
  const out: number[] = [];
  let seed = 7;
  parts.forEach((sec, i) => { for (let n = 0; n < sec * RATE; n++) { seed = (seed * 16807) % 2147483647; out.push(((seed / 2147483647) * 2 - 1) * (i % 2 ? voice : noise)); } });
  return Int16Array.from(out);
}

describe('the silences of a filmed video', () => {
  it('finds each moment of voice, whatever the noise of the room', () => {
    for (const noise of [2, 40, 400]) {
      const found = speech(recording([1.5, 2, 1.2, 3, 0.2, 1, 2], noise));
      expect(found).toHaveLength(2); // 0.2 s is a breath: it stays
      expect(found[0]![0]).toBeCloseTo(1.42, 1); expect(found[0]![1]).toBeCloseTo(3.68, 1);
      expect(found[1]![0]).toBeCloseTo(4.62, 1); expect(found[1]![1]).toBeCloseTo(9.08, 1);
    }
  });
  it('keeps everything when nobody stops, and does not take a click for a word', () => {
    const [only] = speech(recording([0, 5]));
    expect(only![1] - only![0]).toBeCloseTo(5, 1);
    expect(speech(recording([1, 0.04, 1, 2, 1]))).toHaveLength(1);
  });
  it('obeys what the person asks to keep and to take out', () => {
    expect(combine([[1, 3]], [[2, 5]], [[2.5, 4]])).toEqual([[1, 2.5], [4, 5]]);
    expect(onPictures([[0, 1], [1.01, 2], [3, 3.05]], 10)).toEqual([[0, 60]]);
  });
  it('keeps picture and sound the same length, to the sample', () => {
    const shots = onPictures([[0.313, 1.77], [2.01, 2.98]], 4);
    expect(joinSound(recording([0, 4]), shots)).toHaveLength((shots.reduce((s: number, [a, b]: number[]) => s + b! - a!, 0) * RATE) / FPS);
  });
  it('makes scenes under twenty seconds, ending where the person pauses, and loses nothing', () => {
    const shots = [[0, 60], [70, 200], [290, 420], [430, 520], [600, 1500]];
    const pieces = piecesOf(shots);
    expect(pieces[0]!.at(-1)).toEqual([70, 200]); // the longest pause comes after
    for (const p of pieces) expect(p.reduce((s: number, [a, b]: number[]) => s + b! - a!, 0) / FPS).toBeLessThan(20);
    expect(pieces.flat().reduce((s: number, [a, b]: number[]) => s + b! - a!, 0)).toBe(1310);
  });
});

describe('the words of a filmed video', () => {
  const heard = ['je', 'pose', 'ma', 'vidéau', 'ici'].map((w, i) => ({ w, start: i * 1000, end: i * 1000 + 800 }));
  it('takes the spelling from the text and the time from the voice', () => {
    const { words, differs } = alignWords(['Je', 'pose', 'ma', 'vidéo,', 'juste', 'ici.'], heard);
    expect(words.map((w: { w: string }) => w.w).join(' ')).toBe('Je pose ma vidéo, juste ici.');
    expect(words[3]).toMatchObject({ start: 3000 }); expect(words[5]).toMatchObject({ start: 4000 });
    expect(words[4]!.start).toBeGreaterThanOrEqual(3800);
    expect(differs.map((d: { ecrit: string }) => d.ecrit).sort()).toEqual(['juste', 'vidéo,']);
  });
  it('spreads a text over the moments of voice, in order, never in a silence', () => {
    const words = spreadWords('Bonjour à tous. On commence maintenant.', [[1, 2], [4, 5.5]]);
    expect(words).toHaveLength(6);
    for (const [i, w] of words.entries()) { const s = w.start / RATE; expect((s >= 1 && s <= 2) || (s >= 4 && s <= 5.5)).toBe(true); if (i) expect(w.start).toBeGreaterThan(words[i - 1]!.start); }
    expect(words[3]!.start / RATE).toBeCloseTo(4, 1);
  });
});

describe('the film made from a filmed video', () => {
  const done = (nombre: number) => ({ format: '16:9', voix: 'voix/moi.wav', onde: 'donnees/moi-onde.json', mots: { nombre }, passages: [{ id: 'moi-1', sec: 6, coupes: [2.5] }, { id: 'moi-2', sec: 4, coupes: [] }] });
  it('can be drawn at once, with or without its words', () => {
    const baseDir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-filme-'));
    fs.mkdirSync(path.join(baseDir, 'voix'));
    fs.writeFileSync(path.join(baseDir, 'voix/moi-mots.json'), JSON.stringify({ sampleRate: RATE, words: [{ w: 'Moi', start: 0, end: 9 }] }));
    // The window copies what it needs of the library before it prepares the film.
    for (const kind of ['composants', 'scripts']) fs.cpSync(path.join(import.meta.dirname, '../../../packages/atelier-depart', kind), path.join(baseDir, 'atelier'), { recursive: true });
    for (const n of [0, 12]) {
      const { diagnostics } = validateMdeProjectMultilevel(filmOf(done(n), { titre: 'Moi' }) as never, { baseDir, checkFilesOnDisk: false } as never);
      expect(diagnostics.filter((d: { severity: string }) => d.severity === 'error').map((d: { code: string; message: string }) => `${d.code} ${d.message}`)).toEqual([]);
    }
    fs.rmSync(baseDir, { recursive: true });
  });
});
