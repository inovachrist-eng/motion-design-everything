#!/usr/bin/env node
/**
 * Reproducible, zero-AI benchmark comparing film.json and film.mdsl on real repository films.
 * Measures:
 *   1. File size (bytes, chars, lines) and estimated tokens (Math.ceil(chars / 4), explicitly marked estimated).
 *   2. Parse / compile time (ms, median of 10 runs): JSON.parse vs mde-lang compile.
 *   3. Pre-render errors caught on a deterministic corpus of 6 real authoring errors: JSON.parse vs mde-lang check --json.
 *   4. AI session baseline (real Dec 28 B02 measurement from benchmarks/baseline/B02/mesures.json) vs live .mdsl session (not_run).
 *
 * Usage:
 *   node benchmarks/json-vs-mdsl.mjs [--out benchmarks/results-json-vs-mdsl.json] [--runs 10]
 */
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { performance } from 'node:perf_hooks';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '..');

const PAIRS = [
  {
    id: 'caret',
    label: 'Caret (16 scenes, 60s)',
    json: 'examples/caret/json/film.json',
    mdsl: 'examples/caret/mdsl/film.mdsl',
  },
  {
    id: 'nexora',
    label: 'NEXORA (scene-hdr)',
    json: 'benchmarks/analysis/nexora-scene-hdr/film.json',
    mdsl: 'crates/ms-mde-lang/tests/films/nexora.mdsl',
  },
];

// Deterministic corpus of 6 real authoring errors.
// Each case has an equivalent JSON representation (tested with JSON.parse)
// and an .mdsl representation (tested with mde-lang check --json).
const ERROR_CORPUS = [
  {
    id: 'french-key-in-english-mdsl',
    label: 'French keyword in English MDSL (calque)',
    json: JSON.stringify({ version: 5, title: 'Demo', scenes: [{ id: 's1', narrationMode: 'silent', durationSec: 4, calque: { type: 'scene-3d' } }] }),
    mdsl: `mde 5\ntitle "Demo"\ndirection { format 16:9, fps 30, voiceSource silent }\nscene s1 "Bonjour" 4s {\n  narrationMode silent\n  calque scene-3d { objet box {} }\n}\n`,
  },
  {
    id: 'unknown-3d-setting',
    label: 'Unknown 3D setting (foggy)',
    json: JSON.stringify({ version: 5, title: 'Demo', scenes: [{ id: 's1', narrationMode: 'silent', durationSec: 4, layers: [{ type: 'scene-3d', foggy: 0.5 }] }] }),
    mdsl: `mde 5\ntitle "Demo"\ndirection { format 16:9, fps 30, voiceSource silent }\nscene s1 "Intro" 4s {\n  narrationMode silent\n  layer scene-3d {\n    foggy 0.5\n  }\n}\n`,
  },
  {
    id: 'invalid-color-list',
    label: 'Invalid color list in background (color dark blue)',
    json: JSON.stringify({ version: 5, title: 'Demo', scenes: [{ id: 's1', narrationMode: 'silent', durationSec: 4, layers: [{ use: 'fond', props: { couleur: ['dark', 'blue'] } }] }] }),
    mdsl: `mde 5\ntitle "Demo"\ndirection { format 16:9, fps 30, voiceSource silent }\nscene s1 "Intro" 4s {\n  narrationMode silent\n  layer background {\n    color dark blue\n  }\n}\n`,
  },
  {
    id: 'wrong-unit',
    label: 'Wrong duration unit (4m)',
    json: JSON.stringify({ version: 5, title: 'Demo', scenes: [{ id: 's1', narrationMode: 'silent', durationSec: '4m' }] }),
    mdsl: `mde 5\ntitle "Demo"\ndirection { format 16:9, fps 30, voiceSource silent }\nscene s1 "Intro" 4m {\n  narrationMode silent\n}\n`,
  },
  {
    id: 'duplicate-key',
    label: 'Duplicate key (title)',
    json: JSON.stringify({ version: 5, title: 'Demo', scenes: [{ id: 's1', narrationMode: 'silent', durationSec: 4 }] }).replace('"title":"Demo"', '"title":"Demo","title":"Other"'),
    mdsl: `mde 5\ntitle "Demo"\ntitle "Other"\ndirection { format 16:9, fps 30, voiceSource silent }\nscene s1 "First" 4s {\n  narrationMode silent\n}\n`,
  },
  {
    id: 'broken-syntax',
    label: 'Broken syntax (unclosed block)',
    json: '{"version": 5, "title": "Demo", "scenes": [{"id": "s1", "durationSec": 4}',
    mdsl: `mde 5\ntitle "Demo"\ndirection { format 16:9, fps 30, voiceSource silent }\nscene s1 "Intro" 4s {\n  narrationMode silent\n  layer text { text "Hi"\n`,
  },
];

function findMdeLangBinary() {
  const idx = process.argv.indexOf('--mde-lang');
  if (idx >= 0 && process.argv[idx + 1]) {
    const custom = path.resolve(ROOT, process.argv[idx + 1]);
    if (fs.existsSync(custom)) return { path: custom, profile: custom.includes('release') ? 'release' : 'debug' };
  }
  if (process.env.MDE_LANG_BIN) {
    const envPath = path.resolve(ROOT, process.env.MDE_LANG_BIN);
    if (fs.existsSync(envPath)) return { path: envPath, profile: envPath.includes('debug') ? 'debug' : 'release' };
  }
  const exe = process.platform === 'win32' ? 'mde-lang.exe' : 'mde-lang';
  const release = path.join(ROOT, 'target', 'release', exe);
  const debug = path.join(ROOT, 'target', 'debug', exe);
  if (fs.existsSync(release) && fs.existsSync(debug)) {
    const useDebug = fs.statSync(debug).mtimeMs > fs.statSync(release).mtimeMs;
    return useDebug ? { path: debug, profile: 'debug' } : { path: release, profile: 'release' };
  }
  if (fs.existsSync(release)) return { path: release, profile: 'release' };
  if (fs.existsSync(debug)) return { path: debug, profile: 'debug' };
  throw new Error(`mde-lang binary not found in target/release or target/debug. Run: cargo build -p ms-mde-lang`);
}

function measureFile(relPath) {
  const abs = path.join(ROOT, relPath);
  const text = fs.readFileSync(abs, 'utf8');
  const bytes = Buffer.byteLength(text, 'utf8');
  const chars = text.length;
  const lines = text.length === 0 ? 0 : text.split(/\r?\n/).length - (text.endsWith('\n') ? 1 : 0);
  return {
    path: relPath,
    bytes,
    chars,
    lines,
    estimatedTokens: Math.ceil(chars / 4),
    tokensStatus: 'estimated',
    sizeStatus: 'measured',
    text,
  };
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 0 ? (sorted[mid - 1] + sorted[mid]) / 2 : sorted[mid];
}

function roundMs(ms) {
  return Number(ms.toFixed(3));
}

function benchJsonParse(text, runs) {
  // Warm-up
  JSON.parse(text);
  const samples = [];
  for (let i = 0; i < runs; i++) {
    const t0 = performance.now();
    JSON.parse(text);
    samples.push(performance.now() - t0);
  }
  return {
    runs,
    medianMs: roundMs(median(samples)),
    minMs: roundMs(Math.min(...samples)),
    maxMs: roundMs(Math.max(...samples)),
    status: 'measured',
    note: 'In-process JSON.parse()',
  };
}

function benchMdeCompile(bin, relMdsl, tmpDir, runs) {
  const abs = path.join(ROOT, relMdsl);
  const outFile = path.join(tmpDir, `${path.basename(relMdsl)}.out.json`);
  // Warm-up
  execFileSync(bin.path, ['compile', abs, '-o', outFile], { stdio: 'pipe' });
  const samples = [];
  for (let i = 0; i < runs; i++) {
    const t0 = performance.now();
    execFileSync(bin.path, ['compile', abs, '-o', outFile], { stdio: 'pipe' });
    samples.push(performance.now() - t0);
  }
  return {
    runs,
    medianMs: roundMs(median(samples)),
    minMs: roundMs(Math.min(...samples)),
    maxMs: roundMs(Math.max(...samples)),
    profile: bin.profile,
    status: 'measured',
    note: `Subprocess spawn + mde-lang (${bin.profile}) compile to file`,
  };
}

function runErrorCorpus(bin, tmpDir) {
  const results = [];
  for (const item of ERROR_CORPUS) {
    // 1. JSON.parse check
    let jsonCaught = false;
    let jsonDetail = 'Accepted by JSON.parse (no error)';
    try {
      JSON.parse(item.json);
    } catch (err) {
      jsonCaught = true;
      jsonDetail = err instanceof Error ? err.message : String(err);
    }

    // 2. mde-lang check --json
    const mdslFile = path.join(tmpDir, `${item.id}.mdsl`);
    fs.writeFileSync(mdslFile, item.mdsl, 'utf8');
    const proc = spawnSync(bin.path, ['check', mdslFile, '--json'], { encoding: 'utf8' });
    let diagnostics = [];
    const rawOut = (proc.stdout || '').trim();
    if (rawOut) {
      try {
        const parsed = JSON.parse(rawOut);
        if (Array.isArray(parsed)) diagnostics = parsed;
      } catch {
        // Fallback if output isn't JSON
      }
    }
    const errors = diagnostics.filter((d) => d.severity === 'error');
    const warnings = diagnostics.filter((d) => d.severity === 'warning');
    const mdslCaught = proc.status !== 0 || errors.length > 0 || warnings.length > 0;
    const primary = errors[0] ?? warnings[0] ?? diagnostics[0] ?? null;

    results.push({
      id: item.id,
      label: item.label,
      jsonParse: {
        caught: jsonCaught,
        detail: jsonDetail,
      },
      mdslCheck: {
        caught: mdslCaught,
        exitCode: proc.status,
        errorCount: errors.length,
        warningCount: warnings.length,
        severity: primary?.severity ?? null,
        code: primary?.code ?? null,
        message: primary?.message ?? ((proc.stderr || rawOut || '').trim() || null),
      },
    });
  }

  return {
    totalCases: results.length,
    jsonParseCaught: results.filter((r) => r.jsonParse.caught).length,
    mdslCheckCaught: results.filter((r) => r.mdslCheck.caught).length,
    mdslErrorsOnlyCaught: results.filter((r) => r.mdslCheck.errorCount > 0 || r.mdslCheck.exitCode !== 0).length,
    status: 'measured',
    cases: results,
  };
}

function loadVersion() {
  const pkg = JSON.parse(fs.readFileSync(path.join(ROOT, 'package.json'), 'utf8'));
  return pkg.version || '0.7.4';
}

function loadBaselineB02() {
  const b02Path = path.join(HERE, 'baseline', 'B02', 'mesures.json');
  const b02 = JSON.parse(fs.readFileSync(b02Path, 'utf8'));
  return {
    status: 'measured',
    source: 'benchmarks/baseline/B02/mesures.json',
    date: b02.date,
    version: b02.version,
    modele: b02.modele,
    machine: b02.machine,
    intervention: b02.intervention,
    mesures: b02.mesures,
  };
}

export function runBenchmark({ runs = 10 } = {}) {
  const bin = findMdeLangBinary();
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'ms-json-vs-mdsl-'));
  try {
    const pairs = PAIRS.map((p) => {
      const jsonFile = measureFile(p.json);
      const mdslFile = measureFile(p.mdsl);
      const jsonParse = benchJsonParse(jsonFile.text, runs);
      const mdslCompile = benchMdeCompile(bin, p.mdsl, tmpDir, runs);
      const sizeReductionPct = Number((((jsonFile.bytes - mdslFile.bytes) / jsonFile.bytes) * 100).toFixed(1));
      const tokenReductionPct = Number((((jsonFile.estimatedTokens - mdslFile.estimatedTokens) / jsonFile.estimatedTokens) * 100).toFixed(1));
      return {
        id: p.id,
        label: p.label,
        json: {
          path: jsonFile.path,
          bytes: jsonFile.bytes,
          chars: jsonFile.chars,
          lines: jsonFile.lines,
          estimatedTokens: jsonFile.estimatedTokens,
          tokensStatus: jsonFile.tokensStatus,
          sizeStatus: jsonFile.sizeStatus,
          parseTime: jsonParse,
        },
        mdsl: {
          path: mdslFile.path,
          bytes: mdslFile.bytes,
          chars: mdslFile.chars,
          lines: mdslFile.lines,
          estimatedTokens: mdslFile.estimatedTokens,
          tokensStatus: mdslFile.tokensStatus,
          sizeStatus: mdslFile.sizeStatus,
          compileTime: mdslCompile,
        },
        comparison: {
          byteReductionPct: sizeReductionPct,
          estimatedTokenReductionPct: tokenReductionPct,
          ratioJsonOverMdsl: Number((jsonFile.bytes / mdslFile.bytes).toFixed(2)),
        },
      };
    });

    const errors = runErrorCorpus(bin, tmpDir);
    const baseline = loadBaselineB02();

    return {
      schemaVersion: 1,
      date: '2026-12-30',
      version: loadVersion(),
      environment: {
        platform: process.platform,
        arch: process.arch,
        node: process.version,
        mdeLangProfile: bin.profile,
      },
      pairs,
      preRenderErrors: errors,
      aiSession: {
        jsonBaseline: baseline,
        mdslLiveSession: {
          status: 'not_run',
          note: 'prepared in .github/workflows/benchmark.yml (not run)',
        },
      },
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

function printSummary(res) {
  console.log(`JSON vs .mdsl benchmark (date: ${res.date}, version: ${res.version}, mde-lang: ${res.environment.mdeLangProfile})`);
  for (const p of res.pairs) {
    console.log(`\n[${p.id}] ${p.label}`);
    console.log(`  film.json : ${p.json.bytes} B | ${p.json.lines} lines | ~${p.json.estimatedTokens} tokens (estimated) | JSON.parse median ${p.json.parseTime.medianMs} ms`);
    console.log(`  film.mdsl : ${p.mdsl.bytes} B | ${p.mdsl.lines} lines | ~${p.mdsl.estimatedTokens} tokens (estimated) | compile median ${p.mdsl.compileTime.medianMs} ms`);
    console.log(`  delta     : -${p.comparison.byteReductionPct}% bytes (${p.comparison.ratioJsonOverMdsl}x smaller)`);
  }
  console.log(`\nPre-render errors (${res.preRenderErrors.totalCases} cases):`);
  console.log(`  JSON.parse     : ${res.preRenderErrors.jsonParseCaught}/${res.preRenderErrors.totalCases} caught`);
  console.log(`  mde-lang check : ${res.preRenderErrors.mdslCheckCaught}/${res.preRenderErrors.totalCases} caught (${res.preRenderErrors.mdslErrorsOnlyCaught} errors, ${res.preRenderErrors.mdslCheckCaught - res.preRenderErrors.mdslErrorsOnlyCaught} warnings)`);
  for (const c of res.preRenderErrors.cases) {
    console.log(`  - ${c.id}: JSON=${c.jsonParse.caught ? 'caught' : 'MISSED'} | MDSL=${c.mdslCheck.caught ? `caught [${c.mdslCheck.severity}] (${c.mdslCheck.code})` : 'MISSED'}`);
  }
  console.log(`\nAI session:`);
  console.log(`  film.json (B02 ${res.aiSession.jsonBaseline.date}): ${res.aiSession.jsonBaseline.mesures.minutes} min, ${res.aiSession.jsonBaseline.mesures.appels_outils} tool calls, ${res.aiSession.jsonBaseline.mesures.cache_lu} cache-read tokens (measured)`);
  console.log(`  film.mdsl (live session): ${res.aiSession.mdslLiveSession.note}`);
}

async function main(argv) {
  const opt = (name) => {
    const i = argv.indexOf(`--${name}`);
    return i >= 0 ? argv[i + 1] : undefined;
  };
  const runs = opt('runs') ? Number(opt('runs')) : 10;
  const out = opt('out');
  const results = runBenchmark({ runs });
  if (out) {
    fs.mkdirSync(path.dirname(path.resolve(out)), { recursive: true });
    fs.writeFileSync(path.resolve(out), `${JSON.stringify(results, null, 2)}\n`, 'utf8');
  }
  printSummary(results);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await main(process.argv.slice(2));
}
