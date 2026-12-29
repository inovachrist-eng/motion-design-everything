import assert from 'node:assert/strict';
import { test } from 'node:test';
import { nextScene, renameWhenFree } from './render-artistique.mjs';

const held = (code) => Object.assign(new Error(code), { code });

test('a file held for a moment does not stop a render', () => {
  let tries = 0;
  renameWhenFree('a', 'b', 5000, () => { tries += 1; if (tries < 3) throw held('EBUSY'); });
  assert.equal(tries, 3);
});

test('a file held for good, or a missing one, is still a failure', () => {
  assert.throws(() => renameWhenFree('a', 'b', 150, () => { throw held('EBUSY'); }), /EBUSY/);
  let tries = 0;
  assert.throws(() => renameWhenFree('a', 'b', 5000, () => { tries += 1; throw held('ENOENT'); }), /ENOENT/);
  assert.equal(tries, 1);
});

test('one scene of the 3D engine at a time, a scene of the page beside it', () => {
  const engine = (s) => s.startsWith('3d');
  const queue = ['3d-1', '3d-2', 'page-1', 'page-2'];
  assert.equal(nextScene(queue, false, engine), '3d-1');
  assert.equal(nextScene(queue, true, engine), 'page-1');
  assert.equal(nextScene(queue, true, engine), 'page-2');
  assert.equal(nextScene(queue, true, engine), undefined);
  assert.deepEqual(queue, ['3d-2']);
  assert.equal(nextScene(queue, false, engine), '3d-2');
  assert.equal(nextScene(queue, false, engine), undefined);
});
