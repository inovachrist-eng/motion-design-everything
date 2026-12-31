import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js';
import { expect, it } from 'vitest';
import { createMotionStudioMcpServer } from './index.ts';

it('analyze_fft writes its spectrum only in a .json of data, never over the film or what the program makes', async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fft-'));
  fs.writeFileSync(path.join(root, 'film.mdsl'), 'mde 5\n');
  const server = createMotionStudioMcpServer();
  const client = new Client({ name: 'test', version: '1.0.0' });
  const [a, b] = InMemoryTransport.createLinkedPair();
  await Promise.all([server.connect(a), client.connect(b)]);
  try {
    for (const out of ['film.json', 'film.mdsl', 'film.promises.mdsl', 'film.old-1.json', '.film.json.sha256', 'scenes/../FILM.JSON']) {
      const said = await client.callTool({ name: 'analyze_fft', arguments: { id: root, src: 'voix/musique.wav', out } });
      expect(said.isError, out).toBe(true);
      expect((said.content as { text: string }[])[0]!.text, out).toMatch(/\.json file|film\.mdsl|promises/);
    }
    expect(fs.readFileSync(path.join(root, 'film.mdsl'), 'utf8')).toBe('mde 5\n');
    expect(fs.readdirSync(root)).toEqual(['film.mdsl']);
  } finally {
    await client.close();
    fs.rmSync(root, { recursive: true, force: true });
  }
});
