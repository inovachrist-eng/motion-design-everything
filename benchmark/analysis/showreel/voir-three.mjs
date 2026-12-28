// voir-three.mjs <dossier> [plan:secondes …] : des images de la version Three.js.
import { ouvre } from './serveur.mjs'; const { p, ferme } = await ouvre('three.html'), [, , d, ...l] = process.argv;
for (const x of l) { const [n, t] = x.split(':'); await p.evaluate((n) => monte(n), n); for (const s of t.split(',')) { console.log(n, s, 'parts', await p.evaluate((s) => { dessine(s); fini(); return P2(); }, +s)); await p.screenshot({ path: `${d}/three-${n}-${s}.jpg`, quality: 92, type: 'jpeg' }); } await p.evaluate(() => window.ferme()); } await ferme();
