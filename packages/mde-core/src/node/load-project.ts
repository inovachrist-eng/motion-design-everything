import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import type { AssetFacts, CompileInput } from '../structure.ts';

const readJson = (file: string): any => {
  let text: string;
  try { text = fs.readFileSync(file, 'utf8'); } catch { throw new Error(`Fichier introuvable : ${file}`); }
  try { return JSON.parse(text); } catch (e) { throw new Error(`JSON illisible : ${file} (${(e as Error).message})`); }
};

function clipSeconds(file: string): number {
  const out = execFileSync('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', file], { encoding: 'utf8' });
  const sec = Number(out.trim());
  if (!Number.isFinite(sec)) throw new Error(`Durée illisible : ${file}`);
  return sec;
}

/** Reads the project and the facts the pure compiler needs. Nothing is written. */
export function loadProject(file: string): CompileInput {
  const project = readJson(file);
  const dir = path.dirname(path.resolve(file));
  if (typeof project?.transcriptRef !== 'string') return { project, transcript: null };
  const assets: Record<string, AssetFacts> = {};
  for (const [id, a] of Object.entries<any>(project.assets ?? {})) {
    if (typeof a?.src !== 'string' || typeof a?.manifest !== 'string') continue;
    const src = path.resolve(dir, a.src);
    const sheet = path.resolve(dir, a.manifest);
    const exists = fs.existsSync(src);
    assets[id] = {
      exists,
      ...(fs.existsSync(sheet) ? { manifest: readJson(sheet) } : {}),
      ...(exists && /\.(mp4|mov|webm|mkv)$/i.test(src) ? { durationSec: clipSeconds(src) } : {}),
    };
  }
  // A missing transcript is a diagnostic, so that the other errors are still reported with it.
  const transcript = path.resolve(dir, project.transcriptRef);
  return { project, transcript: fs.existsSync(transcript) ? readJson(transcript) : null, assets };
}
