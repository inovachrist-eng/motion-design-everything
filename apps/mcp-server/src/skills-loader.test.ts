import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, it } from 'vitest';
import { loadSkillContent, methodFor, questionsFor } from './skills-loader.ts';

it('gives the method, the tastes and the way to every page, without a link to a file', () => {
  const workspace = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-gouts-'));
  fs.writeFileSync(path.join(workspace, 'VISION.md'), 'Jamais de violet.');
  const method = methodFor(workspace);
  fs.rmSync(workspace, { recursive: true, force: true });
  for (const part of ['## Décider seul', '## La vision', 'Jamais de violet.', '## Ce qui ne se négocie pas', '# Faire un film court', '## Où trouver le détail']) expect(method).toContain(part);
  expect(method).not.toMatch(/\]\([^)]*\.md\)/);
  const pages = [...method.matchAll(/get_skill `(mde\/[a-z0-9-]+)`/g)].map((m) => m[1]!);
  expect(pages).toContain('mde/scene-3d');
  expect(method).not.toMatch(/\]\([a-z0-9/-]+\.md\)/);
  expect(pages).toContain('mde/camera');
  for (const page of pages) expect(loadSkillContent(page).content.length).toBeGreaterThan(500);
});

it('asks the five questions at the first look, and recalls them afterwards', () => {
  expect(questionsFor('a')).toMatch(/1\. \*\*[\s\S]*5\. \*\*/);
  expect(questionsFor('a').length).toBeLessThan(150);
  expect(questionsFor('b')).toContain('## Se critiquer');
});
