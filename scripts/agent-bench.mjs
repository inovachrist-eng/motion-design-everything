#!/usr/bin/env node
/**
 * Runs and records the agent benchmarks: benchmarks/agent-benchmark.json (precise tasks, bench-NN)
 * benchmarks/precis-benchmark.json (a full specification, precis-NN) and benchmarks/vague-benchmark.json (a few words, vague-NN).
 * An agent does each task in a fresh session; this tool prepares, counts, checks and compares.
 *
 *   node scripts/agent-bench.mjs prepare <version> <task> [--without-skill | --mcp-only [--package <folder>]]   creates the run folder and its consigne.txt;
 *        --mcp-only: the agent works like any AI connected to Motion Studio, without the code of this repository
 *        --package: the tools are those of a Motion Studio already started on --site: a built one, or this folder with start-dev.ps1; the run lives
 *        outside this repository, in --home, and its bridge pont.mjs knows only that program
 *   node scripts/agent-bench.mjs mcp <run folder> <tool> '<json>'    calls an MCP tool and counts it
 *   node scripts/agent-bench.mjs collect <version> <task> [--tokens N] [--seconds N] [--model NAME]
 *   node scripts/agent-bench.mjs judge <version> [--suite vague] [--against <version>]
 *        copies the sheets to an anonymous folder, with its consigne.txt; with --against, both versions
 *        as A and B in a drawn order, kept in tmp/bench/tirages/<folder>.json
 *   node scripts/agent-bench.mjs calibrate [--films a.mp4,b.mp4 --brief TEXT]
 *        same thing with the films of benchmarks/calibration.json, which the person has already judged,
 *        or with any films made for the same request
 *   node scripts/agent-bench.mjs score <version> <task> '<{"fidelite":15,...}>' [--note TEXT]
 *   node scripts/agent-bench.mjs report <version> [--against <version>]
 *
 * Runs live in tmp/bench (not committed), results in benchmarks/results/<version>.json.
 */
import { execFileSync, spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const readJson = (f) => JSON.parse(fs.readFileSync(f, 'utf8').replace(/^\uFEFF/, ''));
const suite = (name = 'agent') => readJson(path.join(ROOT, `benchmarks/${path.basename(name)}-benchmark.json`));
const suiteOf = (id) => suite(/^(vague|precis)-/.exec(id)?.[1]);
const resultsFile = (version) => path.join(ROOT, 'benchmarks/results', `${version}.json`);
const taskOf = (id) => {
  const t = suiteOf(id).tasks.find((x) => x.id === id);
  if (!t) throw new Error(`Tâche inconnue : ${id}`);
  return t;
};
const runDir = (version, id) => {
  if (!/^[a-z0-9][a-z0-9.-]*$/i.test(version)) throw new Error(`Nom de version refusé : ${version}`);
  const link = path.join(ROOT, 'tmp/bench', version, `${id}.lien`);
  return fs.existsSync(link) ? fs.readFileSync(link, 'utf8') : path.join(ROOT, 'tmp/bench', version, id);
};
const sha = (f) => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');
const git = (...a) => execFileSync('git', a, { cwd: ROOT, encoding: 'utf8' }).trim();
/** A task may take its files from an older one. */
const inputsOf = (id) => path.join(ROOT, 'benchmarks/inputs', taskOf(id).from ?? id);
/** Files changed outside the run folder, with their content: an agent must leave the engine alone. */
const repoState = () => {
  const names = git('-c', 'core.quotepath=off', 'status', '--porcelain', '-uall').split('\n').map((l) => l.trim().replace(/^\S+\s+/, '')).filter(Boolean);
  return Object.fromEntries(names.filter((n) => !/__pycache__|^benchmarks\/results\//.test(n)).map((n) => [n, fs.existsSync(path.join(ROOT, n)) ? sha(path.join(ROOT, n)) : 'absent']));
};

/** The specification, as a person would write it. */
function specification(d) {
  if (!d) return [];
  const list = (title, lines) => ['', title, ...lines.map((l) => `- ${l}`)];
  return ['', `But : ${d.but}`, `Public : ${d.public}`, `Ce qu'on doit ressentir : ${d.ressenti}`,
    ...list('Déroulé, à un quart de seconde près :', d.deroule.map((s) => `${s.de} à ${s.a} s${s.voix ? `, ${s.voix}` : ''} : ${s.image}`)),
    ...list('Style :', d.style), ...list('Textes à l\'écran, au mot près :', d.textes), ...list('Interdits :', d.interdits)];
}

/** The person only has an AI and the program: the MCP tools must be enough. */
function mcpPrompt(task, dir, built) {
  const rel = (built ? dir : path.relative(ROOT, dir)).replaceAll('\\', '/');
  const call = built ? `node "${rel}/pont.mjs"` : `node scripts/agent-bench.mjs mcp ${rel}`;
  return [
    'Tu es connecté à Motion Studio, un logiciel qui fabrique des films, par son serveur MCP. Tu n\'as pas son code.',
    '', `Tâche : ${task.brief}`, ...specification(task.demand), '', 'Critères de réussite :', ...task.successCriteria.map((c) => `- ${c}`),
    '', ...(task.inputs.length ? [`Fichiers fournis : ${task.inputs.map((f) => path.join(dir, 'entree', f).replaceAll('\\', '/')).join(', ')}.`] : []),
    'Livre le film fini en production, dans le projet que tu crées.',
    '', 'Règles :',
    '- Tes seuls moyens sont les outils MCP. Ici on les appelle par ce pont' + (built ? '' : ', depuis la racine du dépôt') + ' :',
    `  ${call} list                      le mode d'emploi du serveur et la liste des outils`,
    `  ${call} list '["project_write"]'  les arguments exacts des outils nommés`,
    `  ${call} <outil> @${rel}/args.json --images ${rel}/vues   appelle un outil ; les images reçues sont écrites dans vues/, ouvre-les avec Read`,
    `- N'ouvre aucun autre fichier de l'ordinateur que ceux de ${rel} : ni le dépôt, ni ses skills, ni ses guides, ni Git. Le serveur te donne ce qu'il faut. S'il te manque quelque chose, dis-le dans ta réponse au lieu d'aller lire le code.`,
    '- Aucun autre programme : ni moteur, ni FFmpeg, ni navigateur lancés à la main. Ne télécharge rien et ne lance aucun autre agent.',
    '- Personne ne répondra à une question : décide.',
    '- L\'ordinateur est lent : un seul rendu à la fois.',
    '- Regarde ton résultat avant de finir. Réponds en huit lignes au plus : le chemin du film, ce qui reste imparfait, et ce qui a manqué ou gêné dans les outils MCP.',
  ].join('\n');
}

export function promptOf(task, dir, { withoutSkill = false, mcpOnly = false, built } = {}) {
  if (mcpOnly) return mcpPrompt(task, dir, built);
  const rel = path.relative(ROOT, dir).replaceAll('\\', '/');
  const out = task.checks.film ? ['film.mp4 : le film, en 1920x1080', 'le projet qui a servi à le rendre'] : [];
  if (task.checks.project) out.push(`${task.checks.project} : le projet corrigé`);
  if (task.checks.srt) out.push('film.srt : les sous-titres');
  if (task.checks.page) out.push('index.html : la page, qui s\'ouvre directement dans un navigateur, avec ses fichiers à côté');
  const library = suiteOf(task.id).library;
  return [
    `Tu travailles dans le dépôt ${ROOT.replaceAll('\\', '/')}, qui contient MDE, un moteur de motion design.`,
    withoutSkill
      ? 'Travaille sans skill : n\'en appelle aucun et n\'ouvre ni .agents/skills, ni .claude, ni VISION.md, ni les anciens résumés de l\'utilisateur. README.md et les en-têtes de scripts/ expliquent les outils.'
      : 'Avant de commencer, lis .agents/skills/mde/SKILL.md, puis seulement ce qu\'il te dit de lire.',
    '', `Tâche : ${task.brief}`, ...specification(task.demand),
    ...(task.successCriteria.length ? ['', 'Critères de réussite :', ...task.successCriteria.map((c) => `- ${c}`)] : []),
    '', ...(task.inputs.length ? [`Fichiers fournis dans ${rel}/entree : ${task.inputs.join(', ')}. Ne les modifie pas.`] : []),
    ...(library ? [`Vidéos et photos libres déjà téléchargées, avec leur fiche .media.json : ${library.join(', ')}. Copie ce qui te sert.`] : []),
    `Livre dans ${rel}/sortie :`, ...out.map((o) => `- ${o}`),
    '', 'Règles :',
    `- Pour un outil MCP de MDE, passe toujours par : node scripts/agent-bench.mjs mcp ${rel} <outil> '<arguments json>'`,
    `- Le projet est le dossier ${path.join(dir, 'sortie').replaceAll('\\', '/')} : donne ce chemin comme project_id aux outils atelier_*.`,
    `- Personne ne répondra à une question : décide.`,
    `- Écris uniquement dans ${rel}. Ne modifie ni le moteur, ni les skills, ni Git.`,
    `- N'ouvre pas entrainement/${library ? ' (sauf les médias cités)' : ''}, docs/archives/, benchmarks/ ni les autres dossiers de tmp/bench.`,
    '- Ne télécharge rien et ne lance aucun autre agent.',
    '- L\'ordinateur est lent et a 8 Go de mémoire : lance un seul rendu à la fois.',
    '- Regarde ton résultat avant de finir. Réponds en cinq lignes au plus : ce qui est livré et ce qui reste imparfait.',
  ].join('\n');
}

function prepare(version, id, options) {
  const task = taskOf(id);
  if (options.built) {
    const home = path.resolve(options.home ?? '');
    if (!options.home || !path.relative(ROOT, home).startsWith('..') && !path.isAbsolute(path.relative(ROOT, home))) throw new Error('--home : un dossier hors du dépôt est attendu.');
    const link = path.join(ROOT, 'tmp/bench', version, `${id}.lien`);
    if (fs.existsSync(link)) throw new Error(`${link} existe déjà : choisir un autre nom de version.`);
    fs.mkdirSync(path.dirname(link), { recursive: true });
    fs.writeFileSync(link, path.join(home, version, id));
  }
  const dir = runDir(version, id);
  if (fs.existsSync(dir)) throw new Error(`${dir} existe déjà : choisir un autre nom de version ou retirer ce dossier.`);
  const from = inputsOf(id);
  for (const f of task.inputs) if (!fs.existsSync(path.join(from, f))) throw new Error(`Entrée manquante : ${id}/${f}`);
  fs.mkdirSync(path.join(dir, 'entree'), { recursive: true });
  fs.mkdirSync(path.join(dir, 'sortie'));
  for (const f of task.inputs) fs.copyFileSync(path.join(from, f), path.join(dir, 'entree', f));
  fs.writeFileSync(path.join(dir, 'depart.json'), JSON.stringify({ commit: git('rev-parse', 'HEAD'), startedAt: new Date().toISOString(), repo: repoState() }, null, 1));
  fs.writeFileSync(path.join(dir, 'consigne.txt'), `${promptOf(task, dir, options)}\n`);
  if (options.built) fs.writeFileSync(path.join(dir, 'pont.mjs'), bridge(path.resolve(options.built), options.site ?? 'http://127.0.0.1:4801'));
  console.log(`Donner à une session neuve : « Lis et suis ${(options.built ? dir : path.relative(ROOT, dir)).replaceAll('\\', '/')}/consigne.txt »`);
}

/** Calls the server of the built program with the Node of that program, and counts. Nothing of this repository is used. */
const bridge = (home, site) => {
  const own = path.join(home, 'outils/node', process.platform === 'win32' ? 'node.exe' : 'node');
  const [node, engine] = fs.existsSync(own) ? [own, path.join(home, 'moteur')] : [process.execPath, home];
  return `// Appelle un outil MCP de Motion Studio : node pont.mjs <outil> '<json>' ou @fichier.json [--images <dossier>]
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
const here = import.meta.dirname;
const started = Date.now();
const r = spawnSync(${JSON.stringify(node)}, [${JSON.stringify(path.join(engine, 'apps/mcp-server/call.mjs'))}, ...process.argv.slice(2)],
  { cwd: here, encoding: 'utf8', maxBuffer: 1e8, env: { ...process.env, MOTION_STUDIO_API_URL: ${JSON.stringify(site)} } });
process.stdout.write(r.stdout ?? '');
process.stderr.write(r.stderr ?? '');
fs.appendFileSync(path.join(here, 'mcp.jsonl'), JSON.stringify({ tool: process.argv[2], ok: r.status === 0, seconds: (Date.now() - started) / 1000, args: String(process.argv[3] ?? '').slice(0, 200), received: r.stdout?.length ?? 0 }) + '\\n');
process.exitCode = r.status ?? 1;
`;
};

function mcp(dir, tool, json = '{}', ...rest) {
  const abs = path.resolve(ROOT, dir);
  if (!fs.existsSync(path.join(abs, 'depart.json'))) throw new Error(`Dossier d'essai inconnu : ${dir}`);
  const started = Date.now();
  const r = spawnSync(process.execPath, [path.join(ROOT, 'apps/mcp-server/call.mjs'), tool, json, ...rest], { cwd: ROOT, stdio: 'inherit' });
  fs.appendFileSync(path.join(abs, 'mcp.jsonl'), `${JSON.stringify({ tool, ok: r.status === 0, seconds: (Date.now() - started) / 1000 })}\n`);
  process.exitCode = r.status ?? 1;
}

const scenesOf = (p) => p.scenes ?? (p.chapters ?? []).flatMap((c) => c.scenes ?? []);
const words = (s) => String(s).replace(/<[^>]*>/g, ' ').replace(/&nbsp;|\u00a0|\u202f/g, ' ').replace(/\s+/g, ' ').trim();
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

/** Checks a machine can decide. What needs an eye goes to the judges. */
export function projectChecks(checks, before, after) {
  const out = {};
  const { onlyChange: o, keepOtherScenes: k } = checks;
  if (o) {
    const s = scenesOf(after).find((x) => x.id === o.sceneId);
    out.demandedValue = s?.[o.field] === o.value;
    const expected = structuredClone(before);
    scenesOf(expected).find((x) => x.id === o.sceneId)[o.field] = o.value;
    out.nothingElseChanged = same(expected, after);
  }
  if (k) {
    const others = (p) => scenesOf(p).filter((x) => x.id !== k);
    out.otherScenesKept = same(others(before), others(after));
  }
  if (checks.keepWords) {
    const text = (p) => { const s = scenesOf(p).find((x) => x.id === k); return words(`${s?.title ?? ''} ${s?.customHtml ?? ''}`); };
    out.wordsKept = text(before) === text(after);
  }
  return out;
}

/** The project the film was made from: the newest JSON of the output folder that declares an MDE format. */
function findProject(out, name) {
  if (name) return fs.existsSync(path.join(out, name)) ? path.join(out, name) : null;
  const all = fs.readdirSync(out, { recursive: true }).map(String).filter((f) => f.endsWith('.json')).map((f) => path.join(out, f));
  const mde = all.filter((f) => { try { const p = readJson(f); return /^mde\//.test(p.$schema ?? '') && (p.scenes || p.acts || p.chapters); } catch { return false; } });
  return mde.sort((a, b) => fs.statSync(b).mtimeMs - fs.statSync(a).mtimeMs)[0] ?? null;
}

function validationErrors(project) {
  const modern = /^mde\/v(8|9|\d\d)/.test(readJson(project).$schema);
  const args = modern ? ['scripts/mde8.mjs', 'check', project, '--json'] : ['scripts/validate-mde.mjs', '--spec', project, '--json-diagnostics'];
  const r = spawnSync(process.execPath, ['--experimental-strip-types', '--no-warnings', ...args], { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 28 });
  try {
    const j = JSON.parse(r.stdout);
    return j.errorCount ?? j.diagnostics.filter((d) => d.severity === 'error').length;
  } catch { return null; }
}

function audit(film) {
  const r = spawnSync(process.execPath, ['--experimental-strip-types', '--no-warnings', 'scripts/audit-mp4.mjs', '--mp4', film], { cwd: ROOT, encoding: 'utf8' });
  const p = JSON.parse(execFileSync('ffprobe', ['-v', 'error', '-show_entries', 'format=duration:stream=codec_type,width,height', '-of', 'json', film], { encoding: 'utf8' }));
  const video = p.streams.find((s) => s.codec_type === 'video');
  return { seconds: Number(p.format.duration), width: video?.width, height: video?.height, audio: p.streams.some((s) => s.codec_type === 'audio'), auditExit: r.status };
}

/** Opens the page on a computer and on a phone: pictures from top to bottom, script errors, sideways scroll, weight. */
async function openPage(dir) {
  const { chromium } = await import('playwright-core');
  const { findChrome } = await import('../packages/mde-stage/src/node/chrome.ts');
  const browser = await chromium.launch({ executablePath: findChrome() });
  const found = { errors: [], brokenFiles: [], sidewaysScroll: [], kilobytes: 0 };
  try {
    for (const [name, width, height] of [['ordinateur', 1440, 900], ['telephone', 390, 844]]) {
      const page = await browser.newPage({ viewport: { width, height } });
      page.on('pageerror', (e) => found.errors.push(`${name} : ${e.message}`));
      page.on('requestfailed', (q) => found.brokenFiles.push(q.url().slice(0, 200)));
      await page.goto(pathToFileURL(path.join(dir, 'sortie/index.html')).href, { waitUntil: 'load' });
      await page.waitForTimeout(1500);
      await page.screenshot({ path: path.join(dir, `page-${name}-debut.jpg`), quality: 80, type: 'jpeg' });
      // Scroll like a reader, so what appears on scroll has appeared.
      const tall = await page.evaluate(() => document.documentElement.scrollHeight);
      for (let y = 0; y < Math.min(tall, 20000); y += height * 0.6) { await page.mouse.wheel(0, height * 0.6); await page.waitForTimeout(200); }
      if (await page.evaluate(() => document.documentElement.scrollWidth > innerWidth + 1)) found.sidewaysScroll.push(name);
      await page.evaluate(() => scrollTo(0, 0));
      await page.waitForTimeout(600);
      await page.screenshot({ path: path.join(dir, `page-${name}.jpg`), quality: 75, type: 'jpeg', fullPage: true });
      await page.close();
    }
  } finally { await browser.close(); }
  found.brokenFiles = [...new Set(found.brokenFiles)];
  const files = fs.readdirSync(path.join(dir, 'sortie'), { recursive: true }).map((f) => fs.statSync(path.join(dir, 'sortie', String(f)))).filter((f) => f.isFile());
  found.kilobytes = Math.round(files.reduce((a, f) => a + f.size, 0) / 1024);
  return found;
}

/** Two sheets: twelve moments over the film, then twelve frames a quarter of a second apart around its middle. */
function sheets(dir, film = path.join(dir, 'sortie/film.mp4')) {
  if (!fs.existsSync(film)) return [];
  const d = audit(film).seconds;
  // One seek per picture: a rate filter drops or doubles the last one.
  const draw = (name, times) => {
    const out = path.join(dir, name);
    const pictures = times.map((_, i) => `[${i}:v]scale=640:360,setsar=1[p${i}]`).join(';');
    const layout = times.map((_, i) => `${(i % 3) * 646}_${Math.floor(i / 3) * 366}`).join('|');
    execFileSync('ffmpeg', ['-v', 'error', '-y', ...times.flatMap((t) => ['-ss', t.toFixed(3), '-t', '0.2', '-i', film]), '-filter_complex', `${pictures};${times.map((_, i) => `[p${i}]`).join('')}xstack=inputs=${times.length}:layout=${layout}:fill=white`, '-frames:v', '1', '-q:v', '3', out]);
    return out;
  };
  const twelve = Array.from({ length: 12 }, (_, i) => i);
  return [draw('planche-film.jpg', twelve.map((i) => (d * (i + 0.5)) / 12)), draw('planche-mouvement.jpg', twelve.map((i) => Math.max(0, d / 2 - 1.5) + i * 0.25))];
}

/** What a judge looks at for one run. */
const views = (dir) => (fs.existsSync(path.join(dir, 'sortie/film.mp4')) ? (sheets(dir), ['planche-film', 'planche-mouvement']) : ['page-ordinateur-debut', 'page-ordinateur', 'page-telephone-debut', 'page-telephone'])
  .filter((n) => fs.existsSync(path.join(dir, `${n}.jpg`)));

/** What every judge reads first. */
const rules = (g, versions) => [
    `Tu notes des travaux d'après des images. ${g.instructions}`,
    'planche-film montre douze moments du film, de gauche à droite puis de haut en bas. planche-mouvement montre douze images prises toutes les 0,25 s autour du milieu. page-…-debut montre l\'écran à l\'arrivée, page-… la page entière.',
    'Le son ne se voit pas : ne le note pas. N\'ouvre aucun autre fichier du dépôt, ne modifie rien et ne lance aucun autre agent.',
    ...(versions ? [`Chaque tâche a plusieurs versions (${versions}), tirées au sort. Note chacune pour elle-même.`] : []),
    '', 'Échelle de chaque critère, toute valeur entière de 0 à 20 est permise :', ...Object.entries(g.scale).map(([k, v]) => `- ${k} : ${v}`),
    '', 'Critères :', ...g.criteria.map((c) => `- ${c.id} : ${c.label}`),
    '', `Réponds seulement par une ligne par travail, sans autre texte : <nom> <JSON des cinq notes${g.corrections ? `, et "corrections" : ${g.corrections}` : ''}> <défaut principal en une phrase>`, '',
];

/** The key stays out of the judges' folder. */
function hand(dir, text, drawn) {
  fs.writeFileSync(path.join(dir, 'consigne.txt'), text.join('\n'));
  if (drawn) {
    const key = path.join(ROOT, 'tmp/bench/tirages', `${path.basename(dir)}.json`);
    fs.mkdirSync(path.dirname(key), { recursive: true });
    fs.writeFileSync(key, JSON.stringify(drawn, null, 1));
  }
  console.log(`Donner à chaque juge : « Lis et suis ${path.relative(ROOT, dir).replaceAll('\\', '/')}/consigne.txt »`);
}
const judgeDir = () => path.join(ROOT, 'tmp/bench-juges', crypto.randomBytes(4).toString('hex'));

/** Films the person has already judged: a judge that ranks them otherwise is not to be trusted. */
function calibrate({ films, brief }) {
  const dir = judgeDir();
  const text = rules(suite('vague').visualGrid, 'A, B, C…');
  const drawn = {};
  fs.mkdirSync(dir, { recursive: true });
  const sets = films ? [{ id: 'film', brief, films: Object.fromEntries(films.split(',').map((f) => [f, f])) }] : readJson(path.join(ROOT, 'benchmarks/calibration.json')).sets;
  for (const set of sets) {
    const order = Object.keys(set.films).map((v) => [crypto.randomInt(1e9), v]).sort((a, b) => a[0] - b[0]).map(([, v]) => v);
    order.forEach((v, i) => {
      const label = `${set.id}-${'ABCDEFGH'[i]}`;
      drawn[label] = v;
      for (const f of sheets(dir, path.join(ROOT, set.films[v]))) fs.renameSync(f, path.join(dir, `${label}-${path.basename(f)}`));
    });
    text.push(`${set.id} : ${set.brief}`, '');
  }
  hand(dir, text, drawn);
}

/** Judges must not know which version made the work: the folder name says nothing, and A or B is drawn for each task. */
function judge(version, { suiteName, against }) {
  const { visualGrid: g, tasks } = suite(suiteName);
  const dir = judgeDir();
  const text = rules(g, against && 'A et B');
  fs.mkdirSync(dir, { recursive: true });
  const drawn = {};
  for (const t of tasks) {
    const versions = against ? (crypto.randomInt(2) ? [version, against] : [against, version]) : [version];
    const seen = versions.map((v) => [v, runDir(v, t.id)]).map(([v, from]) => [v, from, fs.existsSync(from) ? views(from) : []]);
    if (seen.some(([, , list]) => !list.length)) continue;
    seen.forEach(([v, from, list], i) => {
      const label = against ? `${t.id}-${'AB'[i]}` : t.id;
      drawn[label] = v;
      for (const n of list) fs.copyFileSync(path.join(from, `${n}.jpg`), path.join(dir, `${label}-${n}.jpg`));
    });
    text.push(`${t.id} : ${t.brief}`, ...specification(t.demand), ...t.successCriteria.map((c) => `- ${c}`), '');
  }
  hand(dir, text, against && drawn);
}

function save(version, id, change) {
  const file = resultsFile(version);
  const all = fs.existsSync(file) ? readJson(file) : { version, suiteVersion: suiteOf(id).version, commit: null, summary: {}, tasks: {} };
  all.tasks[id] = { ...all.tasks[id], ...change(all.tasks[id] ?? {}) };
  all.commit = all.tasks[id].commit ?? all.commit;
  all.summary = summary(all.tasks);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, `${JSON.stringify(all, null, 2)}\n`);
  return all.tasks[id];
}

/** Scripts an agent wrote for its film alone: each one points to a tool MDE lacks. */
const oneOffScripts = (dir) => fs.readdirSync(dir, { recursive: true }).map(String).filter((f) => /\.(py|mjs|cjs|js|ts|sh|ps1)$/.test(f) && !/^entree[\\/]|node_modules/.test(f)).length;

const mean = (list) => { const v = list.filter((x) => typeof x === 'number'); return v.length ? Math.round((v.reduce((a, b) => a + b, 0) / v.length) * 10) / 10 : null; };
export function summary(tasks) {
  const t = Object.values(tasks);
  return { tasks: t.length, successRate: t.length ? Math.round((t.filter((x) => x.success).length / t.length) * 100) / 100 : null,
    ...Object.fromEntries(['validationErrors', 'mcpCalls', 'tokensUsed', 'durationSec', 'visualScore', 'corrections', 'oneOffScripts'].map((m) => [m, mean(t.map((x) => x[m]))])) };
}

async function collect(version, id, opt) {
  const task = taskOf(id);
  const dir = runDir(version, id);
  const start = readJson(path.join(dir, 'depart.json'));
  const out = path.join(dir, 'sortie');
  const checks = {};
  const unmeasured = {};
  checks.inputsKept = task.inputs.every((f) => fs.existsSync(path.join(dir, 'entree', f)) && sha(path.join(dir, 'entree', f)) === sha(path.join(inputsOf(id), f)));
  const now = repoState();
  const touched = [...new Set([...Object.keys(now), ...Object.keys(start.repo)])].filter((f) => now[f] !== start.repo[f]);
  checks.repoUntouched = touched.length === 0 && git('rev-parse', 'HEAD') === start.commit;
  const film = path.join(out, 'film.mp4');
  let measured = null;
  if (task.checks.film) {
    checks.filmDelivered = fs.existsSync(film);
    if (checks.filmDelivered) {
      measured = audit(film);
      checks.fullHd = measured.width === 1920 && measured.height === 1080;
      checks.durationInRange = measured.seconds >= task.checks.durationSec[0] && measured.seconds <= task.checks.durationSec[1];
      if (task.checks.audio) checks.hasAudio = measured.audio;
    }
  }
  let page = null;
  if (task.checks.page) {
    checks.pageDelivered = fs.existsSync(path.join(out, 'index.html'));
    if (checks.pageDelivered) {
      page = await openPage(dir);
      checks.pageWithoutErrors = !page.errors.length && !page.brokenFiles.length;
      checks.fitsPhone = !page.sidewaysScroll.length;
    }
  }
  if (task.checks.srt) checks.subtitles = fs.existsSync(path.join(out, 'film.srt')) && /\d\d:\d\d:\d\d,\d{3} --> /.test(fs.readFileSync(path.join(out, 'film.srt'), 'utf8'));
  const project = findProject(out, task.checks.project);
  if (!task.checks.page) checks.projectDelivered = Boolean(project);
  if (project && task.checks.project) Object.assign(checks, projectChecks(task.checks, readJson(path.join(ROOT, 'benchmarks/inputs', id, task.checks.project)), readJson(project)));
  const errors = project ? validationErrors(project) : null;
  if (errors === null) unmeasured.validationErrors = project ? 'Le validateur n\'a pas rendu de réponse lisible.' : 'Aucun projet livré.';
  if (opt.tokens === undefined) unmeasured.tokensUsed = 'L\'application n\'a pas donné ce chiffre.';
  if (opt.seconds === undefined) unmeasured.durationSec = 'L\'application n\'a pas donné ce chiffre.';
  if (!task.checks.film && !task.checks.page) unmeasured.visualScore = 'Tâche d\'édition, sans film à regarder.';
  const log = path.join(dir, 'mcp.jsonl');
  const calls = fs.existsSync(log) ? fs.readFileSync(log, 'utf8').trim().split('\n').map((l) => JSON.parse(l)) : [];
  const base = errors !== null && id === 'bench-09' ? validationErrors(path.join(ROOT, 'benchmarks/inputs', id, task.checks.project)) : undefined;
  const saved = save(version, id, (old) => ({
    success: Object.values(checks).every(Boolean), checks, touched: touched.length ? touched : undefined,
    validationErrors: base === undefined ? errors : Math.max(0, errors - base), ...(base !== undefined ? { validationErrorsAtStart: base } : {}), oneOffScripts: oneOffScripts(dir),
    mcpCalls: calls.length, mcpFailures: calls.filter((c) => !c.ok).length, mcpWithinLimit: calls.length <= task.maxMcpCalls,
    tokensUsed: opt.tokens ?? null, durationSec: opt.seconds ?? null, visualScore: old.visualScore ?? null,
    film: measured, ...(page ? { page } : {}), format: project ? readJson(project).$schema : null, model: opt.model ?? null, commit: start.commit, unmeasured, judges: old.judges ?? [],
  }));
  sheets(dir);
  console.log(JSON.stringify(saved, null, 1));
}

function score(version, id, json, note) {
  const grid = suiteOf(id).visualGrid.criteria.map((c) => c.id);
  const s = JSON.parse(json);
  for (const g of grid) if (!(Number.isFinite(s[g]) && s[g] >= 0 && s[g] <= 20)) throw new Error(`Note attendue de 0 à 20 pour : ${g}`);
  const total = grid.reduce((a, g) => a + s[g], 0);
  const saved = save(version, id, (old) => {
    const judges = [...(old.judges ?? []), { ...Object.fromEntries(grid.map((g) => [g, s[g]])), total, ...(Number.isFinite(s.corrections) ? { corrections: s.corrections } : {}), ...(note ? { note } : {}) }];
    return { judges, visualScore: mean(judges.map((j) => j.total)), ...(judges.some((j) => j.corrections !== undefined) ? { corrections: mean(judges.map((j) => j.corrections)) } : {}), oneOffScripts: oneOffScripts(runDir(version, id)) };
  });
  console.log(`${id} : ${saved.visualScore}/100 (${saved.judges.length} juge(s))`);
}

function report(version, against) {
  const a = readJson(resultsFile(version));
  const b = against ? readJson(resultsFile(against)) : null;
  if (b && b.suiteVersion !== a.suiteVersion) throw new Error('Les deux résultats viennent de versions différentes du benchmark : ils ne se comparent pas.');
  const cols = ['success', 'validationErrors', 'mcpCalls', 'tokensUsed', 'durationSec', 'visualScore', ...(Object.values(a.tasks).some((t) => t.corrections !== undefined) ? ['corrections'] : []), 'oneOffScripts'];
  const show = (v) => (v === null || v === undefined ? 'non mesuré' : v === true ? 'oui' : v === false ? 'non' : String(v));
  console.log(`| Tâche | ${cols.join(' | ')} |\n| --- |${cols.map(() => ' --- |').join('')}`);
  for (const id of Object.keys(a.tasks).sort()) console.log(`| ${id} | ${cols.map((c) => (b ? `${show(b.tasks[id]?.[c])} → ` : '') + show(a.tasks[id][c])).join(' | ')} |`);
  console.log(`\n${version} : ${JSON.stringify(a.summary)}`);
  if (b) console.log(`${against} : ${JSON.stringify(b.summary)}`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [cmd, a, b, ...rest] = process.argv.slice(2);
  const opt = (n) => (process.argv.includes(`--${n}`) ? process.argv[process.argv.indexOf(`--${n}`) + 1] : undefined);
  const num = (n) => { const v = opt(n); if (v === undefined) return undefined; if (!Number.isFinite(Number(v))) throw new Error(`Nombre attendu pour --${n}`); return Number(v); };
  try {
    if (cmd === 'prepare' && b) prepare(a, b, { withoutSkill: process.argv.includes('--without-skill'), mcpOnly: process.argv.includes('--mcp-only') || Boolean(opt('package')), built: opt('package'), home: opt('home'), site: opt('site') });
    else if (cmd === 'mcp' && b) mcp(a, b, ...rest);
    else if (cmd === 'collect' && b) await collect(a, b, { tokens: num('tokens'), seconds: num('seconds'), model: opt('model') });
    else if (cmd === 'calibrate') calibrate({ films: opt('films'), brief: opt('brief') });
    else if (cmd === 'judge' && a) judge(a, { suiteName: opt('suite'), against: opt('against') });
    else if (cmd === 'score' && b && rest[0]) score(a, b, rest[0], opt('note'));
    else if (cmd === 'report' && a) report(a, opt('against'));
    else { console.error('Usage : agent-bench.mjs prepare|mcp|collect|judge|calibrate|score|report (voir le début du fichier)'); process.exitCode = 2; }
  } catch (e) { console.error(e.message); process.exitCode = 2; }
}
