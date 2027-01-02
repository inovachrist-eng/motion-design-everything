// node --test benchmarks/comparer.test.mjs
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { chiffres, comparer, fin, markdown } from './comparer.mjs';
import { importTranscript, open } from './mesure.mjs';

const line = (o) => JSON.stringify(o);
const said = (id, s, read, output, content = []) => line({ type: 'assistant', timestamp: `2026-12-30T10:0${s}:00.000Z`, message: { id, model: 'claude-opus-5-6', usage: { input_tokens: 3, cache_creation_input_tokens: 100, cache_read_input_tokens: read, output_tokens: output }, content } });
const result = (id, s, error) => line({ type: 'user', timestamp: `2026-12-30T10:0${s}:30.000Z`, message: { content: [{ type: 'tool_result', tool_use_id: id, content: 'x', is_error: error }] } });
const use = (id, name) => ({ type: 'tool_use', id, name, input: {} });
const transcript = [
  said('a', 0, 1000, 10, [use('t1', 'mcp__motion-studio__project_write')]), result('t1', 0, true),
  said('b', 1, 2000, 20, [use('t2', 'mcp__motion-studio__project_write')]), result('t2', 1, false),
  said('c', 2, 3000, 30, [use('t3', 'mcp__motion-studio__project_preview')]), result('t3', 2, false),
  said('d', 3, 4000, 40),
].join('\n');

test('a run is read from the base: writes refused by the language and previews are counted apart', () => {
  const db = open(':memory:');
  db.prepare("INSERT INTO essais (id, phase, scenario, version, prompt_sha) VALUES ('e', 'froid', 'B02', 'v0.7.0', 's')").run();
  importTranscript(db, 'e', transcript);
  db.prepare("INSERT INTO mesures VALUES ('e', 'video_mo', 12.5, 'Mo', 'mesure', 'ffprobe')").run();
  const c = chiffres(db, 'e');
  assert.deepEqual([c.minutes, c.cache_lu, c.sortie, c.contexte_depart, c.appels_outils, c.appels_rates, c.ecritures_film, c.ecritures_refusees, c.apercus, c.video_mo], [3, 10000, 100, 1103, 3, 1, 2, 1, 1, 12.5]);
});

test('under 20 % is not a gain, and a value of another computer is never judged', () => {
  const l = Object.fromEntries(comparer({ cache_lu: 100, sortie: 100, ram_pic_mo: 100, entree: null }, { cache_lu: 85, sortie: 50, ram_pic_mo: 10, entree: 7 }).map((x) => [x.cle, x]));
  assert.equal(l.cache_lu.verdict, 'moins de 20 % : pas un gain');
  assert.equal(l.sortie.verdict, 'baisse de plus de 20 %');
  assert.equal(l.ram_pic_mo.verdict, 'autre machine : pas comparable');
  assert.equal(l.entree.verdict, 'pas mesuré le 28 décembre');
  const md = markdown({ date: '2026-12-28', version: 'c76963b', modele: 'm', machine: 'PC', facturation: 'abonnement', intervention: '' }, {}, { cout_usd: 4.2, tours: 30 }, Object.values(l), 'A-B02');
  assert.match(md, /\| Tokens produits \| 100 \| 50 \| -50 % \| baisse de plus de 20 % \|/);
  assert.match(md, /coût calculé 4\.20 \$/);
});

test('the last line of Claude Code gives its cost and turns', () => {
  const f = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'comparer ')), 's.jsonl');
  fs.writeFileSync(f, `${line({ type: 'system' })}\n${line({ type: 'result', subtype: 'success', total_cost_usd: 3.5, num_turns: 41, duration_ms: 1_500_000 })}\n`);
  assert.deepEqual(fin(f), { cout_usd: 3.5, tours: 41, minutes_claude: 25, fin: 'success' });
  assert.deepEqual(fin(path.join(os.tmpdir(), 'absent.jsonl')), {});
});
