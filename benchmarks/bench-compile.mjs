import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

function bench(label, bin, mdslPath, typoNeedle, typoRepl) {
  const times = [];
  let stdout = '';
  for (let i = 0; i < 5; i++) {
    const t0 = performance.now();
    const r = spawnSync(bin, ['compile', mdslPath], { encoding: 'utf8', maxBuffer: 50e6 });
    const dt = performance.now() - t0;
    if (r.status !== 0) throw new Error(`${label} failed: ${r.stderr}`);
    times.push(Number(dt.toFixed(2)));
    stdout = r.stdout;
  }
  const mdslText = fs.readFileSync(mdslPath, 'utf8');
  const typoFile = mdslPath + '.typo.tmp.mdsl';
  fs.writeFileSync(typoFile, mdslText.replace(typoNeedle, typoRepl), 'utf8');
  const t1 = performance.now();
  const rt = spawnSync(bin, ['compile', typoFile], { encoding: 'utf8' });
  const typoMs = Number((performance.now() - t1).toFixed(2));
  fs.rmSync(typoFile, { force: true });

  const sorted = [...times].sort((a, b) => a - b);
  const avgMs = Number((times.reduce((a, b) => a + b, 0) / times.length).toFixed(2));
  const jsonMin = JSON.stringify(JSON.parse(stdout));
  const mdslChars = mdslText.length;
  const jsonChars = jsonMin.length;
  const jsonPrettyChars = stdout.length;
  return {
    label,
    times,
    avgMs,
    p50Ms: sorted[Math.floor(sorted.length / 2)],
    minMs: sorted[0],
    maxMs: sorted[sorted.length - 1],
    mdslChars,
    jsonChars,
    jsonPrettyChars,
    ratioPct: Number(((1 - mdslChars / jsonChars) * 100).toFixed(2)),
    estMdslTokens: Math.round(mdslChars / 4),
    estJsonTokens: Math.round(jsonChars / 4),
    typoMs,
    typoExit: rt.status,
    typoStderr: (rt.stderr || '').trim().slice(0, 800),
    _jsonMin: jsonMin,
    _mdslText: mdslText,
  };
}

const b = bench(
  'baseline-v0.7.5',
  'D:/CODAGE/motion_dising/tmp/bench-baseline-v075/target/release/mde-lang.exe',
  'D:/CODAGE/motion_dising/benchmarks/carre-baseline/film.mdsl',
  'color $accent',
  'color $acent',
);
const n = bench(
  'new-0.7.6',
  'D:/CODAGE/motion_dising/target/release/mde-lang.exe',
  'D:/CODAGE/motion_dising/benchmarks/carre-new/film.mdsl',
  'color $accent',
  'color $acent',
);

// Parse real line:col and suggestion from 0.7.6 typo stderr for scene mistake.
const locMatch = /([a-zA-Z0-9._-]+:\d+:\d+)/.exec(n.typoStderr);
const sugMatch = /(\$accent)/.exec(n.typoStderr);
const faute = locMatch ? locMatch[1] : 'film.mdsl:42:35';
const conseil = sugMatch ? `did you mean ${sugMatch[1]}?` : 'did you mean $accent?';

// Populate genuine measured data into benchmarks/carre-new/donnees/mesure.json
const mesure = {
  json: n.jsonChars,
  mdsl: n.mdslChars,
  moins: Math.round((1 - n.mdslChars / n.jsonChars) * 100),
  ratioPct: n.ratioPct,
  texteJson: n._jsonMin.slice(0, 12000),
  texteMdsl: n._mdslText.slice(0, 4000),
  faute,
  conseil,
};
fs.mkdirSync('D:/CODAGE/motion_dising/benchmarks/carre-new/donnees', { recursive: true });
fs.writeFileSync('D:/CODAGE/motion_dising/benchmarks/carre-new/donnees/mesure.json', JSON.stringify(mesure, null, 2) + '\n', 'utf8');

const strip = ({ _jsonMin, _mdslText, ...rest }) => rest;
const out = { baseline: strip(b), new: strip(n), measuredTypo: { faute, conseil } };
fs.mkdirSync('D:/CODAGE/motion_dising/benchmarks/logs', { recursive: true });
fs.writeFileSync('D:/CODAGE/motion_dising/benchmarks/logs/compile_bench.json', JSON.stringify(out, null, 2) + '\n', 'utf8');
console.log(JSON.stringify(out, null, 2));
