import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js';
import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { expect, it } from 'vitest';
import { z } from 'zod';
import { itemsOf, tellEverything, wordsOf } from './journal.ts';

const said = (x: unknown) => ({ content: [{ type: 'text' as const, text: JSON.stringify(x) }] });

it('tells who does what, on which items, and never slows or breaks a tool', async () => {
  const steps: Record<string, unknown>[] = [];
  const server = new McpServer({ name: 's', version: '1' });
  tellEverything(server, async (s) => { steps.push(s as Record<string, unknown>); throw new Error('the program is closed'); });
  server.tool('atelier_search', 'x', { query: z.string() }, async () => said([{ id: 'mer' }, { id: 'desert' }]));
  server.tool('project_get', 'x', { id: z.string() }, async () => { throw new Error('gone'); });
  const client = new Client({ name: 'un-editeur', version: '1' });
  const [a, b] = InMemoryTransport.createLinkedPair();
  await Promise.all([server.connect(a), client.connect(b)]);
  expect((await client.callTool({ name: 'atelier_search', arguments: { query: 'la nuit' } })).isError).toBeFalsy();
  expect((await client.callTool({ name: 'project_get', arguments: { id: 'p1' } })).isError).toBe(true);
  await client.close();
  expect(steps).toMatchObject([
    { client: 'un-editeur', tool: 'atelier_search', words: 'la nuit', items: ['mer', 'desert'], ok: true, project: null },
    { tool: 'project_get', project: 'p1', ok: false },
  ]);
});

it('names files, never their content', () => {
  expect(wordsOf('project_write', { files: [{ path: 'film.json', content: 'secret' }, { path: 'plans/a.tsx' }] })).toBe('film.json, plans/a.tsx');
  expect(itemsOf('atelier_use', { ids: ['a', 'b', 'a'] }, {})).toEqual(['a', 'b']);
  expect(itemsOf('project_read', { id: 'a' }, said([{ id: 'b' }]))).toEqual([]);
});
