import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { howTo, offered } from './atelier-tools.ts';
import { checkSync, fiveMoments, parseBand, soundOf } from './sound.ts';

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

describe('spectral bands, sync checks, and atelier snippets', () => {
  it('detects sharp band transients and reports missing cue hits', () => {
    const sample = [
      'frame:0 pts:0 pts_time:0.00', 'lavfi.astats.Overall.RMS_level=-50.0',
      'frame:1 pts:1 pts_time:0.03', 'lavfi.astats.Overall.RMS_level=-48.0',
      'frame:2 pts:2 pts_time:0.50', 'lavfi.astats.Overall.RMS_level=-12.0',
      'frame:3 pts:3 pts_time:0.53', 'lavfi.astats.Overall.RMS_level=-28.0',
      'frame:4 pts:4 pts_time:1.20', 'lavfi.astats.Overall.RMS_level=-10.0',
    ].join('\n');
    const band = parseBand(sample);
    expect(band.meanDb).not.toBeNull();
    expect(band.hits).toEqual([0.5, 1.2]);
    expect(checkSync([0.52, 2.5], band.hits)).toEqual(['No hit within ±0.07s of 2.5s']);
    expect(fiveMoments(10, band.hits, ['3-4'])).toHaveLength(5);
  });

  it('returns ready-to-paste snippets for audio, mdsl, and wgsl atelier items', () => {
    const root = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-howto-'));
    try {
      const audio = howTo(root, 'boom', ['atelier/boom/boom.mp3']);
      expect(audio.cue).toBe('cue 1.0s ./atelier/boom/boom.mp3 { volume -6dB }');
      expect(audio.soundtrack).toBe('soundtrack ./atelier/boom/boom.mp3');
      const mdsl = howTo(root, 'brique', ['atelier/brique/brique.mdsl']);
      expect(mdsl.include).toBe('include "./atelier/brique/brique.mdsl"');
      const wgsl = howTo(root, 'eau', ['atelier/eau/eau.wgsl']);
      expect(wgsl.code).toBe('code "./atelier/eau/eau.wgsl"');
    } finally { fs.rmSync(root, { recursive: true, force: true }); }
  });
});

describe('what a script offers', () => {
  it('gives each name with what it takes, never its inside', () => {
    expect(offered("import x from 'y';\n/** Entre en douceur. */\nexport const arrive = (t: number, debut = 0) => 1 - t;\nconst seul = 1;\nexport function toile(l: number, h: number): Gl {\n  return 1;\n}\nexport interface Mot { l: number }\nexport default function Scene({ t }: { t: number }) {"))
      .toEqual(['arrive(t: number, debut = 0) // Entre en douceur.', 'toile(l: number, h: number): Gl', 'interface Mot { l: number }', 'Scene({ t }: { t: number })']);
  });
});
