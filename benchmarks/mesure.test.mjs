// node --test benchmarks/mesure.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { importTranscript, open, readTranscript, report } from './mesure.mjs';

const line = (o) => JSON.stringify(o);
const usage = (output, read = 100) => ({ input_tokens: 2, cache_creation_input_tokens: 10, cache_read_input_tokens: read, output_tokens: output });
const said = (id, s, u, content = []) => line({ type: 'assistant', timestamp: `2026-12-28T10:00:${s}.000Z`, message: { id, model: 'm', usage: u, content } });
const transcript = [
  // One response in two lines: counted once, with its last count.
  said('a', '00', usage(1), [{ type: 'tool_use', id: 't1', name: 'Read', input: { file_path: 'x.md', secret: 'non' } }]),
  said('a', '01', usage(50)),
  line({ type: 'user', timestamp: '2026-12-28T10:00:04.000Z', message: { content: [{ type: 'tool_result', tool_use_id: 't1', content: [{ type: 'text', text: 'abc' }, { type: 'image', source: { data: 'x'.repeat(9000) } }], is_error: true }] } }),
  line({ type: 'system', subtype: 'compact_boundary', timestamp: '2026-12-28T10:00:05.000Z', compactMetadata: { preTokens: 900, postTokens: 100 } }),
  'une ligne abîmée',
  // A copy without a date must not count.
  line({ type: 'api-request', message: { id: 'c', usage: usage(999), content: [{ type: 'tool_use', id: 't9', name: 'Read', input: {} }] } }),
  said('b', '30', usage(7, 300)),
].join('\n');

test('real tokens are counted once and importing again changes nothing', () => {
  const db = open(':memory:');
  db.prepare("INSERT INTO essais (id, phase, scenario, version, prompt_sha) VALUES ('e', 'froid', 'B01', 'v', 's')").run();
  importTranscript(db, 'e', transcript); importTranscript(db, 'e', transcript);
  const r = report(db, 'e');
  assert.deepEqual([r.tokens.reponses, r.tokens.entree, r.tokens.cache_ecrit, r.tokens.cache_lu, r.tokens.sortie, r.tokens.pic_contexte], [2, 4, 20, 400, 57, 312]);
  assert.deepEqual([r.compactions, r.minutes, r.outils[0].outil, r.outils[0].erreurs, r.outils[0].secondes, r.outils[0].caracteres, r.outils[0].images], [1, 0.5, 'Read', 1, 4, 3, 1]);
});

test('what comes after a person stepped in is left out', () => {
  const t = readTranscript(transcript, Date.parse('2026-12-28T10:00:10.000Z'));
  assert.deepEqual([t.tokens.size, t.calls.size, t.last], [1, 1, '2026-12-28T10:00:05.000Z']);
});

test('an unknown run or an empty file is refused and leaves nothing', () => {
  const db = open(':memory:');
  assert.throws(() => importTranscript(db, 'absent', transcript));
  assert.throws(() => importTranscript(db, 'absent', ''), /Aucun compte/);
  assert.equal(db.prepare('SELECT count(*) n FROM tokens').get().n, 0);
});
