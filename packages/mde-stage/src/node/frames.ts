import { execFileSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

/** Decodes exactly the frames a clip needs, once. The folder appears only when complete. */
export function extractFrames(file: string, count: number, fps: { num: number; den: number }, cacheDir: string): string {
  const { size, mtimeMs } = fs.statSync(file);
  const key = crypto.createHash('sha256').update(`${path.resolve(file)}|${size}|${mtimeMs}|${count}|${fps.num}/${fps.den}|v2`).digest('hex').slice(0, 20);
  const dir = path.join(cacheDir, key);
  // The date tells the cleanup that this clip is in use.
  if (fs.existsSync(dir)) { const now = new Date(); fs.utimesSync(dir, now, now); return dir; }
  const partial = `${dir}.${process.pid}.partial`;
  fs.mkdirSync(partial, { recursive: true });
  execFileSync('ffmpeg', ['-v', 'error', '-y', '-i', file, '-vf', `fps=${fps.num}/${fps.den},scale='min(1920,iw)':-2`, '-frames:v', String(count), '-q:v', '2', path.join(partial, '%05d.jpg')]);
  fs.renameSync(partial, dir);
  return dir;
}
