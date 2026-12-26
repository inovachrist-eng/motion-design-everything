import { execFileSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import type { Diagnostic } from '../../../mde-core/src/diagnostics.ts';
import type { IrProject } from '../../../mde-core/src/ir.ts';
import { loadProject } from '../../../mde-core/src/node/load-project.ts';
import type { CompileInput } from '../../../mde-core/src/structure.ts';
import { nearestFrame, tickToSec } from '../../../mde-core/src/ticks.ts';
import { openEncoder, openStage, type Stage } from './render.ts';

export interface FilmInput { input: CompileInput; files: Record<string, string>; credits: Record<string, string> }

export function readFilm(projectFile: string): FilmInput {
  const input = loadProject(projectFile);
  const dir = path.dirname(path.resolve(projectFile));
  const files: Record<string, string> = {};
  const credits: Record<string, string> = {};
  for (const [id, a] of Object.entries((input.project as { assets?: Record<string, { src: string }> }).assets ?? {})) {
    files[id] = path.resolve(dir, a.src);
    const credit = (input.assets?.[id]?.manifest as { attribution?: string } | undefined)?.attribution;
    if (credit) credits[id] = credit;
  }
  return { input, files, credits };
}

/** Frames [from, to) of one sequence, in order. */
export async function drawRange(stage: Stage, from: number, to: number, write: (png: Buffer, index: number) => Promise<void>): Promise<void> {
  for (let i = from; i < to; i++) await write(await stage.frame(i), i);
}

export interface FilmResult { ok: boolean; diagnostics: Diagnostic[]; ir: IrProject | null; stats?: Record<string, number | string> }

export async function renderFilm(o: { project: string; audio: string; out: string; segmented?: boolean }): Promise<FilmResult> {
  const t0 = performance.now();
  const film = readFilm(o.project);
  const wanted = (film.input.transcript as { audioSha256?: string } | null)?.audioSha256;
  const digest = crypto.createHash('sha256').update(fs.readFileSync(o.audio)).digest('hex');
  if (wanted !== undefined && wanted !== digest) throw new Error('Cette narration n’est pas celle qui a été alignée : les images seraient décalées. Refaire l’alignement.');

  const options = { files: film.files, credits: film.credits };
  let stage = await openStage(options);
  const work = `${path.resolve(o.out)}.parts`;
  try {
    const { ok, diagnostics, ir } = await stage.compile(film.input);
    if (!ok || !ir) return { ok: false, diagnostics, ir };
    fs.mkdirSync(work, { recursive: true });
    const parts: string[] = [];
    const total = nearestFrame(ir.totalTicks, ir.fps);
    for (const [q, seq] of ir.sequences.entries()) {
      const ranges = o.segmented ? seq.segments.map((s) => [s.startFrame, s.endFrame] as const) : [[nearestFrame(seq.start, ir.fps), nearestFrame(seq.end, ir.fps)] as const];
      for (const [i, [from, to]] of ranges.entries()) {
        // A segment must not depend on what was drawn before it: each one gets a new browser.
        if (o.segmented && parts.length) { await stage.close(); stage = await openStage(options); }
        await stage.load(ir, seq);
        const file = path.join(work, `${String(q).padStart(3, '0')}-${String(i).padStart(4, '0')}.mp4`);
        const encoder = openEncoder(file, ir.fps);
        await drawRange(stage, from, to, (png) => encoder.write(png));
        await encoder.end();
        parts.push(file);
      }
    }
    const list = path.join(work, 'list.txt');
    fs.writeFileSync(list, parts.map((p) => `file '${path.basename(p)}'`).join('\n'));
    const partial = `${path.resolve(o.out)}.partial.mp4`;
    execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'concat', '-safe', '0', '-i', list, '-i', o.audio, '-map', '0:v', '-map', '1:a', '-c:v', 'copy', '-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart', partial]);
    const frames = Number(execFileSync('ffprobe', ['-v', 'error', '-select_streams', 'v', '-count_packets', '-show_entries', 'stream=nb_read_packets', '-of', 'csv=p=0', partial], { encoding: 'utf8' }).trim().replace(/,$/, ''));
    if (frames !== total) throw new Error(`${frames} images écrites, ${total} attendues : film refusé.`);
    fs.renameSync(partial, o.out);
    fs.rmSync(work, { recursive: true, force: true });
    const elapsed = (performance.now() - t0) / 1000;
    return { ok: true, diagnostics, ir, stats: { frames, seconds: tickToSec(ir.totalTicks), segments: parts.length, elapsedSec: Math.round(elapsed * 10) / 10, secPerFrame: Math.round((elapsed / frames) * 1000) / 1000 } };
  } finally {
    await stage.close();
  }
}
