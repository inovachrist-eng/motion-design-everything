import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

/** Similarity of two pictures in dB; Infinity when they are identical. */
export function psnr(a: Buffer, b: Buffer): number {
  if (a.equals(b)) return Infinity;
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde8-psnr-'));
  try {
    const files = [a, b].map((png, i) => { const f = path.join(dir, `${i}.png`); fs.writeFileSync(f, png); return f; });
    const r = spawnSync('ffmpeg', ['-hide_banner', '-i', files[0]!, '-i', files[1]!, '-lavfi', 'psnr', '-f', 'null', '-'], { encoding: 'utf8' });
    const m = /average:(inf|[\d.]+)/.exec(r.stderr);
    if (!m) throw new Error(`PSNR illisible : ${r.stderr.slice(-300)}`);
    return m[1] === 'inf' ? Infinity : Number(m[1]);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}
