import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, it } from 'vitest';
import { essentialFor, forMcp, loadSkillContent, methodFor, questionsFor } from './skills-loader.ts';

it('gives the method, the tastes and the way to every page, without a link to a file', () => {
  const workspace = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-gouts-'));
  fs.writeFileSync(path.join(workspace, 'VISION.md'), 'Jamais de violet.');
  const method = methodFor(workspace);
  fs.rmSync(workspace, { recursive: true, force: true });
  for (const part of ['## Decide alone', '## The vision', 'Jamais de violet.', '## What is not negotiable', '# Making a short film', '## Where to find the detail']) expect(method).toContain(part);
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
  expect(questionsFor('b')).toContain('## Criticise yourself');
});

it('says the essential first, in little room, and leaves out what needs the repository', () => {
  const said = essentialFor('nowhere');
  expect(said.length).toBeLessThan(4000);
  for (const [, page] of said.matchAll(/get_skill `(mde\/[a-z-]+)`/g)) if (page !== 'mde/methode') expect(loadSkillContent(page!).content.length).toBeGreaterThan(500);
  const film = forMcp(loadSkillContent('mde/film').content);
  expect(film).not.toContain('Without MCP');
  expect(film).toContain('get_skill `mde/film-json`');
});
