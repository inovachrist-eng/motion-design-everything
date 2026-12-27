import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { pruneCacheLru, runFfmpegAtomic } from '../../../../scripts/render-artistique.mjs';

let dir = '';
beforeEach(() => { dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-lot0-')); });
afterEach(() => fs.rmSync(dir, { recursive: true, force: true }));

const HAS_FFMPEG = spawnSync('ffmpeg', ['-version']).status === 0;

function cacheFile(name: string, mb: number, ageSec: number) {
  const full = path.join(dir, name);
  fs.writeFileSync(full, Buffer.alloc(mb * 1024 * 1024));
  const t = Date.now() / 1000 - ageSec;
  fs.utimesSync(full, t, t);
}

describe('MDE v8 lot 0 — cache pruning (REN-01, REN-04)', () => {
  it('never removes a pinned scene, even when it is the oldest and the cap is exceeded', () => {
    cacheFile('scene-current.mp4', 2, 900);
    cacheFile('scene-old.mp4', 2, 500);
    pruneCacheLru(dir, 1, new Set(['scene-current']));
    expect(fs.readdirSync(dir)).toEqual(['scene-current.mp4']);
  });

  it('removes the oldest files first, video batches included, and stops under the cap', () => {
    cacheFile('vbatch-a.mp4', 2, 900);
    cacheFile('scene-b.mp4', 1, 100);
    pruneCacheLru(dir, 1);
    expect(fs.readdirSync(dir)).toEqual(['scene-b.mp4']);
  });

  it('leaves unknown files alone', () => {
    cacheFile('notes.bin', 2, 900);
    pruneCacheLru(dir, 1);
    expect(fs.readdirSync(dir)).toEqual(['notes.bin']);
  });
});

describe.skipIf(!HAS_FFMPEG)('MDE v8 lot 0 — FFmpeg failures are blocking (REN-03)', () => {
  it('throws and leaves neither output nor partial file', () => {
    const out = path.join(dir, 'vbatch-x.mp4');
    expect(() => runFfmpegAtomic(['-y', '-i', path.join(dir, 'missing.mp4')], out, 'video batch merge')).toThrow(
      /video batch merge failed/,
    );
    expect(fs.readdirSync(dir)).toEqual([]);
  });

  it('keeps the previous output when the new merge fails', () => {
    const out = path.join(dir, 'vbatch-x.mp4');
    fs.writeFileSync(out, 'previous');
    expect(() => runFfmpegAtomic(['-y', '-i', 'missing.mp4'], out, 'merge')).toThrow();
    expect(fs.readFileSync(out, 'utf8')).toBe('previous');
  });

  it('publishes a complete file on success', () => {
    const out = path.join(dir, 'ok.mp4');
    runFfmpegAtomic(['-y', '-f', 'lavfi', '-i', 'color=c=black:s=64x64:d=0.2', '-pix_fmt', 'yuv420p'], out, 'merge');
    expect(fs.readdirSync(dir)).toEqual(['ok.mp4']);
    expect(fs.statSync(out).size).toBeGreaterThan(0);
  });
});
