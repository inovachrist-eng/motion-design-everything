import fs from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ENGINE = fileURLToPath(new URL('../../../', import.meta.url));
const MODULES = path.join(ENGINE, 'node_modules');
/** What the engine itself brings to a scene. */
export const PARTS = fileURLToPath(new URL('./scene-parts.jsx', import.meta.url));

const REACT = /\.(tsx|jsx)$/i;
const within = (dir: string, file: string) => { const r = path.relative(dir, file); return !r.startsWith('..') && !path.isAbsolute(r); };
/** Links followed: on Windows a temporary folder has two names. */
const real = (p: string) => fs.realpathSync.native(p);

/**
 * The page of a scene: HTML as it is, or a React component (`scene.tsx`) turned into a page.
 * The component is a function of time: it receives `t`, the second of the scene, and is drawn again for each picture.
 * It may import other files of the project (`./atelier/<id>/…`), React and lucide-react. Nothing else gets in.
 */
export function readPage(file: string, root: string): string {
  if (!REACT.test(file)) return fs.readFileSync(file, 'utf8');
  return bundleScene(`React scene ${path.basename(file)}`, root, `import Scene from ${JSON.stringify(real(file).replaceAll('\\', '/'))};`);
}

/** Turns code that declares `Scene` into a page. `name` is what an error is about. */
export function bundleScene(name: string, root: string, code: string): string {
  const home = real(root);
  let built;
  try {
    built = (createRequire(import.meta.url)('esbuild') as typeof import('esbuild')).buildSync({
      stdin: {
        contents: `import { createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { flushSync } from 'react-dom';
${code}
let broken;
const root = createRoot(document.currentScript.previousElementSibling, { onUncaughtError: (e) => { broken = e; } });
window.MDE.onTime((t) => { flushSync(() => root.render(createElement(Scene, { t, MDE: window.MDE }))); if (broken) throw broken; });`,
        resolveDir: home,
        loader: 'js',
      },
      absWorkingDir: home,
      bundle: true,
      write: false,
      metafile: true,
      format: 'iife',
      platform: 'browser',
      target: 'chrome120',
      jsx: 'automatic',
      nodePaths: [MODULES],
      minifySyntax: true,
      charset: 'utf8',
      legalComments: 'none',
      loader: { '.svg': 'dataurl', '.png': 'dataurl', '.jpg': 'dataurl', '.jpeg': 'dataurl', '.webp': 'dataurl', '.woff2': 'dataurl' },
      define: { 'process.env.NODE_ENV': '"production"' },
      tsconfigRaw: '{}',
      logLevel: 'silent',
    });
  } catch (e) {
    const errors = (e as { errors?: { text: string; location?: { file: string; line: number } | null }[] }).errors ?? [];
    throw new Error(`${name}: ${errors.map((x) => `${x.text}${x.location ? ` (${x.location.file}:${x.location.line})` : ''}`).join(' ; ') || String(e)}`);
  }
  // A copy of the repository may share the node_modules of another one, through a link.
  const modules = fs.existsSync(MODULES) ? real(MODULES) : MODULES;
  for (const input of Object.keys(built.metafile.inputs)) {
    if (input === '<stdin>') continue;
    const full = path.resolve(home, input);
    if (!within(home, full) && !within(MODULES, full) && !within(modules, full) && path.relative(real(PARTS), full) !== '') throw new Error(`${name}: "${input}" is outside the project`);
  }
  // A closing tag inside a text of the code would end the script there.
  const script = built.outputFiles[0]!.text.replace(/<\/(script)/gi, '<\\/$1').replace(/<!--/g, '<\\!--');
  return `<div style="position:fixed;inset:0"></div><script>${script}</script>`;
}
