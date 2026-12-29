/**
 * @motion-studio/mde-native — Node.js bridge to Rust `crates/ms-mde-core` (Oxide architecture).
 * Ready for drop-in NAPI-RS `*.node` addon; uses the compiled `target/release/ms-mde-core` binary
 * today with zero-regression TS fallback if not built.
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

export interface NativeValidationResult {
  engine: 'rust-ms-mde-core' | 'ts-fallback';
  elapsedMs: number;
  ok: boolean;
  report: {
    ok: boolean;
    engine: string;
    scene_count: number;
    key_count: number;
    error_count: number;
    warn_count: number;
    total_duration_sec: number;
    issues: Array<{ severity: string; code: string; scene_key?: string; message: string }>;
  };
}

export function findRustCoreBinary(repoRoot = process.cwd()): string | null {
  const exe = process.platform === 'win32' ? 'ms-mde-core.exe' : 'ms-mde-core';
  const candidates = [
    path.join(repoRoot, 'target', 'release', exe),
    path.join(repoRoot, 'target', 'debug', exe),
  ];
  return candidates.find((p) => fs.existsSync(p)) || null;
}

export function validateWithRustCore(
  specPathOrObj: string | Record<string, unknown>,
  opts: { strictKeys?: boolean; audioDurationSec?: number; xfadeOverlapSec?: number; repoRoot?: string } = {},
): NativeValidationResult | null {
  const bin = findRustCoreBinary(opts.repoRoot);
  if (!bin) return null;

  let tmpPath = '';
  const targetPath =
    typeof specPathOrObj === 'string'
      ? specPathOrObj
      : ((tmpPath = path.join(os.tmpdir(), `mde-core-${Date.now()}.json`)),
        fs.writeFileSync(tmpPath, JSON.stringify(specPathOrObj), 'utf8'),
        tmpPath);

  try {
    const args = ['validate', targetPath];
    if (opts.strictKeys) args.push('--strict-keys');
    if (opts.audioDurationSec !== undefined) args.push('--audio-duration', String(opts.audioDurationSec));
    if (opts.xfadeOverlapSec !== undefined) args.push('--xfade-overlap', String(opts.xfadeOverlapSec));

    const res = spawnSync(bin, args, { encoding: 'utf8', timeout: 10_000 });
    const stdout = (res.stdout || '').trim();
    if (!stdout) return null;
    const parsed = JSON.parse(stdout);
    return {
      engine: 'rust-ms-mde-core',
      elapsedMs: Number(parsed.elapsedMs ?? 0),
      ok: Boolean(parsed.report?.ok),
      report: parsed.report,
    };
  } catch {
    return null;
  } finally {
    if (tmpPath && fs.existsSync(tmpPath)) {
      try { fs.unlinkSync(tmpPath); } catch { /* ignore */ }
    }
  }
}

/**
 * Reads a film: film.json as is, or film.mdsl (the MDE language) compiled by `mde-lang`
 * (`cargo build --release -p ms-mde-lang`). The errors come with their line, and stop the reading.
 */
export function loadFilmSpec(specPath: string, repoRoot = process.cwd()): Record<string, unknown> {
  if (!specPath.endsWith('.mdsl')) return JSON.parse(fs.readFileSync(specPath, 'utf8'));
  const exe = process.platform === 'win32' ? 'mde-lang.exe' : 'mde-lang';
  const bin = [path.join(repoRoot, 'target', 'release', exe), path.join(repoRoot, 'target', 'debug', exe)].find((p) => fs.existsSync(p));
  if (!bin) throw new Error(`${specPath}: to read a .mdsl film, build the language first: cargo build --release -p ms-mde-lang`);
  const res = spawnSync(bin, ['compile', specPath], { encoding: 'utf8', timeout: 30_000, maxBuffer: 200e6 });
  if (res.status !== 0) throw new Error(`${specPath}:\n${(res.stderr || res.error?.message || '').trim()}`);
  if (res.stderr?.trim()) console.error(res.stderr.trim());
  return JSON.parse(res.stdout);
}
