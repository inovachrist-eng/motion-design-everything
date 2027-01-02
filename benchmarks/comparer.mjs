#!/usr/bin/env node
/**
 * Puts one run beside the measure of 28 December (baseline/<scenario>/mesures.json), in a table that git, a log
 * and a person can read. It reads the base written by mesure.mjs and, if given, the last line of `claude -p
 * --output-format stream-json` (Claude Code's own count of cost and turns). It changes nothing.
 *   node benchmarks/comparer.mjs <id> [--sortie <stream.jsonl>] [--md <fichier.md>] [--json <fichier.json>]
 * BENCH_DB says which base, as for mesure.mjs.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { open, report } from './mesure.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
// The rule of the plan (README, part 3): under 20 %, a difference is not called a gain.
const SEUIL = 0.2;

/** The numbers of one run, from the base. null when the base has nothing to say. */
export function chiffres(db, id) {
  const r = report(db, id);
  const first = db.prepare('SELECT entree + cache_ecrit + cache_lu n FROM tokens WHERE essai = ? ORDER BY moment, reponse LIMIT 1').get(id);
  const calls = db.prepare('SELECT outil, erreur FROM outils WHERE essai = ?').all(id);
  const count = (re, error) => calls.filter((c) => re.test(c.outil) && (error === undefined || c.erreur === error)).length;
  const value = (nom) => db.prepare('SELECT valeur FROM mesures WHERE essai = ? AND nom = ?').get(id, nom)?.valeur ?? null;
  return {
    minutes: r.minutes,
    reponses: r.tokens.reponses,
    entree: r.tokens.entree,
    cache_ecrit: r.tokens.cache_ecrit,
    cache_lu: r.tokens.cache_lu,
    sortie: r.tokens.sortie,
    contexte_depart: first?.n ?? null,
    pic_contexte: r.tokens.pic_contexte,
    compactions: r.compactions,
    appels_outils: calls.length,
    appels_rates: calls.filter((c) => c.erreur).length,
    apercus: count(/(project|film)_preview$/),
    apercus_rates: count(/(project|film)_preview$/, 1),
    ecritures_film: count(/project_write$/),
    ecritures_refusees: count(/project_write$/, 1),
    ram_moyenne_mo: r.machine.ram_moyenne_mo,
    ram_pic_mo: r.machine.ram_pic_mo,
    cpu_moyen: r.machine.cpu_moyen,
    rendu_secondes: value('rendu_secondes'),
    video_secondes: value('video_secondes'),
    video_mo: value('video_mo'),
  };
}

/** Claude Code's last line: its own count of turns and cost. Nothing if the file is missing. */
export function fin(file) {
  if (!file || !fs.existsSync(file)) return {};
  const last = fs.readFileSync(file, 'utf8').trim().split('\n').reverse().map((l) => { try { return JSON.parse(l); } catch { return undefined; } }).find((o) => o?.type === 'result');
  return last ? { cout_usd: last.total_cost_usd ?? null, tours: last.num_turns ?? null, minutes_claude: last.duration_ms ? +(last.duration_ms / 60000).toFixed(1) : null, fin: last.subtype ?? null } : {};
}

// What can be compared: the same model and the same subject. What depends on the computer is shown, never judged.
const LIGNES = [
  ['minutes', 'Durée (min)', 'agent'],
  ['cache_lu', 'Tokens lus en cache', 'agent'],
  ['cache_ecrit', 'Tokens écrits en cache', 'agent'],
  ['entree', 'Tokens d’entrée hors cache', 'agent'],
  ['sortie', 'Tokens produits', 'agent'],
  ['contexte_depart', 'Contexte au départ', 'agent'],
  ['pic_contexte', 'Contexte au plus haut', 'agent'],
  ['compactions', 'Compactions', 'agent'],
  ['appels_outils', 'Appels d’outils', 'agent'],
  ['appels_rates', 'Appels ratés', 'agent'],
  ['apercus', 'Aperçus demandés', 'agent'],
  ['apercus_rates', 'Aperçus ratés', 'agent'],
  ['ecritures_film', 'Écritures du film', 'agent'],
  ['ecritures_refusees', 'Écritures refusées par le langage', 'agent'],
  ['rendu_secondes', 'Rendu de la vidéo (s)', 'machine'],
  ['video_secondes', 'Durée de la vidéo (s)', 'film'],
  ['video_mo', 'Taille de la vidéo (Mo)', 'film'],
  ['ram_moyenne_mo', 'Mémoire moyenne (Mo)', 'machine'],
  ['ram_pic_mo', 'Mémoire au plus haut (Mo)', 'machine'],
];

const fmt = (v) => (v === null || v === undefined ? '—' : typeof v === 'number' ? v.toLocaleString('fr-FR') : String(v));

/** One line per measure: the two values, the difference, and whether it may be called a gain. */
export function comparer(avant, apres) {
  return LIGNES.map(([cle, nom, genre]) => {
    const a = avant[cle] ?? null, b = apres[cle] ?? null;
    let ecart = null, verdict = '';
    if (a !== null && b !== null && a !== 0) {
      ecart = (b - a) / a;
      if (genre === 'machine') verdict = 'autre machine : pas comparable';
      else if (genre === 'film') verdict = '';
      else if (Math.abs(ecart) < SEUIL) verdict = 'moins de 20 % : pas un gain';
      else verdict = ecart < 0 ? 'baisse de plus de 20 %' : 'hausse de plus de 20 %';
    } else if (a === null && b !== null) verdict = 'pas mesuré le 28 décembre';
    return { cle, nom, avant: a, apres: b, ecart, verdict };
  });
}

export function markdown(base, apres, extra, lignes, id) {
  const out = [
    `## ${id} contre la mesure du ${base.date}`,
    '',
    `Avant : ${base.version}, ${base.modele}, ${base.machine}, ${base.facturation}. ${base.intervention}`,
    `Cet essai : ${extra.version ?? '?'}, ${extra.modele ?? '?'}, ${extra.machine ?? 'GitHub Actions'}.`,
    '',
    '| Mesure | 28 décembre | Cet essai | Écart | Lecture |',
    '| --- | --- | --- | --- | --- |',
    ...lignes.map((l) => `| ${l.nom} | ${fmt(l.avant)} | ${fmt(l.apres)} | ${l.ecart === null ? '—' : `${l.ecart > 0 ? '+' : ''}${Math.round(l.ecart * 100)} %`} | ${l.verdict} |`),
    '',
  ];
  if (extra.cout_usd !== undefined) out.push(`Claude Code : ${fmt(extra.tours)} tours, ${fmt(extra.minutes_claude)} min, coût calculé ${extra.cout_usd === null ? '—' : `${extra.cout_usd.toFixed(2)} $`} (${extra.fin ?? 'fin inconnue'}).`, '');
  out.push('Un seul essai de chaque côté : le hasard du modèle peut à lui seul faire un écart. Les lignes « machine » dépendent de l’ordinateur, pas de MDE.');
  return `${out.join('\n')}\n`;
}

async function main(argv) {
  const [id] = argv;
  const opt = (n) => { const i = argv.indexOf(`--${n}`); return i > 0 ? argv[i + 1] : undefined; };
  if (!id) { console.error('Usage : comparer.mjs <essai> [--sortie <stream.jsonl>] [--md <fichier.md>] [--json <fichier.json>]'); process.exit(2); }
  const db = open();
  const essai = db.prepare('SELECT scenario, version, modele, conditions FROM essais WHERE id = ?').get(id);
  if (!essai) throw new Error(`Essai inconnu : ${id}`);
  const base = JSON.parse(fs.readFileSync(path.join(HERE, 'baseline', path.basename(essai.scenario), 'mesures.json'), 'utf8'));
  const apres = chiffres(db, id);
  const extra = { ...fin(opt('sortie')), version: essai.version, modele: essai.modele, machine: essai.conditions };
  const lignes = comparer(base.mesures, apres);
  const md = markdown(base, apres, extra, lignes, id);
  if (opt('md')) fs.writeFileSync(opt('md'), md);
  if (opt('json')) fs.writeFileSync(opt('json'), `${JSON.stringify({ essai: id, avant: base, apres, extra, lignes }, null, 1)}\n`);
  process.stdout.write(md);
  db.close();
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main(process.argv.slice(2));
