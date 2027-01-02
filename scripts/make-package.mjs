#!/usr/bin/env node
/**
 * Builds the folder a person downloads, for the system it runs on.
 *   node scripts/make-package.mjs --program <MotionStudio[.exe]> --out <new folder> [--version <text>] [--tools-here]
 *   Windows also gets <out>-Installer.exe, the one file a person downloads: the folder, packed in the installer built beside the program.
 *   --tools-here: copies Node and FFmpeg of this computer instead of fetching them. To try a package, never to publish it.
 * Before: cargo build --release -p ms-runtime -p ms-scene -p ms-mde-lang -p ms-audio (the second draws in 3D, the third reads the films, the fourth measures the sound), and -p ms-colis on Windows (the installer).
 */
import { execFileSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';
import { notices } from './notices.mjs';
import { groupServer } from './regroupe-serveur.mjs';

const repo = fileURLToPath(new URL('..', import.meta.url));
const value = (n) => { const i = process.argv.indexOf(`--${n}`); return i > 0 ? process.argv[i + 1] : undefined; };
const [program, out] = [value('program'), value('out')];
if (!program || !out) { console.error('Usage : make-package.mjs --program <exécutable> --out <nouveau dossier>'); process.exit(2); }
if (fs.existsSync(out)) throw new Error(`${out} existe déjà : rien n'a été écrit.`);

const win = process.platform === 'win32';
const NODE = '24.13.0';
/** The same release carries another FFmpeg for each system. */
const FFMPEG_VERSION = win ? '6.1.1' : '7.0.2';
const FFMPEG = 'https://github.com/eugeneware/ffmpeg-static/releases/download/b6.1.1';
/** Each file is refused when it is not the one that was looked at. */
const TOOLS = win ? {
  node: [`https://nodejs.org/dist/v${NODE}/node-v${NODE}-win-x64.zip`, 'ca2742695be8de44027d71b3f53a4bdb36009b95575fe1ae6f7f0b5ce091cb88'],
  ffmpeg: [`${FFMPEG}/ffmpeg-win32-x64.gz`, '8883a3dffbd0a16cf4ef95206ea05283f78908dbfb118f73c83f4951dcc06d77'],
  ffprobe: [`${FFMPEG}/ffprobe-win32-x64.gz`, 'f309e6223ad89d2fe54bccd420a7709b66fd27540674e92309578ed491a43c8d'],
} : {
  node: [`https://nodejs.org/dist/v${NODE}/node-v${NODE}-linux-x64.tar.gz`, '6223aad1a81f9d1e7b682c59d12e2de233f7b4c37475cd40d1c89c42b737ffa8'],
  ffmpeg: [`${FFMPEG}/ffmpeg-linux-x64.gz`, 'bfe8a8fc511530457b528c48d77b5737527b504a3797a9bc4866aeca69c2dffa'],
  ffprobe: [`${FFMPEG}/ffprobe-linux-x64.gz`, '25d9b6ccb05e3d9de9e04e31e2506d8dd7f9f0418981965ac6df12e8d3afd067'],
};
const LICENSE = [`${FFMPEG}/win32-x64.LICENSE`, '8ceb4b9ee5adedde47b31e975c1d90c73ad27b6b165a1dcd80c7c545eb65b903'];

async function get([url, sha256]) {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`${url} : réponse ${res.status}`);
  const bytes = Buffer.from(await res.arrayBuffer());
  const found = crypto.createHash('sha256').update(bytes).digest('hex');
  if (found !== sha256) throw new Error(`${url} : empreinte inattendue ${found}`);
  return bytes;
}
const put = (name, bytes, mode = 0o644) => {
  const file = path.join(out, name);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, bytes, { mode });
};

// 1. The engine: what Git follows, without the tests, what only serves development, and the recorded sounds:
// their licence (Pixabay) forbids handing them out as files. The engine computes its own, see soundFile().
const engine = path.join(out, 'moteur');
const kept = ['packages', 'scripts', 'apps/mcp-server', '.agents/skills', 'schemas', 'examples', 'licenses', 'CREDITS.md', 'LICENSE', 'package.json', 'package-lock.json'];
const files = execFileSync('git', ['ls-files', '-z', ...kept], { cwd: repo, encoding: 'utf8', maxBuffer: 1e8 }).split('\0').filter((f) => f && !/\/sfx\//.test(f) && !/\.test\.\w+$|__pycache__|start-dev|make-package|check-package|next-version|notices|icones|agent-bench|marque-version|regroupe-serveur|cle-mise-a-jour|signe-manifeste/.test(f));
for (const f of files) {
  fs.mkdirSync(path.dirname(path.join(engine, f)), { recursive: true });
  fs.copyFileSync(path.join(repo, f), path.join(engine, f));
}
// 2. Its libraries, those of the lock file.
execFileSync(win ? 'npm.cmd' : 'npm', ['ci', '--omit=dev', '--ignore-scripts=false', '--no-audit', '--no-fund', '--install-links=false', '--workspace', '@motion-studio/mcp-server', '--workspace', '@motion-studio/artistique', '--include-workspace-root'], { cwd: engine, stdio: 'inherit', shell: win });
// Links to our own folders: nothing reads them, and a zip cannot hold them on Windows.
fs.rmSync(path.join(engine, 'node_modules', '@motion-studio'), { recursive: true, force: true });

// The AI server in one file: a slow disk must not make the AI program give up.
const grouped = await groupServer(engine);
console.log(`Serveur de l’IA : ${grouped.files} fichiers en un seul, ${Math.round(grouped.bytes / 1024)} Ko.`);

// 3. The tools.
const tools = path.join(out, 'outils');
const here = process.argv.includes('--tools-here');
if (here) {
  const find = (t) => fs.realpathSync(execFileSync(win ? 'where.exe' : 'which', [t], { encoding: 'utf8' }).split(/\r?\n/)[0]);
  for (const [t, dir] of [['node', 'node'], ['ffmpeg', 'ffmpeg/bin'], ['ffprobe', 'ffmpeg/bin']]) {
    fs.mkdirSync(path.join(tools, dir), { recursive: true });
    fs.copyFileSync(t === 'node' ? process.execPath : find(t), path.join(tools, dir, win ? `${t}.exe` : t));
  }
} else {
  const node = await get(TOOLS.node);
  fs.mkdirSync(path.join(tools, 'node'), { recursive: true });
  const archive = path.join(tools, path.basename(TOOLS.node[0]));
  fs.writeFileSync(archive, node);
  const inside = `node-v${NODE}-${win ? 'win' : 'linux'}-x64`;
  const tar = win ? path.join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe') : 'tar';
  execFileSync(tar, ['-xf', path.basename(archive), '-C', 'node', '--strip-components', '1', win ? `${inside}/node.exe` : `${inside}/bin/node`, `${inside}/LICENSE`], { cwd: tools });
  fs.rmSync(archive);
  for (const t of ['ffmpeg', 'ffprobe']) put(`outils/ffmpeg/bin/${t}${win ? '.exe' : ''}`, zlib.gunzipSync(await get(TOOLS[t])), 0o755);
  put('licences/FFmpeg-GPLv3.txt', await get(LICENSE));
}
// The 3D engine, built with the program and beside it.
const engine3d = win ? 'moteur-3d.exe' : 'moteur-3d';
put(`outils/moteur-3d/${engine3d}`, fs.readFileSync(path.join(path.dirname(program), engine3d)), 0o755);
// The compiler of the MDE language: every film goes through it.
const language = win ? 'mde-lang.exe' : 'mde-lang';
put(`outils/langage/${language}`, fs.readFileSync(path.join(path.dirname(program), language)), 0o755);
// The sound engine (crates/ms-audio): measures, spectrum and mastering of check_sound, analyze_fft and the render.
const audio = win ? 'ms-audio.exe' : 'ms-audio';
put(`outils/audio/${audio}`, fs.readFileSync(path.join(path.dirname(program), audio)), 0o755);
put('licences/Bibliotheques.txt', notices().text);
put('licences/LISEZMOI.txt', `Motion Studio lance ces programmes à part, sans les modifier :

- Node ${NODE} : licence dans outils/node/LICENSE. https://nodejs.org
- FFmpeg ${FFMPEG_VERSION} : GPL version 3, texte dans FFmpeg-GPLv3.txt. Version de ${FFMPEG.replace('/download/', '/tag/')}
  Code source : https://ffmpeg.org/releases/ffmpeg-${FFMPEG_VERSION}.tar.xz
- Chrome Headless Shell : téléchargé chez Google au premier lancement, il n'est pas dans ce paquet.
- Bibliothèques et polices du programme : Bibliotheques.txt.
- Bibliothèques des moteurs : chacune garde sa licence dans moteur/node_modules.
- Bruitages, polices, projets étudiés : moteur/CREDITS.md et moteur/licenses.
`);

// 4. The program and the first words.
fs.copyFileSync(program, path.join(out, win ? 'MotionStudio.exe' : 'MotionStudio'));
if (!win) fs.chmodSync(path.join(out, 'MotionStudio'), 0o755);
fs.copyFileSync(path.join(repo, 'LICENSE'), path.join(out, 'LICENSE.txt'));
put('version.txt', `${here ? 'essai' : value('version') ?? 'essai'}\n`);
put('LISEZMOI.txt', win ? `Motion Studio

1. Ouvre Motion Studio depuis le menu Démarrer.
2. Écris ton idée dans la barre du bas, ou clique sur « Monter une vidéo de moi ».
3. Choisis ton IA dans la page Modèles. Une IA ouverte ailleurs se relie depuis les Réglages.

Fermer la fenêtre n'arrête rien : l'icône reste près de l'heure. « Quitter » arrête tout.

Au premier lancement, le navigateur qui dessine les films est téléchargé (130 Mo, une seule fois).
Tes projets vont dans Vidéos\\Motion Studio. Tu peux choisir un autre dossier dans les Réglages.

Mettre à jour : lance le nouvel installeur, il reconnaît cette version et garde tes films.
Désinstaller : Paramètres de Windows, Applications, ou Desinstaller.exe dans ce dossier.
Journaux : un fichier par utilisation dans %LOCALAPPDATA%\\MotionStudio\\journaux. Des mesures, rien de personnel.
` : `Motion Studio

1. Range ce dossier où tu veux, puis lance ./MotionStudio.
2. Écris ton idée dans la barre du bas, ou clique sur « Monter une vidéo de moi ».
3. Choisis ton IA dans la page Modèles. Une IA ouverte ailleurs se relie depuis les Réglages.

Fermer la fenêtre arrête le programme quand les vidéos en cours sont finies.
Sans écran : ./MotionStudio --headless
Si un navigateur s'ouvre à la place de la fenêtre, il manque sans doute une bibliothèque : sudo apt install libxkbcommon-x11-0

Au premier lancement, le navigateur qui dessine les films est téléchargé (130 Mo, une seule fois).
Tes projets vont dans Vidéos/Motion Studio. Tu peux choisir un autre dossier dans les Réglages.
`.replace(/\n/g, win ? '\r\n' : '\n'));
const total = fs.readdirSync(out, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).reduce((n, e) => n + fs.statSync(path.join(e.parentPath, e.name)).size, 0);
console.log(`${out} : ${files.length} fichiers du moteur, ${Math.round(total / 1e6)} Mo en tout.`);
// 5. The one file: what is above, packed at the end of the installer.
if (win) {
  const beside = (n) => path.join(path.dirname(program), n);
  const level = here ? '3' : '19';
  const version = fs.readFileSync(path.join(out, 'version.txt'), 'utf8').trim();
  execFileSync(beside('emballe.exe'), [beside('MotionStudio-Installer.exe'), out, version, `${out}-Installer.exe`, level], { stdio: 'inherit' });
}
