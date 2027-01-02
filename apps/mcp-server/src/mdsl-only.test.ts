import fs from 'node:fs';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js';
import { expect, it } from 'vitest';
import { createMotionStudioMcpServer } from './index.ts';

/** A text that sends an AI to film.json, or shows it a film setting written in JSON. film.mdsl is the only way. */
const INTO_FILM_JSON = /\b(write|add|put|edit|change|set)\b(?:(?!\.\s)[^;\n]){0,80}?\b(in|into|to)\s+film\.json/i;
const JSON_SETTING = /"[A-Za-z_$][\w-]*"\s*:\s*("|\[|\{|\d|true|false)/;

it('never tells an AI to write film.json, nor shows it a film setting in JSON', async () => {
  delete process.env.MDE_OUTILS;
  const server = createMotionStudioMcpServer();
  const client = new Client({ name: 'test', version: '1.0.0' });
  const [a, b] = InMemoryTransport.createLinkedPair();
  await Promise.all([server.connect(a), client.connect(b)]);
  const { tools } = await client.listTools();
  expect(tools.length).toBeGreaterThan(20);
  for (const t of tools) {
    const said = `${t.description ?? ''}\n${JSON.stringify(t.inputSchema)}`;
    expect(said, t.name).not.toMatch(INTO_FILM_JSON);
    // reglages.json, the file that describes a component, is JSON: what follows its name is not a film.
    expect((t.description ?? '').split('reglages.json')[0], t.name).not.toMatch(JSON_SETTING);
  }
  const { resources } = await client.listResources();
  expect(resources.map((r) => r.uri)).not.toContain('motion://schema/v6');
  await client.close();

  // What the tools answer is written in their sources: the `next` and the errors an AI reads.
  for (const file of fs.readdirSync(new URL('.', import.meta.url)).filter((f) => f.endsWith('.ts') && !f.endsWith('.test.ts'))) {
    const text = fs.readFileSync(new URL(`./${file}`, import.meta.url), 'utf8');
    for (const line of text.split('\n')) {
      expect(line, file).not.toMatch(INTO_FILM_JSON);
      // A setting given as "key": "./file" in a sentence for the AI, as the old study_video did.
      expect(line, file).not.toMatch(/(next|description|Add|Write)[^\n]*\\?"[A-Za-z_]+\\?"\s*:\s*\\?"\.\//);
    }
  }
});
