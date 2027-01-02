#!/usr/bin/env node
/**
 * Writes what the TypeScript checker (`validateMdeStrict`) finds in each film, so the Rust port can
 * be compared with it: `crates/ms-mde-lang/tests/artistique.rs` reads the file written here.
 *
 * Films: the test films in `crates/ms-mde-lang/tests/artistique/films/`, and the films of the repository.
 * Run again whenever validate.ts or one of these films changes:
 *   node --experimental-strip-types scripts/artistique-attendus.mjs
 * With --check, it only says whether the file is still up to date (for CI).
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { validateMdeStrict } from '../packages/artistique/src/validate.ts';
import { loadFilmSpec } from '../packages/mde-native/src/index.ts';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const out = path.join(root, 'crates/ms-mde-lang/tests/artistique/attendus.json');
const DIRS = [
  'crates/ms-mde-lang/tests/artistique/films',
  'examples',
  '.agents/skills/mde/exemples',
  'benchmarks/inputs',
  'benchmarks/analysis',
];
// Only the TypeScript checks these, for now: see docs/fr/architecture/artistique-rust.md.
const NOT_YET = new Set(['COMPONENT_SETTING', 'CONTRAST_FAIL']);

function films(dir, acc) {
  if (!fs.existsSync(dir)) return acc;
  for (const e of fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) {
      if (e.name !== 'node_modules' && e.name !== 'target') films(p, acc);
    } else if ((e.name.endsWith('.mdsl') && !e.name.endsWith('.promises.mdsl')) || (path.relative(root, dir).startsWith('benchmark') && (e.name === 'film.json' || e.name === 'projet.json' || e.name.endsWith('.mde.json')))) acc.push(p);
  }
  return acc;
}

const needsV6 = (s) =>
  s.$schema === 'mde/v6' || Boolean(s.macros) || (s.scenes || []).some((x) => x.content !== undefined || Boolean(x.triggers?.length));
const hasPages = (s) =>
  (s.scenes || []).some((x) => x.customHtmlRef !== undefined || Array.isArray(x.layers) || typeof x.use === 'string');

const result = [];
for (const file of DIRS.flatMap((d) => films(path.join(root, d), []))) {
  const spec = loadFilmSpec(file, root);
  if (!Array.isArray(spec.scenes) || (spec.$schema && spec.$schema !== 'mde/v5') || needsV6(spec)) continue;
  const report = validateMdeStrict(structuredClone(spec), { baseDir: path.dirname(file) });
  const pages = hasPages(spec);
  const issues = report.issues
    .filter((i) => !NOT_YET.has(i.code) && !(pages && i.code === 'ORPHAN_IMPORT'))
    .map((i) => [i.code, i.sceneId ?? '', i.severity === 'warn' ? 'warning' : 'error']);
  result.push({ file: path.relative(root, file).split(path.sep).join('/'), pages, issues });
}

const text = `${JSON.stringify({ films: result }, null, 1)}\n`;
if (process.argv.includes('--check')) {
  const same = fs.existsSync(out) && fs.readFileSync(out, 'utf8').replace(/\r\n/g, '\n') === text;
  console.log(same ? `attendus.json à jour (${result.length} films).` : 'attendus.json n\'est plus à jour : relance ce script.');
  process.exit(same ? 0 : 1);
}
fs.writeFileSync(out, text);
console.log(`${result.length} films, ${result.reduce((n, f) => n + f.issues.length, 0)} problèmes → ${path.relative(root, out)}`);
