import { spawn } from 'node:child_process';
import { once } from 'node:events';
import fs from 'node:fs';

/** Part of every cache key: bump it whenever the FFmpeg arguments change. */
export const ENCODER_VERSION = 5;

/** Wraps pictures already encoded by Chrome. Nothing is compressed again. */
export async function wrapH264(h264: Buffer, out: string, fps: { num: number; den: number }): Promise<void> {
  const partial = `${out}.${process.pid}.partial.mp4`;
  const ff = spawn('ffmpeg', ['-v', 'error', '-y', '-f', 'h264', '-framerate', `${fps.num}/${fps.den}`, '-i', '-', '-c', 'copy', '-bsf:v', 'h264_metadata=colour_primaries=1:transfer_characteristics=1:matrix_coefficients=1:video_full_range_flag=0', '-video_track_timescale', '24000', partial], { stdio: ['pipe', 'ignore', 'pipe'] });
  let log = '';
  ff.stderr.on('data', (d) => { log += d; });
  ff.stdin.on('error', () => { /* reported through the exit code */ });
  ff.stdin.end(h264);
  const [code] = await once(ff, 'close') as [number];
  if (code !== 0) { fs.rmSync(partial, { force: true }); throw new Error(`FFmpeg : ${log}`); }
  fs.renameSync(partial, out);
}

export interface Encoder { write(png: Buffer): Promise<void>; end(): Promise<void>; abort(): Promise<void> }
export function openEncoder(out: string, fps: { num: number; den: number }, quality: { crf: number; preset: string; capture: 'png' | 'jpeg' }): Encoder {
  const partial = `${out}.${process.pid}.partial.mp4`;
  const ff = spawn('ffmpeg', ['-v', 'error', '-y', '-f', 'image2pipe', '-c:v', quality.capture === 'png' ? 'png' : 'mjpeg', '-framerate', `${fps.num}/${fps.den}`, '-i', '-', '-vf', `${quality.capture === 'png' ? '' : 'scale=in_color_matrix=bt601:in_range=pc:flags=accurate_rnd+full_chroma_int,format=gbrp,'}scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd+full_chroma_inp+full_chroma_int,format=yuv420p`,
    '-c:v', 'libx264', '-preset', quality.preset, '-crf', String(quality.crf), '-threads', '2', '-colorspace', 'bt709', '-color_primaries', 'bt709', '-color_trc', 'bt709', '-video_track_timescale', '24000', partial], { stdio: ['pipe', 'ignore', 'pipe'] });
  let log = '';
  ff.stderr.on('data', (d) => { log += d; });
  ff.stdin.on('error', () => { /* reported through the exit code */ });
  const closed = once(ff, 'close') as Promise<[number]>;
  return {
    async write(png) {
      if (ff.exitCode !== null) throw new Error(`FFmpeg : ${log}`);
      if (!ff.stdin.write(png)) await Promise.race([once(ff.stdin, 'drain'), closed]);
    },
    async end() {
      ff.stdin.end();
      const [code] = await closed;
      if (code !== 0) { fs.rmSync(partial, { force: true }); throw new Error(`FFmpeg : ${log}`); }
      fs.renameSync(partial, out);
    },
    /** A picture failed: without this, FFmpeg would wait for the next one forever. */
    async abort() {
      ff.kill();
      await closed;
      fs.rmSync(partial, { force: true });
    },
  };
}
