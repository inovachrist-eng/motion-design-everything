#!/usr/bin/env node
/**
 * Checks, without any AI, that a prepared run can start: the program answers, the AI server of the run
 * starts from its .mcp.json and serves its tools, and the render browser is in place. Nothing is created.
 *   node benchmarks/verifier-machine.mjs <run folder>        (the "dossier" printed by preparer.mjs, i.e. <run>/travail)
 */
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';

const work = path.resolve(process.argv[2] ?? '');
const file = path.join(work, '.mcp.json');
if (!fs.existsSync(file)) { console.error('Usage : verifier-machine.mjs <dossier travail de l’essai>'); process.exit(2); }
const need = (ok, what) => { if (!ok) throw new Error(what); console.log(`ok  ${what}`); };

const server = JSON.parse(fs.readFileSync(file, 'utf8')).mcpServers['motion-studio'];
const site = server.env.MOTION_STUDIO_API_URL;
const health = await fetch(`${site}/api/health`).then((r) => r.json(), () => undefined);
need(health?.db_ok, `le programme répond (version ${health?.version})`);
const system = await (await fetch(`${site}/api/system`)).json();
const browser = system.tools.find((t) => t.name === 'navigateur');
need(browser?.path && fs.existsSync(browser.path), 'le navigateur de rendu est déjà là : son téléchargement ne comptera pas dans l’essai');

// The SDK comes with the program's own AI server: the same files the AI will use.
const entry = server.args.find((a) => a.endsWith('index.ts'));
const sdk = createRequire(path.join(path.dirname(entry), '..', 'package.json'));
const load = async (name) => import(pathToFileURL(sdk.resolve(name)).href);
const { Client } = await load('@modelcontextprotocol/sdk/client/index.js');
const { StdioClientTransport } = await load('@modelcontextprotocol/sdk/client/stdio.js');
const client = new Client({ name: 'verifier-machine', version: '1' });
const asked = Date.now();
await client.connect(new StdioClientTransport({ command: server.command, args: server.args, env: { ...process.env, ...server.env }, cwd: work }));
try {
  const tools = (await client.listTools()).tools.map((t) => t.name);
  need(tools.includes('project_create') && tools.includes('get_skill'), `${tools.length} outils servis en ${((Date.now() - asked) / 1000).toFixed(1)} s`);
  const r = await client.callTool({ name: 'workspace', arguments: {} });
  need(!r.isError, 'l’outil workspace répond');
  const projects = fs.readdirSync(path.join(work, '..', 'projets')).filter((f) => !f.startsWith('.'));
  need(projects.length === 0, 'le dossier des projets est vide au départ');
} finally { await client.close(); }
