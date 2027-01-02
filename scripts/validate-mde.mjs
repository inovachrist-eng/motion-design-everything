#!/usr/bin/env node
/**
 * Blocking Multilevel Static CLI Validator for a film in the MDE language (TS + optional Rust ms-mde-core).
 * Loads external `visionRef`, `tokensRef`, and `audioBlueprintRef` automatically.
 * Flags:
 *   --spec <film.mdsl>
 *   --v7-strict            Enforce strict MDE v7 rules (content only, canonical key, no legacy keys)
 *   --json-diagnostics     Output full structured MdeDiagnostic[] report
 *   --audio-duration <sec> Optional master audio duration override
 *   --strict-keys          Require stable `key` on Rust core
 *   --bench                Print JS vs Rust validation benchmark
 */
import fs from 'node:fs';
import path from 'node:path';
import { performance } from 'node:perf_hooks';
import { resolveExternalTokensAndVision } from '../packages/artistique/src/contracts.ts';
import { validateMdeProjectMultilevel } from '../packages/artistique/src/validator-v7.ts';
import { loadFilmSpec, validateWithRustCore } from '../packages/mde-native/src/index.ts';

function arg(name, fallback = '') {
  const idx = process.argv.indexOf(`--${name}`);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

const specPath = arg('spec') || process.argv[2];
if (!specPath || !fs.existsSync(specPath)) {
  console.error(
    'Usage: node --experimental-strip-types scripts/validate-mde.mjs --spec <film.mdsl> [--v7-strict] [--json-diagnostics] [--audio-duration SEC] [--strict-keys] [--bench]',
  );
  process.exit(2);
}

const V7_STRICT = process.argv.includes('--v7-strict');
const STRICT_KEYS = process.argv.includes('--strict-keys') || V7_STRICT;
const BENCH = process.argv.includes('--bench');
const AUDIO_DUR = arg('audio-duration', '');
const XFADE_OVERLAP = arg('xfade-overlap', '0');

const absSpec = path.resolve(specPath);
const baseDir = path.dirname(absSpec);
let raw;
try {
  raw = loadFilmSpec(absSpec);
} catch (e) {
  console.error(e.message);
  process.exit(1);
}

// Load optional external visionRef, tokensRef, and audioBlueprintRef (read-only)
const { vision, tokens } = resolveExternalTokensAndVision(raw, baseDir);
let audioBlueprint;
const bpRef = raw.audioBlueprintRef || vision?.audioBlueprintRef;
if (bpRef) {
  const bpPath = path.isAbsolute(bpRef) ? bpRef : path.resolve(baseDir, bpRef);
  if (fs.existsSync(bpPath)) {
    try {
      audioBlueprint = JSON.parse(fs.readFileSync(bpPath, 'utf8'));
    } catch {
      audioBlueprint = undefined;
    }
  }
}

const t0 = performance.now();
const report = validateMdeProjectMultilevel(raw, {
  file: path.basename(absSpec),
  baseDir,
  repoRoot: process.cwd(),
  vision,
  tokens,
  audioBlueprint,
  strictV7: V7_STRICT || raw.$schema === 'mde/v7',
  checkFilesOnDisk: true,
});
const jsMs = Number((performance.now() - t0).toFixed(3));

const rustRes = validateWithRustCore(absSpec.endsWith('.mdsl') ? raw : absSpec, {
  strictKeys: STRICT_KEYS,
  audioDurationSec: AUDIO_DUR ? Number(AUDIO_DUR) : undefined,
  xfadeOverlapSec: Number(XFADE_OVERLAP) || 0,
});

if (BENCH) {
  const speedupPct =
    rustRes && jsMs > 0 ? Number((((jsMs - rustRes.elapsedMs) / jsMs) * 100).toFixed(1)) : null;
  console.log(
    JSON.stringify(
      {
        bench: true,
        jsMs,
        rustMs: rustRes?.elapsedMs ?? null,
        rustEngine: rustRes?.engine ?? 'unavailable',
        reductionPct: speedupPct,
        tsOk: report.ok,
        tsErrorCount: report.errorCount,
        tsWarnCount: report.warnCount,
        rustOk: rustRes?.ok ?? null,
        rustIssues: rustRes?.report?.issues ?? [],
      },
      null,
      2,
    ),
  );
  if (!report.ok || (rustRes && !rustRes.ok)) process.exit(1);
  process.exit(0);
}

console.log(JSON.stringify(report, null, 2));
if (!report.ok || (rustRes && !rustRes.ok)) {
  if (rustRes && !rustRes.ok) {
    console.error('RUST ms-mde-core VALIDATION ISSUES:', JSON.stringify(rustRes.report.issues, null, 2));
  }
  process.exit(1);
}
