import assert from 'node:assert/strict';
import { test } from 'node:test';
import { median, turns, without } from './bench-rendu.mjs';

test('the cases take turns, and the middle value is kept', () => {
  assert.deepEqual(turns(3, 3), [0, 1, 2, 2, 1, 0, 0, 1, 2]);
  assert.equal(median([9, 1, 3]), 3);
  assert.equal(median([4, 2]), 3);
});

test('a layer is taken away only where it is asked', () => {
  const film = { scenes: [{ id: 'a', layers: [{ use: 'scene-hdr' }, { use: 'finition' }] }, { id: 'b', layers: [{ use: './b.tsx' }, { use: 'finition' }] }] };
  const uses = (f) => f.scenes.map((s) => s.layers.map((l) => l.use));
  assert.deepEqual(uses(without(film, { calque: 'finition', moteur: true })), [['scene-hdr'], ['./b.tsx', 'finition']]);
  assert.deepEqual(uses(without(film, { calque: 'finition' })), [['scene-hdr'], ['./b.tsx']]);
  assert.equal(film.scenes[0].layers.length, 2);
});
