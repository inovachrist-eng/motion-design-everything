/**
 * The sounds of a film, from the atelier first, then from Openverse: found with concrete words, brought back with
 * their licence, measured, kept in the atelier, and checked against the film before the render.
 */
import { execFile } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { promisify } from 'node:util';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';
import { attackOf, loudnessOf, needsCredit } from '../../../packages/artistique/src/son.ts';
import { filmSound } from './film-sound.ts';
import { downloadMedia, searchMedia, type MediaItem } from '../../../packages/mde-web/src/index.ts';
import { known, take } from './atelier-tools.ts';
import { apiRequest } from './client.ts';
import { folderOf } from './project-files.ts';
import { reply } from './workspace-tools.ts';

const run = promisify(execFile);

/** Only what a published film can use without asking anyone: CC0, public domain, CC BY. Never SA, NC or ND. */
export const fitsAFilm = (licence: string): boolean => licence === 'CC0' || licence === 'Public domain' || /^CC BY \d/.test(licence);

/** An effect is short: under 4 s first, then up to 15 s; CC0 before CC BY when the length is alike. Openverse's order otherwise. */
export function rankSounds(items: MediaItem[]): MediaItem[] {
  const band = (s?: number) => (s === undefined ? 2 : s <= 4 ? 0 : s <= 15 ? 1 : 3);
  return items.filter((m) => fitsAFilm(m.license)).map((m, i) => ({ m, i }))
    .sort((a, b) => band(a.m.durationSec) - band(b.m.durationSec) || Number(a.m.license !== 'CC0') - Number(b.m.license !== 'CC0') || a.i - b.i)
    .map(({ m }) => m);
}

/** Openverse lets anonymous callers ask 20 times a minute and 200 times a day: the calls are counted, beyond that we wait. */
const CALLS = path.join(process.env.MDE_CACHE_DIR ?? os.tmpdir(), 'openverse-appels.json');
export function mayAskOpenverse(now = Date.now(), file = CALLS): { ok: true } | { ok: false; wait: string } {
  let calls: number[] = [];
  try { calls = (JSON.parse(fs.readFileSync(file, 'utf8')) as number[]).filter((t) => now - t < 86_400_000); } catch { /* first call */ }
  if (calls.length >= 200) return { ok: false, wait: 'Openverse allows 200 calls a day without an account: use the atelier until tomorrow' };
  if (calls.filter((t) => now - t < 60_000).length >= 20) return { ok: false, wait: 'Openverse allows 20 calls a minute: wait one minute' };
  calls.push(now);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, JSON.stringify(calls));
  return { ok: true };
}

/** A sound made by an AI is said so in the credits: never passed off as a recording. */
export const GENERATED = 'Généré par IA (ElevenLabs)';
const slug = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 50) || 'son';
const r1 = (x: number) => Math.round(x * 10) / 10;

/**
 * A sound brought into the project becomes an item of the atelier: 48 kHz WAV, measured (length, loudness, the second
 * it hits), with its licence card, then copied into the project. The next film finds it first.
 */
export async function keepSound(root: string, got: { file: string; card: string; licence: string; name: string; words?: string[]; when?: string }) {
  const wav = got.file.replace(/\.\w+$/, '.wav');
  const aside = `${wav}.part.wav`;
  await run('ffmpeg', ['-v', 'error', '-y', '-protocol_whitelist', 'file', '-i', got.file, '-vn', '-ac', '2', '-ar', '48000', '-c:a', 'pcm_s16le', aside], { timeout: 120_000 });
  if (got.file !== wav) fs.rmSync(got.file, { force: true });
  fs.renameSync(aside, wav);
  const seconds = Number((await run('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', wav])).stdout.trim());
  const [lufs, attack] = [loudnessOf(wav), attackOf(wav)];
  const card = JSON.parse(fs.readFileSync(got.card, 'utf8')) as { title?: string; author?: string; origin?: string; attribution: string };
  const measured = `${r1(seconds)} s, ${lufs === null ? 'too short to measure its loudness' : `${r1(lufs)} LUFS`}, hits at ${attack} s; measured on ${new Date().toISOString().slice(0, 10)}`;
  const base = path.basename(wav, '.wav');
  const saved = await apiRequest<{ id: string }>('/api/atelier', { method: 'POST', body: JSON.stringify({
    kind: 'son', name: got.name, summary: `${got.name}: ${card.title || 'sound'} by ${card.author || 'unknown author'}, ${got.licence}`.slice(0, 300).padEnd(10, '.'),
    words: got.words ?? [], licence: got.licence, origin: card.origin, project: root,
    conditions: got.when, limits: 'Never heard by a human ear when it was kept', proof: measured,
    files: [{ path: `${base}.wav`, from: wav }, { path: `${base}.media.json`, from: got.card }],
    body: `${card.attribution}\n\nLength ${r1(seconds)} s. Its loudest instant comes ${attack} s after its start: for a hit at second T, write \`cue <T - ${attack}> <id>\` (with a scene second).\n`,
  }) });
  const taken = await take(saved.id, root);
  return {
    id: saved.id, cue: `cue 1s ${saved.id}`, hits_at_sec: attack, seconds: r1(seconds), lufs, licence: got.licence, ...(needsCredit(got.licence) ? { credit: card.attribution } : {}),
    copied: taken.items.map((i) => i.files).flat(), next: `In film.mdsl: cue <second of the scene> ${saved.id}. The render credits CC BY sounds in the video and in <video>.credits.txt.`,
  };
}

export interface SoundToolDeps {
  downloadMedia?: typeof downloadMedia;
  fetch?: typeof fetch;
  folderOf?: typeof folderOf;
}

export function registerSoundTools(server: McpServer, deps: SoundToolDeps = {}): void {
  const dl = deps.downloadMedia ?? downloadMedia;
  const httpFetch = deps.fetch ?? globalThis.fetch;
  const resolveFolder = deps.folderOf ?? folderOf;
  const atelierSounds = async (q: string) => (await known(q, 8, 'son')).map((c) => ({ id: c.id, name: c.name }));

  server.tool('sound_find', 'Find real sounds for one moment. The atelier is a memory, never a limit: it answers first with what the person already has, and the free catalogues are searched every time beside it: Openverse (most of Freesound) and Wikimedia Commons, CC0, public domain or CC BY only. Name it concretely ("glass shatter", "keyboard typing", "soft whoosh"), never "dramatic sound". A sound of the atelier: atelier_use, then `cue <second> <id>`. A sound of a catalogue: sound_keep. Nothing fits: sound_make.', {
    query: z.string().min(2).max(120), limit: z.number().int().min(1).max(12).optional(),
  }, async ({ query, limit }) => {
    try {
      const mine = await known(query, limit ?? 6, 'son').catch(() => []);
      const may = mayAskOpenverse();
      const found = await searchMedia(query, { kind: 'audio', limit: 24, ...(may.ok ? {} : { source: 'commons' as const }) });
      const items = rankSounds(found.items).slice(0, limit ?? 8).map(({ thumbnail: _t, kind: _k, ...m }) => m);
      return reply({
        atelier: mine, found: items,
        ...(found.problems.length || !may.ok ? { problems: [...found.problems, ...(may.ok ? [] : [may.wait])] } : {}),
        next: [mine.length ? 'atelier_use an id of the atelier, then cue <second> <id>' : '', items.length ? 'sound_keep the id of a found sound: downloaded with its licence, measured, kept in the atelier' : '', 'Nothing fits: other words (the object, the gesture, the material), or sound_make'].filter(Boolean).join('. '),
      });
    } catch (e) { return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true); }
  });

  server.tool('sound_keep', 'Bring one sound found by sound_find (Openverse or Wikimedia Commons) into the project and the atelier: downloaded with its licence read again at the source, turned into 48 kHz WAV, measured (length, loudness, the second it hits), kept in the atelier with its author and source, and copied into the project. Returns the cue line for film.mdsl. A CC BY sound is credited by the render, by itself.', {
    id: z.string().min(10).max(400).describe('An openverse:audio:… or commons:File:… id given by sound_find'), project: z.string().min(1).describe('Id of the project, or full path of its folder'),
    name: z.string().min(2).max(60).describe('Short name in the language of the person: "porte en bois", "whoosh doux"'),
    words: z.array(z.string()).max(12).optional(), when: z.string().max(300).optional().describe('When to use it: the kind of moment'),
  }, async ({ id, project, name, words, when }) => {
    try {
      if (!/^(openverse:audio:|commons:File:)/.test(id)) throw new Error('Give an id found by sound_find');
      if (id.startsWith('openverse:')) { const may = mayAskOpenverse(); if (!may.ok) throw new Error(may.wait); }
      const root = await resolveFolder(project);
      const got = await dl(id, { outDir: path.join(root, 'sons'), name: slug(name), maxMB: 20 });
      if (!fitsAFilm(got.license)) { fs.rmSync(got.file, { force: true }); fs.rmSync(got.card, { force: true }); throw new Error(`Refused: ${got.license} is not CC0 nor CC BY`); }
      return reply(await keepSound(root, { file: got.file, card: got.card, licence: got.license, name, words, when }));
    } catch (e) { return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true); }
  });

  server.tool('sound_make', 'Make a sound effect that no catalogue has, with ElevenLabs, from a sentence ("a heavy wooden door slams in a stone hall"), then keep it like sound_keep: measured, in the atelier, in the project, declared as generated in the credits. Needs ELEVENLABS_API_KEY set by the person, and uses the credits of their ElevenLabs account: ask them first. sound_find before, always.', {
    prompt: z.string().min(5).max(400).describe('What is heard, concretely: the object, the material, the room, the movement'), project: z.string().min(1).describe('Id of the project, or full path of its folder'),
    name: z.string().min(2).max(60), seconds: z.number().min(0.5).max(30).optional().describe('Length; by default ElevenLabs chooses'),
    loop: z.boolean().optional().describe('An ambience that loops without a seam'), words: z.array(z.string()).max(12).optional(), when: z.string().max(300).optional(),
  }, async ({ prompt, project, name, seconds, loop, words, when }) => {
    try {
      const key = process.env.ELEVENLABS_API_KEY;
      if (!key) throw new Error('ELEVENLABS_API_KEY is not set: the person sets it to make sounds with their ElevenLabs account. Until then: sound_find, or compute the sound (get_skill mde/son)');
      const root = await resolveFolder(project);
      const res = await httpFetch('https://api.elevenlabs.io/v1/sound-generation?output_format=mp3_44100_128', {
        method: 'POST', headers: { 'xi-api-key': key, 'Content-Type': 'application/json' }, signal: AbortSignal.timeout(120_000),
        body: JSON.stringify({ text: prompt, ...(seconds ? { duration_seconds: seconds } : {}), ...(loop ? { loop: true } : {}) }),
      });
      if (!res.ok) throw new Error(`ElevenLabs refused (${res.status}): ${(await res.text()).slice(0, 300)}`);
      const dir = path.join(root, 'sons');
      fs.mkdirSync(dir, { recursive: true });
      let base = slug(name);
      for (let n = 2; fs.existsSync(path.join(dir, `${base}.wav`)) || fs.existsSync(path.join(dir, `${base}.media.json`)); n++) base = `${slug(name)}-${n}`;
      const file = path.join(dir, `${base}.mp3`);
      fs.writeFileSync(file, Buffer.from(await res.arrayBuffer()));
      const card = path.join(dir, `${base}.media.json`);
      fs.writeFileSync(card, `${JSON.stringify({ origin: 'https://elevenlabs.io', title: prompt, author: 'ElevenLabs', license: GENERATED, attribution: 'Son généré par IA : ElevenLabs', generated: true, retrievedAt: new Date().toISOString().slice(0, 10) }, null, 2)}\n`, { flag: 'wx' });
      return reply(await keepSound(root, { file, card, licence: GENERATED, name, words: [...(words ?? []), 'généré'], ...(when ? { when } : {}) }));
    } catch (e) { return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true); }
  });

  server.tool('check_film_sound', 'Before the render, what a sound director would say of the film: each sound with its second and where it comes from, the cuts, sounds that do not exist, sounds a few frames off a cut, too many sounds or none, a music that will cover the voice, and the sounds of the atelier the film leaves aside. Compiles and reads film.mdsl; changes nothing.', {
    project: z.string().min(1).describe('Id of the project, or full path of its folder'),
  }, async ({ project }) => {
    try {
      const res = await filmSound(await resolveFolder(project), atelierSounds);
      return reply(res, 'ok' in res && res.ok === false);
    } catch (e) { return reply({ ok: false, error: e instanceof Error ? e.message : String(e) }, true); }
  });
}
