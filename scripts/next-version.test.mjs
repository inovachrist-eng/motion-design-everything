import assert from 'node:assert/strict';
import { test } from 'node:test';
import { lastTag, nextVersion, notesOf, writtenVersion } from './next-version.mjs';

const c = (...subjects) => subjects.map((subject) => ({ subject, body: '' }));
test('the commits choose the version', () => {
  assert.equal(nextVersion('0.1.0', c('docs: x', 'fix: y')), '0.1.1');
  assert.equal(nextVersion('0.1.4', c('fix: y', 'feat(portail): z')), '0.2.0');
  assert.equal(nextVersion('0.2.0', c('feat!: z')), '0.3.0');
  assert.equal(nextVersion('1.2.3', [{ subject: 'fix: y', body: 'BREAKING CHANGE: z' }]), '2.0.0');
  assert.equal(nextVersion('0.1.0', c('docs: x', 'ci: y', 'sans forme')), undefined);
});
test('a person can choose, but not publish the same thing twice', () => {
  assert.equal(nextVersion('0.9.2', c('docs: x'), 'patch'), '0.9.3');
  assert.equal(nextVersion('0.9.2', c('docs: x'), 'major'), '1.0.0');
  assert.equal(nextVersion('0.9.2', [], 'major'), undefined);
});
test('old names are not versions, and numbers are compared as numbers', () => {
  assert.equal(lastTag(['v9', 'v0.9.0', 'v0.10.0', 'v0.10.0-essai']), 'v0.10.0');
  assert.equal(lastTag(['v9', '']), undefined);
});
test('the notes keep what a person can see', () => {
  assert.equal(notesOf(c('feat: un portail', 'ci: z', 'fix: un son')), '## Nouveautés\n\n- un portail\n\n## Corrections\n\n- un son\n');
});

test('the version written in the changelog wins while it is not out', () => {
  assert.equal(writtenVersion('# Changelog\n\n## [0.5.1]\n\n## [0.5.0]\n', '0.5.0'), '0.5.1');
  assert.equal(writtenVersion('## [0.5.1]\n', '0.5.1'), undefined);
  assert.equal(writtenVersion('## [0.9.0]\n', '0.10.0'), undefined);
  assert.equal(writtenVersion('nothing', '0.1.0'), undefined);
});
