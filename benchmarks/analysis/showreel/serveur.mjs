// Sert ce dossier et Three.js (dossier donné par THREE), et ouvre Chrome sur la carte graphique.
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module';
export const ICI = import.meta.dirname, RACINE = path.resolve(ICI, '../../..');
export const THREE = process.env.THREE ?? RACINE + '/node_modules/three';
const { chromium } = createRequire(RACINE + '/package.json')('playwright-core');
const TYPES = { '.js': 'text/javascript', '.mjs': 'text/javascript', '.html': 'text/html', '.json': 'application/json' };
export async function ouvre(page, sortie = 'tmp.h264') {
  const srv = http.createServer((q, r) => {
    const u = q.url.split('?')[0];
    if (q.method === 'POST') { const f = fs.createWriteStream(sortie); q.pipe(f); f.on('finish', () => r.end('ok')); return; }
    const f = u.startsWith('/three/') ? THREE + u.slice(6) : u.startsWith('/polices/') ? RACINE + '/packages/atelier-depart/scripts' + u : path.join(ICI, u);
    if (!fs.existsSync(f)) { r.statusCode = 404; return r.end(); }
    r.setHeader('content-type', TYPES[path.extname(f)] ?? 'application/octet-stream'); fs.createReadStream(f).pipe(r);
  }).listen(0, '127.0.0.1');
  await new Promise((r) => srv.once('listening', r));
  const b = await chromium.launch({ channel: 'chrome', headless: true, args: ['--enable-gpu', '--ignore-gpu-blocklist', '--use-angle=d3d11'] });
  const p = await b.newPage({ viewport: { width: 1920, height: 1080 } });
  p.on('pageerror', (e) => console.log('ERREUR', e.message)); p.on('console', (m) => /error|warning/.test(m.type()) && console.log('page:', m.text().slice(0, 600)));
  await p.goto(`http://127.0.0.1:${srv.address().port}/${page}`); await p.waitForFunction('window.pret', null, { timeout: 40000 });
  return { b, p, ferme: async () => { await b.close(); srv.close(); } };
}
