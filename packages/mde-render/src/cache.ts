import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { sha256File } from '../../mde-core/src/node/load-project.ts';

export interface SegmentRecord { key: string; frames: number; sha256: string; bytes: number }

/** Finished segments, named after everything that makes their pictures. */
export class SegmentCache {
  readonly dir: string;
  private readonly pinned = new Set<string>();
  constructor(dir: string) {
    this.dir = path.resolve(dir);
    fs.mkdirSync(this.dir, { recursive: true });
  }
  static key(parts: unknown): string {
    return crypto.createHash('sha256').update(JSON.stringify(parts)).digest('hex').slice(0, 24);
  }
  file(key: string): string { return path.join(this.dir, `${key}.mp4`); }
  private sheet(key: string): string { return path.join(this.dir, `${key}.json`); }

  /** A segment of the current film can never be deleted by the cleanup. */
  pin(key: string): void { this.pinned.add(key); }

  /** The segment, only if the file is exactly the one that was finished. */
  find(key: string, frames: number): SegmentRecord | null {
    if (!fs.existsSync(this.sheet(key)) || !fs.existsSync(this.file(key))) return null;
    let r: SegmentRecord;
    try { r = JSON.parse(fs.readFileSync(this.sheet(key), 'utf8')); } catch { return null; }
    if (r.frames !== frames || r.bytes !== fs.statSync(this.file(key)).size || r.sha256 !== sha256File(this.file(key))) return null;
    const now = new Date();
    fs.utimesSync(this.file(key), now, now);
    return r;
  }
  /** Called once the video is complete: the sheet is what makes it valid. */
  commit(key: string, frames: number): SegmentRecord {
    const file = this.file(key);
    const r = { key, frames, sha256: sha256File(file), bytes: fs.statSync(file).size };
    fs.writeFileSync(`${this.sheet(key)}.tmp`, JSON.stringify(r));
    fs.renameSync(`${this.sheet(key)}.tmp`, this.sheet(key));
    return r;
  }
  /** Oldest first, never a pinned one. Only files this class writes are considered. */
  prune(maxBytes: number): number {
    const list = fs.readdirSync(this.dir).filter((f) => /^[0-9a-f]{24}\.mp4$/.test(f))
      .map((f) => ({ key: f.slice(0, 24), ...fs.statSync(path.join(this.dir, f)) }))
      .map((s) => ({ key: s.key, size: s.size, at: s.mtimeMs })).sort((a, b) => a.at - b.at);
    const day = Date.now() - 86_400_000;
    for (const f of fs.readdirSync(this.dir).filter((x) => /^[0-9a-f]{24}\.mp4\.\d+\.partial\.mp4$/.test(x))) if (fs.statSync(path.join(this.dir, f)).mtimeMs < day) fs.rmSync(path.join(this.dir, f), { force: true });
    let total = list.reduce((s, x) => s + x.size, 0);
    let removed = 0;
    for (const s of list) {
      if (total <= maxBytes) break;
      if (this.pinned.has(s.key)) continue;
      fs.rmSync(this.sheet(s.key), { force: true });
      fs.rmSync(this.file(s.key), { force: true });
      total -= s.size;
      removed += 1;
    }
    return removed;
  }
}
