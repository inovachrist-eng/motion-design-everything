#!/usr/bin/env node
/**
 * Uses an unpacked package like a new person would, on a computer without the repository:
 * start, create a project through the AI server, render it with a voice, check the video.
 *   node scripts/check-package.mjs <package folder> [--port 4801] [--keep <folder for the video and the picture>]
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';

const home = path.resolve(process.argv[2] ?? '');
const value = (n) => { const i = process.argv.indexOf(`--${n}`); return i > 0 ? process.argv[i + 1] : undefined; };
const port = value('port') ?? '4801';
const exe = (dir, name) => path.join(home, dir, process.platform === 'win32' ? `${name}.exe` : name);
const site = `http://127.0.0.1:${port}`;
const work = fs.mkdtempSync(path.join(os.tmpdir(), 'essai été '));
const engine = path.join(home, 'moteur');
const need = (ok, what) => { if (!ok) throw new Error(what); console.log(`ok  ${what}`); };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Neither Node, FFmpeg nor Chrome of this computer may help.
const bare = process.platform === 'win32' ? `${process.env.SystemRoot}\\System32;${process.env.SystemRoot}` : '/usr/bin:/bin';
const env = { ...process.env, PATH: bare, Path: bare, CHROME_PATH: path.join(work, 'absent') };
delete env[process.platform === 'win32' ? 'PATH' : 'Path'];
const log = [];
const program = spawn(exe('', 'MotionStudio'), ['--headless', '--port', port, '--data-dir', path.join(work, 'données'), '--workspace', path.join(work, 'Mes vidéos')], { cwd: os.tmpdir(), env });
for (const s of [program.stdout, program.stderr]) s.on('data', (d) => log.push(String(d)));
let client;
try {
  let health;
  for (let i = 0; i < 60 && !health; i++) { health = await fetch(`${site}/api/health`).then((r) => r.json(), () => undefined); if (!health) await sleep(500); }
  need(health?.db_ok, 'le programme répond');
  // check_sound and analyze_fft find it beside the engine (apps/mcp-server/src/sound.ts).
  need(fs.existsSync(exe('outils/audio', 'ms-audio')), 'le moteur du son est dans le paquet');
  need(health.version === fs.readFileSync(path.join(home, 'version.txt'), 'utf8').trim(), `version ${health.version}`);
  need((await (await fetch(`${site}/api/metrics/live`)).json()).ram_total_mb > 0, 'le PC est mesuré');
  const system = await (await fetch(`${site}/api/system`)).json();
  need(system.portable && system.tools.every((t) => t.name === 'navigateur' || (t.version && t.path.startsWith(home))), `outils du paquet : ${system.tools.map((t) => `${t.name} ${t.version ?? ''}`).join(', ')}`);

  const ffmpeg = /^[\d.]+/.exec(system.tools.find((t) => t.name === 'ffmpeg').version)[0];
  // « essai » alone: made with --tools-here, whose FFmpeg is the one of this computer. Never published.
  if (health.version !== 'essai') need(fs.readFileSync(path.join(home, 'licences', 'LISEZMOI.txt'), 'utf8').includes(`FFmpeg ${ffmpeg} `), `la licence nomme FFmpeg ${ffmpeg}`);
  const named = fs.readFileSync(path.join(home, 'licences', 'Bibliotheques.txt'), 'utf8');
  need(['axum', 'wgpu', 'react', 'gsap'].every((n) => named.includes(`\n${n} `)), 'les bibliothèques et les polices sont nommées');
  const sounds = fs.readdirSync(engine, { recursive: true }).map(String).filter((f) => !f.includes('node_modules') && /\.(mp3|ogg|m4a)$/i.test(f) && /[\\/]sfx[\\/]/.test(f));
  need(!sounds.length, `aucun son Pixabay dans le paquet${sounds.length ? ` : ${sounds[0]}` : ''}`);
  const sdk = createRequire(path.join(engine, 'apps', 'mcp-server', 'package.json'));
  const load = async (name) => import(pathToFileURL(sdk.resolve(name)).href);
  const { Client } = await load('@modelcontextprotocol/sdk/client/index.js');
  const { StdioClientTransport } = await load('@modelcontextprotocol/sdk/client/stdio.js');
  // A slow disk reads one file, not 360: an AI program gives up after 30 s.
  need(/^import '\.\/serveur\.mjs';$/m.test(fs.readFileSync(path.join(engine, 'apps', 'mcp-server', 'src', 'index.ts'), 'utf8')), 'le serveur de l’IA tient en un seul fichier');
  const asked = Date.now();
  client = new Client({ name: 'check-package', version: '1' });
  // A server started twice does every request twice: the second answer has nobody waiting for it.
  const strange = [];
  client.onerror = (e) => strange.push(e.message);
  await client.connect(new StdioClientTransport({ command: system.tools.find((t) => t.name === 'node').path, args: ['--experimental-strip-types', '--no-warnings', path.join(engine, 'apps', 'mcp-server', 'src', 'index.ts')], env: { ...env, MOTION_STUDIO_API_URL: site }, cwd: os.tmpdir() }));
  need(Date.now() - asked < 15_000, `il répond en ${((Date.now() - asked) / 1000).toFixed(1)} s au premier démarrage`);
  const ask = async (name, args) => { const r = await client.callTool({ name, arguments: args }, undefined, { timeout: 200_000 }); if (r.isError) throw new Error(`${name} : ${r.content[0].text}`); return r.content; };
  const call = async (name, args) => JSON.parse((await ask(name, args))[0].text);
  const seen = (content) => content.some((c) => c.type === 'image' && c.data.length > 20_000);
  need((await client.listTools()).tools.some((t) => t.name === 'project_create'), 'les outils de l’IA sont servis');

  // The skill must travel with the program: an AI has nothing else to learn from.
  const born = await ask('project_create', { title: 'Le pain lève', idea: 'Un titre en 3d, des particules' });
  const film = JSON.parse(born[0].text);
  need(born[1]?.text.includes('mde/methode') && born[1].text.length < 9000, 'le projet commence par l’essentiel, et dit où est la suite');
  const method = (await ask('get_skill', { name: 'mde/methode' }))[0].text;
  need(['## Decide alone', '## The vision', '## What is not negotiable', '# Making a short film'].every((c) => method.includes(c)), `la méthode du skill arrive en une demande (${method.length} caractères)`);
  const pages = [...new Set([...method.matchAll(/get_skill `(mde\/[a-z0-9-]+)`/g)].map((m) => m[1]))];
  for (const name of pages) await ask('get_skill', { name });
  need(pages.length > 9, `les ${pages.length} pages du skill s’ouvrent sans le dépôt`);
  need(Array.isArray(film.atelier) && film.atelier.length > 0, `l’atelier de départ propose : ${Array.isArray(film.atelier) ? film.atelier.map((a) => a.id).join(', ') : film.atelier}`);
  need((await call('atelier_search', { query: 'hippopotame' })).say, 'l’atelier dit quand il n’a rien de proche');
  need((await call('workspace', {})).program?.version, 'le programme dit sa version et son dossier');
  const taken = await call('atelier_use', { id: 'mots-portes-par-la-voix', project_id: film.path });
  need(taken.items.length === 2 && taken.scene?.includes('phrase'), 'un composant de l’atelier entre dans le projet, avec une scène prête et ce dont il a besoin');
  const scene = (id, title, voiceover) => `scene ${id} "${title}" {\n  layout chapter-card\n  voiceover "${voiceover}"\n  content { title "${title}" }\n}`;
  const source = ['mde 5', 'title "Le pain lève"', 'direction { format 16:9, fps 30, theme light-editorial, syncMode voice }', scene('levure', 'La levure respire', 'La levure mange la farine, et elle respire.'), scene('four', 'Puis vient le four', 'Puis la chaleur du four fixe la mie.'),
    'scene location "Location" 2s {\n  narrationMode silent\n  layer scene-3d { location village }\n  layer background { style { opacity 0.1 }, color #201008 }\n}', taken.scene].join('\n\n');
  need((await call('project_write', { project: film.path, files: [{ path: 'film.json', content: '{}' }] }).catch((e) => String(e))).includes?.('film.mdsl'), 'un film en JSON est refusé, avec ce qu’il faut écrire');
  const wrote = await call('project_write', { project: film.path, files: [{ path: 'film.mdsl', content: source }] });
  need(wrote.film?.ok !== false, `film.mdsl se compile${wrote.film?.ok === false ? ` : ${JSON.stringify(wrote.film).slice(0, 400)}` : ''}`);
  await sleep(5200);
  const { id } = await call('project_render', { id: film.id, profile: 'draft' });
  let said, now;
  for (const until = Date.now() + 480_000; Date.now() < until;) {
    said = await ask('project_render_status', { render_id: id, wait_sec: 45 });
    now = JSON.parse(said[0].text);
    if (!['queued', 'running'].includes(now.status)) break;
  }
  console.log((await (await fetch(`${site}/api/renders/${id}`)).json()).events.map((e) => `    ${e.at} ${e.step}`).join('\n'));
  need(now.status === 'done', `rendu : ${now.status}`);
  need(seen(said), 'l’IA reçoit le film fini en images');
  need(said.some((c) => c.text?.startsWith('## Deliver')), 'la façon de livrer arrive avec le film fini');
  const look = await ask('project_preview', { project: film.id, at: [1] });
  need(seen(look), 'l’IA voit son film sans le code ni un terminal');
  need(look.some((c) => c.text?.startsWith('## Criticise yourself')), 'les cinq questions arrivent avec les images');

  need(!strange.length, `chaque demande est faite une seule fois${strange.length ? ` : ${strange[0].slice(0, 160)}` : ''}`);

  const video = now.video;
  const probe = JSON.parse(execFileSync(exe('outils/ffmpeg/bin', 'ffprobe'), ['-v', 'error', '-show_streams', '-show_format', '-of', 'json', video], { encoding: 'utf8' }));
  const seconds = Number(probe.format.duration);
  need(probe.streams.some((s) => s.codec_name === 'h264' && s.width === 1280) && probe.streams.some((s) => s.codec_name === 'aac') && seconds > 4, `vidéo 1280 px avec son, ${seconds.toFixed(1)} s`);
  // A voice that failed is a silence, a drawing that failed is one flat colour.
  const heard = spawnSync(exe('outils/ffmpeg/bin', 'ffmpeg'), ['-hide_banner', '-i', video, '-af', 'volumedetect', '-vn', '-f', 'null', '-'], { encoding: 'utf8' }).stderr;
  const loud = Number(/mean_volume: (-?[\d.]+)/.exec(heard)?.[1]);
  need(loud > -45, `la voix s’entend (${loud} dB)`);
  const picture = path.join(work, 'image.png');
  execFileSync(exe('outils/ffmpeg/bin', 'ffmpeg'), ['-v', 'error', '-y', '-ss', '2', '-i', video, '-frames:v', '1', picture]);
  need(fs.statSync(picture).size > 15_000, `l’image est dessinée (${fs.statSync(picture).size} octets)`);
  const react = path.join(work, 'react.png');
  execFileSync(exe('outils/ffmpeg/bin', 'ffmpeg'), ['-v', 'error', '-y', '-sseof', '-0.4', '-i', video, '-frames:v', '1', react]);
  need(fs.statSync(react).size > 15_000, `la scène réglée dans film.mdsl est dessinée (${fs.statSync(react).size} octets)`);
  const lieu = path.join(work, 'lieu.png');
  execFileSync(exe('outils/ffmpeg/bin', 'ffmpeg'), ['-v', 'error', '-y', '-sseof', '-5', '-i', video, '-frames:v', '1', lieu]);
  need(fs.statSync(lieu).size > 150_000, `la scène 3D est dessinée par le moteur du paquet (${fs.statSync(lieu).size} octets)`);
  need((await fetch(`${site}/api/films/${film.id}/picture?strip=true`)).ok, 'le programme montre le film');
  console.log('Le paquet fonctionne.');
} catch (e) {
  console.error(`ÉCHEC  ${e.message}\n--- journal du programme\n${log.join('').slice(-4000)}`);
  process.exitCode = 1;
} finally {
  // Kept above all when it failed: a flat picture says why better than its size.
  const keep = value('keep');
  if (keep) {
    fs.mkdirSync(keep, { recursive: true });
    for (const name of fs.existsSync(work) ? fs.readdirSync(work, { recursive: true }).map(String) : []) {
      if (/(^|[\\/])((image|react|lieu)\.png|[^\\/]+\.mp4|render-report\.json)$/.test(name) && !/scenes?[\\/]/.test(name)) fs.copyFileSync(path.join(work, name), path.join(keep, path.basename(name)));
    }
  }
  await client?.close();
  program.kill();
}
