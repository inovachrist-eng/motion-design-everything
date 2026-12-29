#!/usr/bin/env node
/**
 * Puts the MCP server and its 360 files in one, for the package. On a hard disk, the first start read them one by one and
 * took more than 40 s: an AI program gives up after 30.
 *   node scripts/regroupe-serveur.mjs <engine folder>
 * `index.ts` keeps its name and its place: the AI programs already connected start it by its path.
 */
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { build } from 'esbuild';

/** Read when they serve, from node_modules. */
const LATER = ['playwright-core', 'simple-icons', 'esbuild', 'shiki', 'shiki/*'];

export async function groupServer(engine) {
  const src = path.join(path.resolve(engine), 'apps', 'mcp-server', 'src');
  const out = path.join(src, 'serveur.mjs');
  const { metafile } = await build({
    // index.ts starts itself, since it keeps its own place: starting it here too would do every request twice.
    stdin: { contents: "import './index.ts';\n", resolveDir: src },
    absWorkingDir: path.resolve(engine), outfile: out, metafile: true, logLevel: 'warning',
    bundle: true, platform: 'node', target: 'node24', format: 'esm', external: LATER, minifyWhitespace: true,
    // Some libraries still ask for the modules of Node the old way.
    banner: { js: "import { createRequire as __demande } from 'node:module'; const require = __demande(import.meta.url);" },
    plugins: [{
      name: 'place',
      // Each file finds its neighbours from its own place, also once it is inside another.
      setup: (b) => b.onLoad({ filter: /\.ts$/ }, ({ path: file }) => {
        const own = JSON.stringify(path.relative(src, file).replaceAll('\\', '/'));
        return { loader: 'ts', contents: fs.readFileSync(file, 'utf8').replaceAll('import.meta.url', `new URL(${own}, import.meta.url).href`) };
      }),
    }],
  });
  const early = Object.values(metafile.outputs)[0].imports.filter((i) => i.external && i.kind === 'import-statement' && LATER.some((l) => i.path.startsWith(l.replace('/*', ''))));
  if (early.length) throw new Error(`Lu dès le départ : ${early.map((i) => i.path).join(', ')}`);
  fs.writeFileSync(path.join(src, 'index.ts'), "// The whole server in one file, made by scripts/regroupe-serveur.mjs.\nimport './serveur.mjs';\n");
  return { files: Object.keys(metafile.inputs).length, bytes: fs.statSync(out).size };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  if (!process.argv[2] || fs.existsSync(path.join(process.argv[2], '.git'))) { console.error('Usage : regroupe-serveur.mjs <dossier moteur d’un paquet>, jamais le dépôt'); process.exit(2); }
  const { files, bytes } = await groupServer(process.argv[2]);
  console.log(`Serveur de l’IA : ${files} fichiers en un seul, ${Math.round(bytes / 1024)} Ko.`);
}
