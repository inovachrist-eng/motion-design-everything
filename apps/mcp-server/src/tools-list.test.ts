import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js';
import { describe, expect, it } from 'vitest';
import { createMotionStudioMcpServer } from './index.ts';

const here = path.dirname(fileURLToPath(import.meta.url));
/** schemas/mcp-tools.txt: the window (crates/ms-agents/src/permis.rs) asks before any tool that is not in it. */
function listed(): Map<string, string> {
  const text = fs.readFileSync(path.join(here, '../../../schemas/mcp-tools.txt'), 'utf8');
  const rows = text.split('\n').map((l) => l.trim()).filter((l) => l && !l.startsWith('#'));
  return new Map(rows.map((l) => l.split(/\s+/) as [string, string]));
}
function registered(): string[] {
  const src = fs.readdirSync(here).filter((f) => f.endsWith('.ts') && !f.includes('.test.')).map((f) => fs.readFileSync(path.join(here, f), 'utf8')).join('\n');
  return [...new Set([...src.matchAll(/\.(?:tool|registerTool)\(\s*['"]([a-z_0-9]+)['"]/g)].map((m) => m[1]!))].sort();
}

describe('schemas/mcp-tools.txt', () => {
  it('names every tool of the server, once, with a known class', () => {
    const l = listed();
    expect([...l.keys()].sort()).toEqual(registered());
    for (const [name, kind] of l) expect(['free', 'note', 'ask'], name).toContain(kind);
    expect(l.get('sound_make')).toBe('ask');
  });

  it('covers what the server really serves', async () => {
    const server = createMotionStudioMcpServer();
    const client = new Client({ name: 'test', version: '1.0.0' });
    const [a, b] = InMemoryTransport.createLinkedPair();
    await Promise.all([server.connect(a), client.connect(b)]);
    const served = (await client.listTools()).tools.map((t) => t.name);
    const l = listed();
    expect(served.filter((n) => !l.has(n))).toEqual([]);
    await client.close();
  });
});
