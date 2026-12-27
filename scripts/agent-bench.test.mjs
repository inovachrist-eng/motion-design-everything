// node --test scripts/agent-bench.test.mjs
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { projectChecks, promptOf, summary } from './agent-bench.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (f) => JSON.parse(fs.readFileSync(path.join(root, f), 'utf8'));
const suite = read('benchmarks/agent-benchmark.json');
const task = (id) => suite.tasks.find((t) => t.id === id);

test('every task has a brief, criteria and its input files', () => {
  assert.equal(suite.tasks.length, 10);
  for (const t of suite.tasks) {
    assert.ok(t.brief && t.successCriteria.length && suite.levels[t.level], t.id);
    for (const f of t.inputs) assert.ok(fs.existsSync(path.join(root, 'benchmarks/inputs', t.id, f)), `${t.id}/${f}`);
  }
});

test('the prompt never names the version', () => {
  for (const t of suite.tasks) assert.ok(!/undefined|\bv\d+\b/.test(promptOf(t, path.join(root, 'tmp/bench/x', t.id))), t.id);
});

test('bench-09 accepts the asked change only', () => {
  const before = read('benchmarks/inputs/bench-09/projet.json');
  const { checks } = task('bench-09');
  const good = structuredClone(before);
  good.scenes.find((s) => s.id === checks.onlyChange.sceneId).title = checks.onlyChange.value;
  assert.deepEqual(projectChecks(checks, before, good), { demandedValue: true, nothingElseChanged: true });
  good.scenes[0].title += ' !';
  assert.equal(projectChecks(checks, before, good).nothingElseChanged, false);
  assert.equal(projectChecks(checks, before, before).demandedValue, false);
});

test('bench-10 accepts a new layout, refuses other words or other scenes', () => {
  const before = read('benchmarks/inputs/bench-10/projet.json');
  const { checks } = task('bench-10');
  const fixed = structuredClone(before);
  fixed.scenes[1].customHtml = fixed.scenes[1].customHtml.replace('left:-260px', 'left:160px').replace('white-space:nowrap', 'width:1500px');
  assert.deepEqual(projectChecks(checks, before, fixed), { otherScenesKept: true, wordsKept: true });
  fixed.scenes[1].customHtml = fixed.scenes[1].customHtml.replace('garanti', '');
  fixed.scenes[0].title = 'Autre';
  assert.deepEqual(projectChecks(checks, before, fixed), { otherScenesKept: false, wordsKept: false });
});

test('a missing measure stays null and never counts as zero', () => {
  const s = summary({ a: { success: true, tokensUsed: null, mcpCalls: 2 }, b: { success: false, tokensUsed: null, mcpCalls: 4 } });
  assert.equal(s.tokensUsed, null);
  assert.equal(s.mcpCalls, 3);
  assert.equal(s.successRate, 0.5);
});

test('a vague task gives the same prompt with and without the skill, except for the skill', () => {
  const vague = read('benchmarks/vague-benchmark.json');
  assert.ok(vague.tasks.length >= 5);
  for (const v of vague.tasks) {
    for (const f of v.inputs) assert.ok(fs.existsSync(path.join(root, 'benchmarks/inputs', v.id, f)), `${v.id}/${f}`);
    const dir = path.join(root, 'tmp/bench/x', v.id);
    const [bare, full] = [true, false].map((withoutSkill) => promptOf(v, dir, { withoutSkill }).split('\n'));
    assert.equal(bare.length, full.length);
    assert.deepEqual(bare.map((l, i) => (l === full[i] ? null : i)).filter((i) => i !== null), [1]);
  }
});

test('with a built program, the agent is told nothing of this repository', () => {
  const task = JSON.parse(fs.readFileSync(new URL('../benchmarks/precis-benchmark.json', import.meta.url), 'utf8')).tasks[0];
  const dir = path.join(os.tmpdir(), 'essais', 'v', task.id);
  const text = promptOf(task, dir, { mcpOnly: true, built: '/un/paquet' });
  assert.ok(text.includes(`node "${dir.replaceAll('\\', '/')}/pont.mjs"`));
  assert.ok(!/agent-bench|SKILL\.md|un\/paquet/.test(text));
  assert.ok(!text.includes(path.resolve(import.meta.dirname, '..').replaceAll('\\', '/')));
});
