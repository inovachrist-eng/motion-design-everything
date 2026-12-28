import { expect, it } from 'vitest';
import { clientsFor } from './clients';

const system = { version: '1', portable: true, ready: true, data_folder: 'C:\\d', engine_folder: 'C:\\Mes films\\moteur', moved_from: null, tools: [{ name: 'node', version: '24', path: 'C:\\Mes films\\node.exe' }] };

it('gives every program a server it can start, folders with spaces included', () => {
  const all = clientsFor(system, 'http://127.0.0.1:4789');
  expect(all.length).toBeGreaterThan(10);
  for (const c of all) {
    expect(c.text, c.id).toContain('C:/Mes films/moteur/apps/mcp-server/src/index.ts');
    expect(c.text, c.id).toContain('http://127.0.0.1:4789');
    if (c.way === 'command') {
      expect(c.text).toContain('"C:\\Mes films\\node.exe"');
      expect(c.text.indexOf('mcp remove motion-studio'), c.id).toBeLessThan(c.text.indexOf('mcp add motion-studio'));
      expect(c.text).toContain('mcp remove motion-studio');
    }
    else expect(JSON.stringify(JSON.parse(c.text)), c.id).toContain('node.exe');
  }
});

it('recognises who is there', () => {
  const who = (said: string) => clientsFor(system, 'x').find((c) => c.said?.test(said))?.id;
  expect(['claude-code', 'codex-mcp-client', 'cursor-vscode', 'Visual Studio Code', 'claude-ai'].map(who)).toEqual(['claude-code', 'codex', 'cursor', 'vscode', 'claude-desktop']);
});
