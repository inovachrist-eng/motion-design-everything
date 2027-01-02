#!/usr/bin/env node
/**
 * Prepares the clean folders of one run, outside the repository. It starts nothing and prints what to start.
 *   node benchmarks/preparer.mjs <essai> <port> [--depuis <former run>]
 *   --depuis: takes what a former run left, its atelier and its projects: the memory reads both
 * <home>/programme is the package of the frozen version (scripts/make-package.mjs). <home> is ../mde-essais.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const home = path.resolve(here, '../../mde-essais');
const [id, port] = process.argv.slice(2);
if (!/^[A-C]-[A-Za-z0-9]+$/.test(id ?? '') || !/^\d{4,5}$/.test(port ?? '')) { console.error('Usage : preparer.mjs <essai> <port> [--depuis <essai>]'); process.exit(2); }
const program = path.join(home, 'programme');
const exe = path.join(program, process.platform === 'win32' ? 'MotionStudio.exe' : 'MotionStudio');
// Windows keeps node.exe at the top of its folder, Linux and macOS in bin/.
const node = path.join(program, 'outils/node', process.platform === 'win32' ? 'node.exe' : 'bin/node');
for (const f of [exe, node]) if (!fs.existsSync(f)) throw new Error(`${f} manque : faire le paquet d'abord.`);
const at = process.argv.indexOf('--depuis');
const from = at > 0 ? path.join(home, path.basename(process.argv[at + 1])) : undefined;
if (from && !fs.existsSync(path.join(from, 'donnees/atelier'))) throw new Error(`${from} n'a pas d'atelier.`);
const run = path.join(home, id);
if (fs.existsSync(run)) throw new Error(`${run} existe déjà : rien n'a été écrit.`);
for (const d of ['donnees', 'projets', 'travail']) fs.mkdirSync(path.join(run, d), { recursive: true });
if (from) {
  fs.cpSync(path.join(from, 'donnees/atelier'), path.join(run, 'donnees/atelier'), { recursive: true });
  fs.cpSync(path.join(from, 'projets'), path.join(run, 'projets'), { recursive: true, filter: (f) => path.basename(f) !== 'tmp' });
}
// The browser of the installed program, copied: otherwise its download (130 MB) would count in the time of the run.
const browser = path.join(process.env.LOCALAPPDATA ?? '', 'MotionStudio/navigateur');
if (fs.existsSync(path.join(browser, 'chemin.txt'))) fs.cpSync(browser, path.join(run, 'donnees/navigateur'), { recursive: true });
// The name of the installed server: the one of this folder takes its place, so an older version is never called.
fs.writeFileSync(path.join(run, 'travail/.mcp.json'), `${JSON.stringify({ mcpServers: { 'motion-studio': {
  command: node, args: ['--experimental-strip-types', '--no-warnings', path.join(program, 'moteur/apps/mcp-server/src/index.ts')],
  env: { MOTION_STUDIO_API_URL: `http://127.0.0.1:${port}` } } } }, null, 2)}\n`);
console.log(JSON.stringify({ programme: [exe, '--port', port, '--data-dir', path.join(run, 'donnees'), '--workspace', path.join(run, 'projets'), '--headless'], dossier: path.join(run, 'travail') }, null, 1));
