import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

/** What an FFmpeg filter says of two pictures. */
function compare(a: Buffer, b: Buffer, filter: string, read: RegExp): string {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde8-compare-'));
  try {
    const files = [a, b].map((picture, i) => { const f = path.join(dir, `${i}.${picture[0] === 0xff ? 'jpg' : 'png'}`); fs.writeFileSync(f, picture); return f; });
    const r = spawnSync('ffmpeg', ['-hide_banner', '-i', files[0]!, '-i', files[1]!, '-lavfi', filter, '-f', 'null', '-'], { encoding: 'utf8' });
    if (r.error) throw new Error(`FFmpeg ne démarre pas : ${r.error.message}`);
    const m = read.exec(r.stderr);
    if (!m) throw new Error(`${filter} illisible : ${r.stderr.slice(-300)}`);
    return m[1]!;
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

/** Similarity of two pictures in dB; Infinity when they are identical. */
export function psnr(a: Buffer, b: Buffer): number {
  if (a.equals(b)) return Infinity;
  const said = compare(a, b, 'psnr', /average:(inf|[\d.]+)/);
  return said === 'inf' ? Infinity : Number(said);
}

/** Similarity of shapes, as an eye sees them: 1 when nothing differs. */
export const ssim = (a: Buffer, b: Buffer): number => (a.equals(b) ? 1 : Number(compare(a, b, 'ssim', /All:([\d.]+)/)));
