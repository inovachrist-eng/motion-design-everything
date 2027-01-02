#!/usr/bin/env node
/**
 * The measures of the benchmark, in SQLite (benchmarks/metrics/benchmark.db). It never touches MDE.
 *
 *   node benchmarks/mesure.mjs reprendre                                  where the work stands, for a new session
 *   node benchmarks/mesure.mjs essai <id> <phase> <scenario> <version> [conditions]
 *   node benchmarks/mesure.mjs figer <version>                            the version of every run not started yet
 *   node benchmarks/mesure.mjs sonde <id> [secondes]                      CPU, RAM, GPU every 10 s, until Ctrl+C or the delay
 *   node benchmarks/mesure.mjs importer <id> <transcript.jsonl> [until]   real tokens, tools, compactions; until: an ISO time, when a person stepped in
 *   node benchmarks/mesure.mjs valeur <id> <nom> <valeur|-> <unite> <mesure|estimation|indisponible> [preuve]
 *   node benchmarks/mesure.mjs noter <id> <artistique|technique> <critere> <juge> <0-10> <preuve>
 *   node benchmarks/mesure.mjs journal <demande|decision|constat|fait|reste> <texte>
 *   node benchmarks/mesure.mjs clore <numero>
 *   node benchmarks/mesure.mjs rapport [id]
 *   node benchmarks/mesure.mjs exporter                                   the whole base as JSON, for git
 */
import { execFile } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const run = promisify(execFile);
const now = () => new Date().toISOString();

export function open(file = process.env.BENCH_DB ?? path.join(HERE, 'metrics/benchmark.db')) {
  const db = new DatabaseSync(file);
  db.exec(fs.readFileSync(path.join(HERE, 'schema.sql'), 'utf8'));
  return db;
}

/** What a call was about, without its content: a file, a skill, a search. */
function target(input = {}) {
  const v = input.file_path ?? input.skill ?? input.name ?? input.names ?? input.query ?? input.path ?? input.pattern ?? input.url ?? input.command ?? input.id;
  return v === undefined ? null : (typeof v === 'string' ? v : JSON.stringify(v)).slice(0, 200);
}

/** Characters of text and number of pictures of an answer: a picture is not paid by its characters. */
function weigh(content) {
  const parts = Array.isArray(content) ? content : [{ type: 'text', text: String(content ?? '') }];
  return { size: parts.reduce((s, c) => s + (c.text?.length ?? 0), 0), images: parts.filter((c) => c.type === 'image').length };
}

/** Reads a Claude Code transcript. A response is written in several lines: its last count is the right one. */
export function readTranscript(text, until = Infinity) {
  const tokens = new Map(), calls = new Map(), compactions = [], models = new Set();
  let first, last;
  for (const line of text.split('\n')) {
    let o;
    try { o = JSON.parse(line); } catch { continue; }
    // Copies of a message kept for the provider have no date: the dated line is the real one.
    if (!o.timestamp || !['assistant', 'user', 'system'].includes(o.type)) continue;
    if (Date.parse(o.timestamp) > until) break;
    first ??= o.timestamp; last = o.timestamp;
    if (o.subtype === 'compact_boundary') compactions.push({ at: o.timestamp, before: o.compactMetadata?.preTokens ?? null, after: o.compactMetadata?.postTokens ?? null });
    const m = o.message, u = m?.usage;
    if (o.type === 'assistant' && u && m.model !== '<synthetic>') {
      models.add(m.model);
      const old = tokens.get(m.id);
      tokens.set(m.id, { at: old?.at ?? o.timestamp, input: u.input_tokens ?? 0, written: u.cache_creation_input_tokens ?? 0, read: u.cache_read_input_tokens ?? 0, output: Math.max(old?.output ?? 0, u.output_tokens ?? 0) });
    }
    if (!Array.isArray(m?.content)) continue;
    for (const c of m.content) {
      if (c.type === 'tool_use') calls.set(c.id, { at: o.timestamp, name: c.name, target: target(c.input), seconds: null, size: null, images: null, error: 0 });
      const call = c.type === 'tool_result' && calls.get(c.tool_use_id);
      if (call) Object.assign(call, { seconds: (Date.parse(o.timestamp) - Date.parse(call.at)) / 1000, ...weigh(c.content), error: c.is_error ? 1 : 0 });
    }
  }
  return { tokens, calls, compactions, models: [...models], first, last };
}

export function importTranscript(db, id, text, until) {
  const t = readTranscript(text, until);
  if (!t.tokens.size) throw new Error('Aucun compte de tokens dans ce fichier.');
  db.exec('BEGIN');
  try {
    for (const table of ['tokens', 'outils', 'compactions']) db.prepare(`DELETE FROM ${table} WHERE essai = ?`).run(id);
    const a = db.prepare('INSERT INTO tokens VALUES (?,?,?,?,?,?,?)');
    for (const [k, v] of t.tokens) a.run(id, k, v.at, v.input, v.written, v.read, v.output);
    const b = db.prepare('INSERT INTO outils VALUES (?,?,?,?,?,?,?,?,?)');
    for (const [k, v] of t.calls) b.run(id, k, v.at, v.name, v.target, v.seconds, v.size, v.images, v.error);
    const c = db.prepare('INSERT OR REPLACE INTO compactions VALUES (?,?,?,?)');
    for (const v of t.compactions) c.run(id, v.at, v.before, v.after);
    const e = db.prepare("UPDATE essais SET modele = ?, debut = ?, fin = ?, etat = 'mesure' WHERE id = ?").run(t.models.join(', '), t.first, t.last, id);
    if (!e.changes) throw new Error(`Essai inconnu : ${id}`);
    db.exec('COMMIT');
  } catch (e) { db.exec('ROLLBACK'); throw e; }
  return t;
}

export function report(db, id) {
  const one = (sql) => db.prepare(sql).get(id);
  const t = one('SELECT count(*) reponses, sum(entree) entree, sum(cache_ecrit) cache_ecrit, sum(cache_lu) cache_lu, sum(sortie) sortie, max(entree+cache_ecrit+cache_lu) pic_contexte FROM tokens WHERE essai = ?');
  const all = t.entree + t.cache_ecrit + t.cache_lu;
  return {
    ...one('SELECT id, phase, scenario, version, modele, etat, round((julianday(fin)-julianday(debut))*1440,1) minutes FROM essais WHERE id = ?'),
    tokens: { ...t, part_du_cache: all ? +(t.cache_lu / all).toFixed(3) : null, sortie_par_seconde_de_film: t.sortie ? Math.round(t.sortie / 15) : null },
    compactions: one('SELECT count(*) n FROM compactions WHERE essai = ?').n,
    outils: db.prepare('SELECT outil, count(*) appels, sum(erreur) erreurs, round(avg(secondes),1) secondes, sum(taille) caracteres, sum(images) images FROM outils WHERE essai = ? GROUP BY outil ORDER BY caracteres DESC').all(id),
    repetes: db.prepare('SELECT outil, cible, count(*) fois FROM outils WHERE essai = ? AND cible IS NOT NULL GROUP BY outil, cible HAVING fois > 1 ORDER BY fois DESC LIMIT 10').all(id),
    machine: one('SELECT count(*) releves, round(avg(cpu),1) cpu_moyen, max(cpu) cpu_pic, round(avg(ram_mo)) ram_moyenne_mo, max(ram_mo) ram_pic_mo, round(avg(gpu),1) gpu_moyen, max(gpu) gpu_pic FROM machine WHERE essai = ?'),
    mesures: db.prepare('SELECT nom, valeur, unite, origine FROM mesures WHERE essai = ?').all(id),
    notes: db.prepare('SELECT famille, juge, round(avg(note),1) moyenne, count(*) criteres FROM notes WHERE essai = ? GROUP BY famille, juge').all(id),
  };
}

const ticks = () => os.cpus().reduce((s, c) => { const t = Object.values(c.times).reduce((a, b) => a + b, 0); return [s[0] + t, s[1] + c.times.idle]; }, [0, 0]);

/** The 3D engine of the graphics chip, all programs together. null when Windows does not say. */
async function gpu() {
  try {
    const { stdout } = await run('typeperf', ['\\GPU Engine(*engtype_3D)\\Utilization Percentage', '-sc', '1'], { maxBuffer: 1 << 24, timeout: 9000, windowsHide: true });
    const row = stdout.split('\n').find((l) => /^"\d\d\/\d\d\/\d{4}/.test(l));
    return row ? +row.split(',').slice(1).reduce((s, v) => s + (parseFloat(v.replaceAll('"', '')) || 0), 0).toFixed(1) : null;
  } catch { return null; }
}

async function probe(db, id, seconds) {
  const end = Date.now() + seconds * 1000, add = db.prepare('INSERT INTO machine VALUES (?,?,?,?,?)');
  while (Date.now() < end) {
    const a = ticks(), from = Date.now(), g = await gpu();
    await new Promise((r) => setTimeout(r, Math.max(1000, Math.min(10000, end - from) - (Date.now() - from))));
    const b = ticks();
    add.run(id, now(), +(100 * (1 - (b[1] - a[1]) / Math.max(1, b[0] - a[0]))).toFixed(1), Math.round((os.totalmem() - os.freemem()) / 1048576), g);
  }
}

async function main([cmd, ...a]) {
  const db = open();
  const show = (x) => console.log(JSON.stringify(x, null, 1));
  if (cmd === 'reprendre') {
    for (const [genre, title] of [['decision', 'Décidé'], ['constat', 'Constaté'], ['fait', 'Fait'], ['reste', 'Reste à faire']]) {
      console.log(`\n${title}`);
      for (const r of db.prepare('SELECT id, texte FROM journal WHERE genre = ? AND clos = 0 ORDER BY id').all(genre)) console.log(`  ${r.id}. ${r.texte}`);
    }
    console.log('\nEssais'); for (const r of db.prepare('SELECT id, etat, version FROM essais ORDER BY rowid').all()) console.log(`  ${r.id} : ${r.etat} (${r.version})`);
  } else if (cmd === 'essai') {
    const [id, phase, scenario, version, conditions] = a;
    const sha = crypto.createHash('sha256').update(fs.readFileSync(path.join(HERE, 'prompts', `${path.basename(scenario)}.txt`))).digest('hex');
    db.prepare('INSERT INTO essais (id, phase, scenario, version, conditions, prompt_sha) VALUES (?,?,?,?,?,?)').run(id, phase, scenario, version, conditions ?? null, sha);
  } else if (cmd === 'figer') db.prepare("UPDATE essais SET version = ? WHERE etat = 'prevu'").run(a[0]);
  else if (cmd === 'sonde') await probe(db, a[0], Number(a[1] ?? 7200));
  else if (cmd === 'importer') { importTranscript(db, a[0], fs.readFileSync(a[1], 'utf8'), a[2] ? Date.parse(a[2]) : undefined); show(report(db, a[0]).tokens); }
  else if (cmd === 'valeur') db.prepare('INSERT OR REPLACE INTO mesures VALUES (?,?,?,?,?,?)').run(a[0], a[1], a[2] === '-' ? null : Number(a[2]), a[3], a[4], a[5] ?? null);
  else if (cmd === 'noter') db.prepare('INSERT OR REPLACE INTO notes VALUES (?,?,?,?,?,?)').run(a[0], a[1], a[2], a[3], Number(a[4]), a[5]);
  else if (cmd === 'journal') db.prepare('INSERT OR IGNORE INTO journal (moment, genre, texte) VALUES (?,?,?)').run(now(), a[0], a[1]);
  else if (cmd === 'clore') db.prepare('UPDATE journal SET clos = 1 WHERE id = ?').run(Number(a[0]));
  else if (cmd === 'rapport') show(a[0] ? report(db, a[0]) : db.prepare('SELECT id FROM essais').all().map((r) => report(db, r.id)));
  else if (cmd === 'exporter') {
    const names = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").all().map((t) => t.name);
    fs.writeFileSync(path.join(HERE, 'metrics/benchmark.json'), `${JSON.stringify(Object.fromEntries(names.map((n) => [n, db.prepare(`SELECT * FROM ${n}`).all()])), null, 1)}\n`);
  } else console.log(fs.readFileSync(fileURLToPath(import.meta.url), 'utf8').match(/\/\*\*[\s\S]*?\*\//)[0]);
  db.close();
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main(process.argv.slice(2));
