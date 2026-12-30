/**
 * The 3D engine (`crates/ms-scene`), a program apart: it draws a `scene-3d` and gives its pictures straight to FFmpeg.
 * Found in the downloaded package, or built in the repository; `MDE_MOTEUR3D` wins.
 */
import { spawn, spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../../../', import.meta.url));
const NAME = process.platform === 'win32' ? 'moteur-3d.exe' : 'moteur-3d';
export const HOW_TO_GET = 'Download the latest Motion Studio, or in the repository run: cargo build --release -p ms-scene';

export function findEngine3d(): string | undefined {
  if (process.env.MDE_MOTEUR3D) return fs.existsSync(process.env.MDE_MOTEUR3D) ? process.env.MDE_MOTEUR3D : undefined;
  return ['../outils/moteur-3d', 'target/release'].map((d) => path.join(ROOT, d, NAME)).find((p) => fs.existsSync(p));
}

/** What a scene drawn by this very program is remembered under. */
export const engine3dMark = (program: string): string => crypto.createHash('sha256').update(fs.readFileSync(program)).digest('hex').slice(0, 12);

/** What the engine itself says is wrong in a scene, in its own words. Without the engine, nothing is said here. */
export function checkScene3d(scene: unknown): string | undefined {
  const program = findEngine3d();
  if (!program) return undefined;
  const said = spawnSync(program, ['--verifie'], { input: JSON.stringify(scene), encoding: 'utf8', timeout: 10_000, windowsHide: true });
  return said.status === 1 ? said.stderr.trim().replace(/^moteur-3d : /, '') : undefined;
}

type Answer = Record<string, unknown> & { erreur?: string };

/** The engine kept open for a whole film: its shaders are prepared once. */
export class Engine3d {
  private waiting: { resolve: (a: Answer) => void; reject: (e: Error) => void }[] = [];
  private readonly child;
  private words = '';
  private over: Error | undefined;

  private constructor(program: string) {
    this.child = spawn(program, ['--sert'], { stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true });
    this.child.stderr.on('data', (d: Buffer) => { this.words = (this.words + d.toString()).slice(-600); });
    this.child.stdin.on('error', () => {});
    let rest = '';
    this.child.stdout.setEncoding('utf8').on('data', (d: string) => {
      const lines = (rest + d).split('\n');
      rest = lines.pop()!;
      for (const line of lines) {
        const answer = JSON.parse(line) as Answer;
        const next = this.waiting.shift();
        if (answer.erreur) next?.reject(new Error(answer.erreur)); else next?.resolve(answer);
      }
    });
    const end = (why: string) => {
      this.over ??= new Error(`The 3D engine stopped: ${this.words.trim().replace(/^moteur-3d : /, '') || why}`);
      for (const w of this.waiting.splice(0)) w.reject(this.over);
    };
    this.child.on('error', (e) => end(e.message));
    this.child.on('close', (code) => end(`code ${code}`));
  }

  static async start(program = findEngine3d()): Promise<Engine3d> {
    if (!program) throw new Error(`This film has a "scene-3d" but the 3D engine is not here. ${HOW_TO_GET}`);
    const engine = new Engine3d(program);
    await engine.next();
    return engine;
  }
  private next(): Promise<Answer> {
    if (this.over) return Promise.reject(this.over);
    const answer = new Promise<Answer>((resolve, reject) => { this.waiting.push({ resolve, reject }); });
    // Several orders may be under way: a refusal is thrown where it is awaited.
    answer.catch(() => {});
    return answer;
  }
  /** One order. The answers come back in the same sequence. */
  ask(order: unknown, bytes?: Buffer): Promise<Answer> {
    const answer = this.next();
    if (!this.over) {
      this.child.stdin.write(`${JSON.stringify(order)}\n`);
      if (bytes?.length) this.child.stdin.write(bytes);
    }
    return answer;
  }
  /** What the page draws over the 3D picture; nothing removes it. */
  over3d(png?: Buffer): Promise<Answer> {
    return this.ask({ calque: png?.length ?? 0 }, png);
  }
  /** The same as raw bytes, four for each point. */
  over3dRaw(points: Buffer): Promise<Answer> {
    return this.ask({ calquebrut: points.length }, points);
  }
  /** Its peak memory in MB, or 0 when the system does not say. */
  memory(): number {
    if (process.platform === 'win32') {
      const said = spawnSync('powershell', ['-NoProfile', '-Command', `(Get-Process -Id ${this.child.pid}).PeakPagedMemorySize64`], { encoding: 'utf8', timeout: 20_000 });
      return Math.round(Number(said.stdout) / 1048576) || 0;
    }
    try { return Math.round(Number(/VmHWM:\s+(\d+)/.exec(fs.readFileSync(`/proc/${this.child.pid}/status`, 'utf8'))?.[1] ?? 0) / 1024); } catch { return 0; }
  }
  stop(): void {
    this.child.stdin.end();
    setTimeout(() => this.child.kill(), 3000).unref();
  }
}

/** Every `$assets.name` of a scene replaced by its file. */
export function withFiles(value: unknown, files: Record<string, string>): unknown {
  if (typeof value === 'string' && value.startsWith('$assets.')) return files[value.slice(8)] ?? value;
  if (Array.isArray(value)) return value.map((v) => withFiles(v, files));
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, withFiles(v, files)]));
  return value;
}
const WGSL_INCLUDE_RE = /^([ \t]*)\/\/[ \t]*@include[ \t]+["']([^"'\n]+)["'][ \t]*$/gm;

/** Expands `// @include "./file.wgsl"` directives relative to `currentDir`, keeping all paths inside `baseDir` and depth <= 4. */
export function expandWgslIncludes(source: string, baseDir: string, currentDir = baseDir, depth = 0): string {
  if (depth > 4) throw new Error('WGSL @include: maximum nesting depth (4) exceeded');
  return source.replace(WGSL_INCLUDE_RE, (_m, indent: string, rel: string) => {
    const resolved = path.resolve(currentDir, rel);
    const relativeToBase = path.relative(baseDir, resolved);
    if (relativeToBase.startsWith('..') || path.isAbsolute(relativeToBase) || !fs.existsSync(resolved)) {
      throw new Error(`WGSL @include: the file ${rel} is not in this project`);
    }
    const childSrc = fs.readFileSync(resolved, 'utf8');
    const expanded = expandWgslIncludes(childSrc, baseDir, path.dirname(resolved), depth + 1);
    return expanded.split('\n').map((line) => (line ? `${indent}${line}` : line)).join('\n');
  });
}

/** A shape written by hand may live in its own file, `"code": "./forme.wgsl"`: the engine receives its text with any `// @include` expanded. */
export function withCode(value: unknown, baseDir: string): unknown {
  if (Array.isArray(value)) return value.map((v) => withCode(v, baseDir));
  if (!value || typeof value !== 'object') return value;
  return Object.fromEntries(Object.entries(value).map(([k, v]) => {
    if (k !== 'code' || typeof v !== 'string') return [k, withCode(v, baseDir)];
    if (!/^\.\/[^\n]+\.wgsl$/.test(v)) return [k, expandWgslIncludes(v, baseDir, baseDir, 0)];
    const file = path.resolve(baseDir, v);
    const relativeToBase = path.relative(baseDir, file);
    if (relativeToBase.startsWith('..') || path.isAbsolute(relativeToBase) || !fs.existsSync(file)) throw new Error(`"code": the file ${v} is not in this project`);
    return [k, expandWgslIncludes(fs.readFileSync(file, 'utf8'), baseDir, path.dirname(file), 0)];
  }));
}
/** The names behind the `$assets.name` of a scene. */
export const filesOf = (value: unknown): string[] => [...JSON.stringify(value ?? null).matchAll(/"\$assets\.([^"]+)"/g)].map((m) => m[1]!);
