import assert from 'node:assert/strict';
import test from 'node:test';
import { median, verdict } from './bench-3d.mjs';

test('a faster side wins only with the same picture', () => {
  assert.equal(verdict({ a: 400, b: 100, alike: 0.99 }), 'gagné');
  assert.equal(verdict({ a: 400, b: 100, alike: 0.8 }), 'à regarder');
  assert.equal(verdict({ a: 400, b: 395, alike: 0.99 }), 'égal');
  assert.equal(verdict({ a: 100, b: 130, alike: 1 }), 'refusé');
  assert.equal(verdict({ a: 400, b: 1, alike: 1, empty: true }), 'refusé');
});
test('the median ignores a lonely slow picture', () => {
  assert.equal(median([10, 11, 900]), 11);
  assert.equal(median([10, 12]), 11);
});
