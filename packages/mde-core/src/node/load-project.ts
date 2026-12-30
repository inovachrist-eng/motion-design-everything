import { execFileSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { loadFilmSpec } from '../../../mde-native/src/index.ts';
import type { AssetFacts, CompileInput } from '../structure.ts';

const readJson = (file: string): any => {
  let text: string;
  try { text = fs.readFileSync(file, 'utf8'); } catch { throw new Error(`Fichier introuvable : ${file}`); }
  try { return JSON.parse(text); } catch (e) { throw new Error(`JSON illisible : ${file} (${(e as Error).message})`); }
};

/** Reads by blocks: a master file may weigh several gigabytes. */
export function sha256File(file: string): string {
  const hash = crypto.createHash('sha256');
  const fd = fs.openSync(file, 'r');
  try {
    const block = Buffer.allocUnsafe(1 << 20);
    for (let n = fs.readSync(fd, block); n > 0; n = fs.readSync(fd, block)) hash.update(block.subarray(0, n));
  } finally { fs.closeSync(fd); }
  return hash.digest('hex');
}

function clipSeconds(file: string): number {
  const out = execFileSync('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', file], { encoding: 'utf8' });
  const sec = Number(out.trim());
  if (!Number.isFinite(sec)) throw new Error(`Durée illisible : ${file}`);
  return sec;
}

export interface Plans { dir: string; sourceSha256: string; /** From the farthest to the nearest. */ plans: { file: string; depth: number }[]; decor: Record<string, string> }
/** A picture cut into depth planes; null when a file is missing. */
export function readPlans(dir: string): Plans | null {
  const index = path.join(dir, 'plans.json');
  if (!fs.existsSync(index)) return null;
  const p = { dir, ...readJson(index) } as Plans;
  return [...p.plans.map((x) => x.file), ...Object.values(p.decor)].every((f) => fs.existsSync(path.join(dir, f))) ? p : null;
}

/** Reads the film (film.mdsl, or what the program made from it) and the facts the pure compiler needs. Nothing is written. */
export function loadProject(file: string): CompileInput {
  const project: any = loadFilmSpec(file);
  const dir = path.dirname(path.resolve(file));
  if (typeof project?.transcriptRef !== 'string') return { project, transcript: null };
  const assets: Record<string, AssetFacts> = {};
  for (const [id, a] of Object.entries<any>(project.assets ?? {})) {
    if (typeof a?.src !== 'string' || typeof a?.manifest !== 'string') continue;
    const src = path.resolve(dir, a.src);
    const sheet = path.resolve(dir, a.manifest);
    const exists = fs.existsSync(src);
    const plans = typeof a.plans === 'string' ? readPlans(path.resolve(dir, a.plans)) : undefined;
    assets[id] = {
      exists,
      ...(plans !== undefined ? { plansOf: plans?.sourceSha256 ?? null, decor: Boolean(plans && Object.keys(plans.decor).length) } : {}),
      ...(exists ? { sha256: sha256File(src) } : {}),
      ...(fs.existsSync(sheet) ? { manifest: readJson(sheet) } : {}),
      ...(exists && /\.(mp4|mov|webm|mkv)$/i.test(src) ? { durationSec: clipSeconds(src) } : {}),
    };
  }
  // A missing transcript is a diagnostic, so that the other errors are still reported with it.
  const transcript = path.resolve(dir, project.transcriptRef);
  return { project, transcript: fs.existsSync(transcript) ? readJson(transcript) : null, assets };
}
