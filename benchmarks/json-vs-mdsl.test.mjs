// node --test benchmarks/json-vs-mdsl.test.mjs
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { runBenchmark } from './json-vs-mdsl.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const RESULTS_PATH = path.join(HERE, 'results-json-vs-mdsl.json');

function assertValidSchema(res) {
  assert.equal(res.schemaVersion, 1);
  assert.match(res.date, /^\d{4}-\d{2}-\d{2}$/);
  assert.ok(typeof res.version === 'string' && res.version.length > 0);
  assert.ok(Array.isArray(res.pairs) && res.pairs.length >= 2);

  for (const pair of res.pairs) {
    assert.ok(pair.id && pair.label);
    assert.equal(pair.json.sizeStatus, 'measured');
    assert.equal(pair.json.tokensStatus, 'estimated');
    assert.equal(pair.json.parseTime.status, 'measured');
    assert.ok(pair.json.bytes > 0 && pair.json.chars > 0 && pair.json.lines > 0);
    assert.equal(pair.json.estimatedTokens, Math.ceil(pair.json.chars / 4));

    assert.equal(pair.mdsl.sizeStatus, 'measured');
    assert.equal(pair.mdsl.tokensStatus, 'estimated');
    assert.equal(pair.mdsl.compileTime.status, 'measured');
    assert.ok(pair.mdsl.bytes > 0 && pair.mdsl.chars > 0 && pair.mdsl.lines > 0);
    assert.equal(pair.mdsl.estimatedTokens, Math.ceil(pair.mdsl.chars / 4));
  }

  assert.equal(res.preRenderErrors.status, 'measured');
  assert.equal(res.preRenderErrors.totalCases, 6);
  assert.ok(res.preRenderErrors.mdslCheckCaught > 0);
  assert.ok(res.preRenderErrors.mdslCheckCaught > res.preRenderErrors.jsonParseCaught);

  assert.equal(res.aiSession.jsonBaseline.status, 'measured');
  assert.equal(res.aiSession.jsonBaseline.date, '2026-12-28');
  assert.equal(res.aiSession.mdslLiveSession.status, 'not_run');
  assert.match(res.aiSession.mdslLiveSession.note, /benchmark\.yml/);
}

test('saved results-json-vs-mdsl.json follows schema and explicit status labels', () => {
  assert.ok(fs.existsSync(RESULTS_PATH), 'benchmarks/results-json-vs-mdsl.json must exist');
  const data = JSON.parse(fs.readFileSync(RESULTS_PATH, 'utf8'));
  assertValidSchema(data);
  assert.equal(data.date, '2026-12-30');
  assert.equal(data.version, '0.7.4');
});

test('runBenchmark executes cleanly with real repository data', () => {
  const res = runBenchmark({ runs: 3 });
  assertValidSchema(res);
  const caret = res.pairs.find((p) => p.id === 'caret');
  assert.ok(caret, 'caret pair present');
  assert.ok(caret.mdsl.bytes < caret.json.bytes, 'caret mdsl is smaller than json');
  const nexora = res.pairs.find((p) => p.id === 'nexora');
  assert.ok(nexora, 'nexora pair present');
  assert.ok(nexora.mdsl.bytes < nexora.json.bytes, 'nexora mdsl is smaller than json');
});
