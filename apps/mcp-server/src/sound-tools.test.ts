import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, describe, expect, it } from 'vitest';
import { filmSound } from './film-sound.ts';
import { fitsAFilm, mayAskOpenverse, rankSounds } from './sound-tools.ts';

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-sons-'));
afterAll(() => fs.rmSync(dir, { recursive: true, force: true }));
const item = (id: string, license: string, durationSec?: number) => ({ id, kind: 'audio' as const, title: id, author: 'a', license, page: `https://x/${id}`, ...(durationSec ? { durationSec } : {}) });

describe('sounds from Openverse', () => {
  it('keeps only what a published film may use', () => {
    expect(['CC0', 'Public domain', 'CC BY 4.0', 'CC BY-SA 4.0'].map(fitsAFilm)).toEqual([true, true, true, false]);
  });
  it('puts short effects first, and CC0 before CC BY when alike', () => {
    const ranked = rankSounds([item('long', 'CC0', 40), item('by', 'CC BY 4.0', 1), item('sa', 'CC BY-SA 4.0', 1), item('zero', 'CC0', 2), item('mid', 'CC0', 9)]);
    expect(ranked.map((m) => m.id)).toEqual(['zero', 'by', 'mid', 'long']);
  });
  it('asks Openverse 20 times a minute and 200 times a day at most', () => {
    const file = path.join(dir, 'appels.json');
    const t = 1_000_000_000;
    for (let i = 0; i < 20; i++) expect(mayAskOpenverse(t + i, file).ok).toBe(true);
    expect(mayAskOpenverse(t + 30, file)).toEqual({ ok: false, wait: expect.stringContaining('minute') });
    expect(mayAskOpenverse(t + 61_000, file).ok).toBe(true);
    fs.writeFileSync(file, JSON.stringify(Array.from({ length: 200 }, (_, i) => t + i * 400_000)));
    expect(mayAskOpenverse(t + 80_000_000, file)).toEqual({ ok: false, wait: expect.stringContaining('day') });
  });
});

describe('the sound of a film, before the render', () => {
  it('says each sound with its second, the cuts, and what is off', async () => {
    fs.mkdirSync(path.join(dir, 'atelier', 'porte'), { recursive: true });
    execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'lavfi', '-i', 'sine=duration=0.3', path.join(dir, 'atelier', 'porte', 'porte.wav')]);
    fs.writeFileSync(path.join(dir, 'film.json'), JSON.stringify({
      fps: 30, direction: { sfx: true },
      scenes: [
        { id: 'a', durationSec: 4, narrationMode: 'silent', transition: { type: 'cut' }, cues: [{ atSec: 1, sfx: 'porte' }] },
        { id: 'b', durationSec: 4, narrationMode: 'silent', transition: { type: 'cut' }, cues: [{ atSec: 0, sfx: 'pop-card' }, { atSec: 3.8, sfx: 'porte' }, { atSec: 1, sfx: 'rien' }] },
        { id: 'c', durationSec: 4, narrationMode: 'silent', transition: { type: 'cut' } },
      ],
    }));
    const r = await filmSound(dir, async () => [{ id: 'vent', name: 'Vent' }]);
    expect(r.cuts).toEqual([4, 8]);
    expect(r.sounds.map(({ hits: _h, ...s }) => s)).toEqual([{ at: 1, name: 'porte', from: 'atelier' }, { at: 4, name: 'pop-card', from: 'calcul' }, { at: 7.8, name: 'porte', from: 'atelier' }]);
    expect(r.notes.map((n) => n.code).sort()).toEqual(['son-calcule', 'son-inconnu', 'son-pres-coupe']);
    expect(r.atelier).toBeUndefined();
  });
});
