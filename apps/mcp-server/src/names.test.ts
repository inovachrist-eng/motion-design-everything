import { expect, it } from 'vitest';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js';
import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';
import { acceptEveryName, sameProject } from './names.ts';

it('understands a project given under the name of another tool', async () => {
  const server = new McpServer({ name: 's', version: '1' });
  acceptEveryName(server);
  const echo = (args: object) => Promise.resolve({ content: [{ type: 'text' as const, text: JSON.stringify(args) }] });
  server.tool('project_render', 'r', { id: z.string(), profile: z.string().optional() }, echo);
  server.tool('project_write', 'w', { project: z.string() }, echo);
  const client = new Client({ name: 'c', version: '1' });
  const [a, b] = InMemoryTransport.createLinkedPair();
  await Promise.all([server.connect(a), client.connect(b)]);
  const said = async (name: string, args: Record<string, unknown>) => JSON.parse(((await client.callTool({ name, arguments: args })).content as { text: string }[])[0].text);
  expect(await said('project_render', { project: 'p1', profile: 'draft' })).toEqual({ id: 'p1', profile: 'draft' });
  expect(await said('project_write', { id: 'p1' })).toEqual({ project: 'p1' });
  expect(await said('project_write', { project: 'p2' })).toEqual({ project: 'p2' });
});

it('leaves alone an id that is not a project', () => {
  const args = { project: 'p1' };
  expect(sameProject('atelier_get', ['id'], args)).toBe(args);
  expect(sameProject('project_render_status', ['render_id'], { id: 'x' })).toEqual({ id: 'x' });
});
