import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { offered } from './atelier-tools.ts';
import { soundOf } from './sound.ts';

const make = (name: string, filter: string) => {
  const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'mde-son-')), name);
  execFileSync('ffmpeg', ['-v', 'error', '-f', 'lavfi', '-i', filter, '-ar', '48000', file]);
  return file;
};

describe('a sound nobody hears', () => {
  it('says how loud it is, where it is silent and that its end is cut', async () => {
    const cut = await soundOf(make('coupe.wav', "aevalsrc='0.05*sin(2*PI*440*t)*(1-between(t,2,3))':d=5"));
    expect(cut.seconds).toBeCloseTo(5, 0);
    expect(cut.loudness_lufs).toBeLessThan(-20);
    expect(cut.silences).toEqual(['2-3']);
    expect(cut.shape).toMatch(/^[1-9]+0+[1-9]+$/);
    expect(cut.to_fix.join(' ')).toMatch(/Too quiet.*stops at once/);
    const good = await soundOf(make('bon.wav', "aevalsrc='0.24*sin(2*PI*440*t)*min(1,(5-t)*2)':d=5"));
    expect(good.to_fix).toEqual([]);
    expect(JSON.stringify(cut).length).toBeLessThan(600);
  }, 30_000);
});

describe('what a script offers', () => {
  it('gives each name with what it takes, never its inside', () => {
    expect(offered("import x from 'y';\n/** Entre en douceur. */\nexport const arrive = (t: number, debut = 0) => 1 - t;\nconst seul = 1;\nexport function toile(l: number, h: number): Gl {\n  return 1;\n}\nexport interface Mot { l: number }\nexport default function Scene({ t }: { t: number }) {"))
      .toEqual(['arrive(t: number, debut = 0) // Entre en douceur.', 'toile(l: number, h: number): Gl', 'interface Mot { l: number }', 'Scene({ t }: { t: number })']);
  });
});
