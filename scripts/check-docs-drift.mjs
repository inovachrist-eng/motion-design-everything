#!/usr/bin/env node
import { execSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const docMapPath = path.resolve('docs/doc-map.json');
const docMap = JSON.parse(fs.readFileSync(docMapPath, 'utf8'));
const ignoreRegexes = (docMap.ignorePatterns || []).map((p) => new RegExp(p));

/**
 * Evaluates whether a set of changed files (with line counts) requires a doc/README update.
 * Returns { ok: boolean, missingDocs: string[], triggeredRules: string[], totalSignificantLines: number }.
 */
export function evaluateDocsDrift(changedEntries, config = docMap) {
  const changedPaths = new Set(changedEntries.map((e) => e.file));
  const missingDocs = new Set();
  const triggeredRules = [];
  let totalSignificantLines = 0;

  for (const mapping of config.mappings) {
    const matching = changedEntries.filter(
      (e) =>
        mapping.codePrefixes.some((prefix) => e.file.startsWith(prefix)) &&
        !ignoreRegexes.some((rx) => rx.test(e.file)),
    );
    if (matching.length === 0) continue;

    const linesChanged = matching.reduce((sum, e) => sum + e.added + e.deleted, 0);
    totalSignificantLines += linesChanged;

    const requiresDoc =
      mapping.severity === 'mandatory' || linesChanged >= (config.largeDiffLineThreshold || 150);

    if (!requiresDoc) continue;

    const anyDocUpdated = mapping.docs.some((docPath) => changedPaths.has(docPath));
    if (!anyDocUpdated) {
      triggeredRules.push(`${mapping.name} (${linesChanged} lines changed)`);
      for (const d of mapping.docs) missingDocs.add(d);
    }
  }

  return {
    ok: triggeredRules.length === 0,
    triggeredRules,
    missingDocs: [...missingDocs],
    totalSignificantLines,
  };
}

function runSelfTest() {
  const passPureCss = evaluateDocsDrift([
    { file: 'apps/dashboard/src/index.css', added: 400, deleted: 10 },
  ]);
  if (!passPureCss.ok) throw new Error('Self-test failed: pure CSS should return true');

  const failMandatory = evaluateDocsDrift([
    { file: 'crates/ms-api/src/lib.rs', added: 5, deleted: 1 },
  ]);
  if (failMandatory.ok) throw new Error('Self-test failed: API change without docs should return false');

  const passWithDoc = evaluateDocsDrift([
    { file: 'crates/ms-api/src/lib.rs', added: 5, deleted: 1 },
    { file: 'README.md', added: 3, deleted: 0 },
  ]);
  if (!passWithDoc.ok) throw new Error('Self-test failed: API change WITH README should return true');

  console.log('docs-drift self-test passed (true/false/true).');
}

function getDiffEntries(base, head) {
  const raw = execSync(`git diff --numstat ${base} ${head}`, { encoding: 'utf8' });
  return raw
    .split(/\r?\n/)
    .filter(Boolean)
    .map((line) => {
      const [addedStr, deletedStr, ...fileParts] = line.split('\t');
      const file = fileParts.join('\t').replace(/\\/g, '/');
      return {
        file,
        added: Number.parseInt(addedStr, 10) || 0,
        deleted: Number.parseInt(deletedStr, 10) || 0,
      };
    });
}

function main() {
  const args = process.argv.slice(2);
  if (args.includes('--self-test')) {
    runSelfTest();
    return;
  }

  const baseIdx = args.indexOf('--base');
  const headIdx = args.indexOf('--head');
  const base = baseIdx >= 0 ? args[baseIdx + 1] : 'HEAD~1';
  const head = headIdx >= 0 ? args[headIdx + 1] : 'HEAD';

  let entries = [];
  try {
    entries = getDiffEntries(base, head);
  } catch {
    console.log('docs_ok=true (no parent commit to diff against)');
    writeGithubOutput(true);
    return;
  }

  const result = evaluateDocsDrift(entries);
  writeGithubOutput(result.ok);

  if (result.ok) {
    console.log(
      `docs_ok=true — Documentation is in sync (${entries.length} files inspected, ${result.totalSignificantLines} significant lines).`,
    );
    process.exit(0);
  } else {
    console.error('docs_ok=false — Documentation drift detected!');
    console.error('Triggered areas:');
    for (const rule of result.triggeredRules) {
      console.error(`  - ${rule}`);
    }
    console.error('Please update at least one of the mapped documentation files:');
    for (const doc of result.missingDocs) {
      console.error(`  - ${doc}`);
    }
    process.exit(1);
  }
}

function writeGithubOutput(ok) {
  const outFile = process.env.GITHUB_OUTPUT;
  if (outFile) {
    fs.appendFileSync(outFile, `docs_ok=${ok ? 'true' : 'false'}\n`);
  }
}

main();
