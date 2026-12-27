#!/usr/bin/env node
/**
 * Calls the tools of this server from a terminal, through the protocol, one after the other.
 *   node apps/mcp-server/call.mjs <tool> '<json arguments>' [--images <folder>] [--follow]
 * The arguments may be in a file: @arguments.json. The tool `list` prints the instructions and the tools.
 * --follow: after film_render, waits for the end and prints the progress.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { StdioClientTransport } from '@modelcontextprotocol/sdk/client/stdio.js';

const [tool, json = '{}'] = process.argv.slice(2);
const images = process.argv.includes('--images') ? process.argv[process.argv.indexOf('--images') + 1] : undefined;
const client = new Client({ name: 'mde-call', version: '1.0.0' });
await client.connect(new StdioClientTransport({ command: process.execPath, args: ['--experimental-strip-types', '--no-warnings', fileURLToPath(new URL('./src/index.ts', import.meta.url))], cwd: process.cwd(), env: process.env, stderr: 'inherit' }));
const call = async (name, args) => {
  const res = await client.callTool({ name, arguments: args }, undefined, { timeout: 20 * 60_000 });
  let n = 0;
  for (const c of res.content) if (c.type === 'image' && images) { fs.mkdirSync(images, { recursive: true }); fs.writeFileSync(path.join(images, `${name}-${++n}.jpg`), Buffer.from(c.data, 'base64')); }
  const text = res.content.filter((c) => c.type === 'text').map((c) => c.text).join('\n');
  if (res.isError) throw new Error(text);
  return text;
};
try {
  if (tool === 'list') {
    const { tools } = await client.listTools();
    console.log(client.getInstructions());
    const names = json.startsWith('[') ? JSON.parse(json) : [];
    for (const t of tools) if (!names.length || names.includes(t.name)) console.log(names.length ? JSON.stringify(t) : `- ${t.name}: ${t.description.split('. ')[0]}`);
    await client.close();
    process.exit(0);
  }
  const text = await call(tool, JSON.parse(json.startsWith('@') ? fs.readFileSync(json.slice(1), 'utf8') : json));
  console.log(text);
  const id = process.argv.includes('--follow') ? JSON.parse(text).job_id : undefined;
  for (let last = ''; id;) {
    await new Promise((r) => setTimeout(r, 3000));
    const s = JSON.parse(await call('film_status', { job_id: id }));
    if (s.parts !== last) { last = s.parts; console.log(`${s.elapsedSec} s : ${s.parts}`); }
    if (s.status !== 'running') { console.log(JSON.stringify(s, null, 1)); process.exitCode = s.status === 'completed' ? 0 : 1; break; }
  }
} catch (e) { console.error(e.message); process.exitCode = 2; } finally { await client.close(); }
