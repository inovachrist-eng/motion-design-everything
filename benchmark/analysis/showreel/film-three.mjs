// Le film entier en Three.js : dessiné et encodé dans Chrome, puis assemblé avec la même musique.
import { spawnSync } from 'node:child_process'; import { ouvre, ICI } from './serveur.mjs'; const d = performance.now(), { p, ferme } = await ouvre('three.html', ICI + '/sorties/three.h264'), ouvert = performance.now() - d;
const l = await p.evaluate(() => film()); await ferme();
spawnSync('ffmpeg', ['-v', 'error', '-y', '-r', '30', '-i', ICI + '/sorties/three.h264', '-i', ICI + '/musique.wav', '-c:v', 'copy', '-c:a', 'aac', '-b:a', '256k', '-shortest', '-movflags', '+faststart', ICI + '/sorties/showreel-three.mp4'], { stdio: 'inherit' });
console.log('plan, ms par image, ouverture ms, instants mêlés'); l.forEach((x) => console.log(x.join('  '))); console.log('Chrome ouvert', Math.round(ouvert), 'ms ; film entier', Math.round(performance.now() - d), 'ms');
