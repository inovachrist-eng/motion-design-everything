/** The sound of a film read before the render, as a sound director would: the same reading for every tool that looks at a film. */
import fs from 'node:fs';
import path from 'node:path';
import { collectSceneSfxEvents, resolveCueSound } from '../../../packages/artistique/src/sfx.ts';
import { attackOf, genreOf, GENRES, loudnessOf, soundNotes, transcriptWords, xfadeStarts, type SoundEvent, type SoundNote } from '../../../packages/artistique/src/son.ts';
import { compileFilm, missing } from './project-files.ts';

const REPO = path.resolve(import.meta.dirname, '../../..');
const r1 = (x: number) => Math.round(x * 10) / 10;

interface Scene { id?: string; key?: string; durationSec?: number; minDuration?: number; narrationMode?: string; voiceover?: string; dialogue?: unknown[]; clipAudio?: { src?: string }; transition?: { type?: string; duration?: number; sfx?: string }; cues?: { atSec?: unknown; sfx?: unknown; gain?: unknown }[] }
interface Film { fps?: number; direction?: { genre?: string; audioTrack?: string; soundtrack?: string; sfx?: boolean; bpm?: number; music?: { path?: string; volume?: number }; defaultTransition?: { type?: string; duration?: number } }; music?: { path?: string; volume?: number }; imports?: { data?: Record<string, unknown> }; scenes?: Scene[] }

/**
 * What a sound director would say of film.mdsl before the render: compiles film.mdsl first, then checks for sounds
 * that do not exist, sounds off a cut, too many or none, a music over the voice, and the sounds of the atelier the
 * film does not use. Never changes the film.
 */
export async function filmSound(
  root: string,
  atelier: (q: string) => Promise<{ id: string; name: string }[]> = async () => [],
  compile: (root: string) => Promise<Record<string, unknown> | null> = compileFilm,
): Promise<Record<string, unknown> | { sounds: { at: number; hits: number; name: string; from: string }[]; cuts: number[]; notes: SoundNote[]; genre?: string; atelier?: { id: string; name: string }[] }> {
  const compiled = await compile(root);
  if (compiled && compiled.ok === false) return compiled;
  const madePath = path.join(root, 'film.json');
  if (!fs.existsSync(madePath)) return { ok: false, errors: [missing(root)] };
  const film = JSON.parse(fs.readFileSync(madePath, 'utf8')) as Film;
  const scenes = film.scenes ?? [];
  const durations = scenes.map((s) => Number(s.durationSec ?? s.minDuration ?? 5));
  const master = Boolean(film.direction?.audioTrack || film.direction?.soundtrack);
  const starts = master ? durations.map((_, i) => durations.slice(0, i).reduce((a, b) => a + b, 0))
    : xfadeStarts(durations.map((d, i) => ({ durationSec: d, transition: scenes[i]!.transition ?? film.direction?.defaultTransition ?? { type: 'dissolve', duration: 0.4 } })));
  const words = transcriptWords(film.imports?.data, root);
  const found: string[] = [];
  const events: SoundEvent[] = [];
  // The same reading of the cues as the render: its times, its places to find a sound.
  for (const e of collectSceneSfxEvents(scenes as never, durations, { includeAuto: false, starts, words, bpm: film.direction?.bpm ?? null, problems: found })) {
    const file = resolveCueSound(e.sfx, { specDir: root, repoRoot: REPO, sfxDir: path.join(REPO, 'packages', 'mde-render', 'sfx') });
    const scene = scenes.find((_, i) => e.timeSec >= starts[i]! && e.timeSec < starts[i]! + durations[i]!)?.id;
    if (!file) { found.push(`${scene ?? 'film'}: the sound "${e.sfx}" is not in the project, its atelier/ or the program. atelier_use it, or sound_find`); continue; }
    const inside = (dir: string) => {
      const rel = path.relative(dir, file);
      return rel === '' || (!rel.startsWith('..') && !path.isAbsolute(rel));
    };
    const origin = inside(path.join(root, 'atelier')) || inside(path.join(REPO, 'packages', 'atelier-depart')) ? 'atelier' : inside(root) ? 'projet' : inside(path.join(REPO, 'packages', 'mde-render', 'sfx')) ? 'programme' : 'calcul';
    events.push({ timeSec: e.timeSec, name: e.sfx, file, origin, ...(scene ? { scene } : {}) });
  }
  const named = { events, problems: found };
  // With a voice made at the render, its words are known only then: those moments are checked by the render.
  const problems = words.length ? named.problems : named.problems.filter((p) => !p.includes('never says'));
  const voiceFile = [film.direction?.audioTrack, ...scenes.map((s) => s.clipAudio?.src)].find((f): f is string => !!f && fs.existsSync(path.resolve(root, f)));
  const hasVoice = Boolean(voiceFile) || scenes.some((s) => s.voiceover || s.dialogue?.length);
  const musicSpec = film.music ?? film.direction?.music;
  const music = musicSpec?.path ? path.resolve(root, musicSpec.path) : undefined;
  let gap: number | null = null;
  if (music && fs.existsSync(music) && voiceFile && !film.direction?.audioTrack) {
    const [v, m] = [loudnessOf(path.resolve(root, voiceFile)), loudnessOf(music)];
    if (v !== null && m !== null) gap = r1(v - (m + 20 * Math.log10(musicSpec?.volume ?? 0.11)));
  }
  const attacks = new Map<string, number>();
  for (const e of named.events) { if (!attacks.has(e.file!)) attacks.set(e.file!, attackOf(e.file!)); e.hitSec = e.timeSec + attacks.get(e.file!)!; }
  const total = (starts.at(-1) ?? 0) + (durations.at(-1) ?? 0);
  const genre = genreOf(film.direction?.genre);
  const notes = soundNotes({ events: named.events, problems, cuts: starts, durationSec: total, fps: film.fps ?? 30, hasVoice, hasMusic: Boolean(music || film.direction?.soundtrack), voiceMusicGapDb: gap, ...(film.direction?.genre ? { genre: film.direction.genre } : {}) });
  const usesAtelier = named.events.some((e) => e.origin === 'atelier');
  const offered = usesAtelier ? [] : (await atelier('').catch(() => [])).slice(0, 6);
  return {
    sounds: named.events.map((e) => ({ at: Math.round(e.timeSec * 100) / 100, hits: Math.round((e.hitSec ?? e.timeSec) * 100) / 100, name: e.name, from: e.origin ?? 'calcul' })),
    cuts: starts.slice(1).map((c) => Math.round(c * 100) / 100),
    notes,
    ...(film.direction?.genre && !genre ? { genre: `Unknown genre "${film.direction.genre}": ${Object.keys(GENRES).join(', ')}` } : genre ? { genre: genre.say } : {}),
    ...(offered.length ? { atelier: offered } : {}),
  };
}
