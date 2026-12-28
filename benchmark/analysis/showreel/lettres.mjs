import fs from 'node:fs'; import { ouvre, ICI } from './serveur.mjs';
const { p, ferme } = await ouvre('lettres.html'); const d = {};
for (const l of new Set('WEIGHTTIMINGDEPTHCLAUDEMOTIONDESIGNER')) { const { glb, ...r } = await p.evaluate((l) => lettre(l), l); fs.writeFileSync(`${ICI}/lettres/${l}.glb`, Buffer.from(glb, 'base64')); d[l] = r; }
fs.writeFileSync(`${ICI}/lettres/mesures.json`, JSON.stringify(d, null, 1)); fs.writeFileSync(`${ICI}/lettres/flow.png`, Buffer.from(await p.evaluate(() => mot('FLOW')), 'base64'));
console.log(Object.values(d).map((r) => `${r.lettre} ${r.triangles}t l${r.large.toFixed(2)} h${r.haut.toFixed(2)}`).join(' | ')); await ferme();
