/**
 * What the sound of a film needs besides the mixing of the render: the second where a cue plays (a word of the voice,
 * a beat), what kind of film it is, the credits it owes, and what a sound director would say before the render.
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import type { SfxKind } from './sfx.ts';

export const AUDIO_FILE = /\.(wav|mp3|ogg|oga|flac|m4a|aac|opus)$/i;
/** The sounds computed by the program, always there, with or without the recorded ones. */
export const COMPUTED_SOUNDS: readonly SfxKind[] = ['whoosh-pan', 'pop-card', 'tick-packet', 'strike-red', 'stamp-thud', 'chime-ok', 'type-key'];
/**
 * How the sound behaves in each kind of film: the loudness of the whole, how many strong sounds in 30 s, how far the
 * music stays under the voice. Written `direction { genre tutorial }`; `loudness` still wins when the film gives it.
 */
export interface SoundGenre { loudness: number; strongPer30s: number; musicUnderVoiceDb: number; say: string }
export const GENRES: Record<string, SoundGenre> = {
  tutorial: { loudness: -16, strongPer30s: 4, musicUnderVoiceDb: 20, say: 'A tutorial: the voice first, music far under it, a click on each action shown, one sound per step' },
  product: { loudness: -14, strongPer30s: 6, musicUnderVoiceDb: 14, say: 'A product launch: music that rises to the reveal, a hit on the name, light interface sounds' },
  ad: { loudness: -14, strongPer30s: 8, musicUnderVoiceDb: 12, say: 'An advert of 15 to 30 s: dense, a sound on each cut that matters, a silence before the brand' },
  social: { loudness: -14, strongPer30s: 6, musicUnderVoiceDb: 14, say: 'A social clip: sound from the first picture, the words stressed, a clean end without a last boom' },
  documentary: { loudness: -16, strongPer30s: 3, musicUnderVoiceDb: 18, say: 'A documentary: places heard (street, wind, room), few effects, music that waits for the voice' },
  story: { loudness: -16, strongPer30s: 4, musicUnderVoiceDb: 16, say: 'A story: the music follows the emotion, one silence at the turn, a sound for each event of the plot' },
  'music-video': { loudness: -14, strongPer30s: 3, musicUnderVoiceDb: 10, say: 'A music film or showreel: the music leads, the cuts fall on its beats, very few added sounds' },
  data: { loudness: -16, strongPer30s: 5, musicUnderVoiceDb: 18, say: 'Figures explained: a soft tick when a figure lands, never on each digit, calm music' },
  lesson: { loudness: -16, strongPer30s: 2, musicUnderVoiceDb: 22, say: 'A long lesson: the voice alone or nearly, music only between parts, almost no effects' },
  trailer: { loudness: -14, strongPer30s: 8, musicUnderVoiceDb: 10, say: 'A trailer: rises, silences, low hits on the titles, the loudest moment kept for the end' },
  event: { loudness: -16, strongPer30s: 3, musicUnderVoiceDb: 16, say: 'An invitation or an event: warm music, a chime on the date and the place, nothing that rushes' },
  ambient: { loudness: -18, strongPer30s: 1, musicUnderVoiceDb: 20, say: 'A calm loop or a meditation: one ambience that breathes, no hit, a long fade' },
};
export const genreOf = (name: unknown): SoundGenre | undefined => (typeof name === 'string' ? GENRES[name] : undefined);

/** The front matter of an atelier note: `key: value` lines between two `---`. */
export function frontMatter(note: string): Record<string, string> {
  const block = /^---\r?\n([\s\S]*?)\r?\n---/.exec(note)?.[1] ?? '';
  return Object.fromEntries(block.split(/\r?\n/).map((l) => /^([\w-]+):\s*(.*)$/.exec(l)).filter((m): m is RegExpExecArray => !!m).map((m) => [m[1]!, m[2]!.trim()]));
}

/** A licence that asks for the name of its author: CC BY, but not CC0 nor the public domain. */
/** A licence that asks for the name of its author (CC BY, not CC0 nor the public domain), or a sound made by an AI, which is always declared. */
export const needsCredit = (licence: string | undefined): boolean => !!licence && ((/\bBY\b/i.test(licence) && !/CC0|domaine public|public domain/i.test(licence)) || /généré|generated|\bIA\b|\bAI\b/i.test(licence));

const creditOfNote = (fields: Record<string, string>): string | undefined => {
  const licence = fields.licence ?? fields.license;
  if (!needsCredit(licence)) return undefined;
  const title = fields['titre-source'] ?? fields.nom ?? fields.name ?? '';
  const author = fields.auteur ?? fields.author ?? 'auteur inconnu';
  return [`"${title}"`, author, licence, fields.origine ?? fields.origin].filter(Boolean).join(', ');
};

/** The licence card written by download_media: its licence, and the credit when the licence asks for one. */
function cardOf(file: string): { licence?: string; credit?: string } | undefined {
  try {
    const c = JSON.parse(fs.readFileSync(file, 'utf8')) as { license?: string; attribution?: string; title?: string };
    return { ...(c.license ? { licence: c.license } : {}), ...(needsCredit(c.license) && c.attribution ? { credit: c.title ? `"${c.title}", ${c.attribution}` : c.attribution } : {}) };
  } catch { return undefined; }
}

/**
 * The credit a sound file owes, if any: from its licence card beside it (`porte.media.json`), else from the note of
 * the atelier item that holds it (`atelier/<id>/<id>.md`). CC0, public domain and the sounds of the person owe none.
 */
export function creditFor(file: string): string | undefined {
  const beside = cardOf(`${file.replace(AUDIO_FILE, '')}.media.json`);
  if (beside) return beside.credit;
  const dir = path.dirname(file);
  try {
    const card = fs.readdirSync(dir).find((f) => f.endsWith('.media.json'));
    if (card) return cardOf(path.join(dir, card))?.credit;
    const note = fs.readdirSync(dir).find((f) => f.endsWith('.md'));
    return note ? creditOfNote(frontMatter(fs.readFileSync(path.join(dir, note), 'utf8'))) : undefined;
  } catch { return undefined; }
}

/** Length of a transition, as the render joins two scenes: a cut takes none, a dissolve 0.2 to 0.6 s. */
export const transitionSec = (tr: { type?: string; duration?: number } | undefined): number => (!tr || tr.type === 'cut' ? 0 : Math.min(0.6, Math.max(0.2, Number(tr.duration ?? 0.4))));

/**
 * Where each scene begins in the video when scenes are joined four by four with their transition (as the render's
 * `mergeBatchWithXfade` does): inside a group a dissolve overlaps two scenes, between groups they follow each other.
 */
export function xfadeStarts(scenes: { durationSec: number; transition?: { type?: string; duration?: number } }[], batch = 4): number[] {
  const starts: number[] = [];
  let groupStart = 0;
  for (let b = 0; b < scenes.length; b += batch) {
    const group = scenes.slice(b, b + batch);
    let offset = group[0]!.durationSec;
    starts.push(groupStart);
    for (let i = 1; i < group.length; i++) {
      const tr = transitionSec(group[i]!.transition);
      const begin = tr === 0 ? offset : Math.max(0.1, offset - tr);
      starts.push(groupStart + begin);
      offset = begin + group[i]!.durationSec;
    }
    groupStart += offset;
  }
  return starts;
}

/**
 * The length of the video the render makes from these scenes (`xfadeStarts`): the sum of the scenes minus the
 * overlap of each dissolve inside a group of four. Six scenes of 10 s with dissolves of 0.4 s last 58.4 s, not 60.
 */
export function filmLengthSec(scenes: { durationSec: number; transition?: { type?: string; duration?: number } }[], fallback?: { type?: string; duration?: number }, batch = 4): number {
  if (!scenes.length) return 0;
  const starts = xfadeStarts(scenes.map((s) => ({ ...s, transition: s.transition ?? fallback ?? { type: 'dissolve', duration: 0.4 } })), batch);
  return Number((starts[starts.length - 1]! + scenes[scenes.length - 1]!.durationSec).toFixed(4));
}

export interface Word { w: string; start: number }
export interface TimeContext { sceneStart: number; words: Word[]; bpm?: number | null }
const plain = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/[^\p{L}\p{N}]/gu, '');

/**
 * The second of the film where a cue plays: a second of the scene (`1.2`), a word of the voice (`$voice.budget`,
 * `$voice.budget#2` the second time), or a beat of the music (`$beat.9`, the ninth, counted from the start of the film).
 */
export function cueSecond(at: unknown, ctx: TimeContext): number | { problem: string } {
  if (typeof at === 'number' && Number.isFinite(at) && at >= 0) return ctx.sceneStart + at;
  if (typeof at !== 'string') return { problem: `"${String(at)}" is not a moment: write a second of the scene, $voice.word or $beat.n` };
  const voice = /^\$voice\.(.+?)(?:#(\d+))?$/.exec(at);
  if (voice) {
    const hit = ctx.words.filter((w) => plain(w.w) === plain(voice[1]!))[Number(voice[2] ?? 1) - 1];
    return hit ? hit.start : { problem: `${at}: the voice never says this word${voice[2] ? ` ${voice[2]} times` : ''}` };
  }
  const beat = /^\$beat\.(\d+)$/.exec(at);
  if (beat) {
    if (!ctx.bpm) return { problem: `${at}: give direction.bpm (analyze_rhythm finds it)` };
    return ((Number(beat[1]) - 1) * 60) / ctx.bpm;
  }
  return { problem: `"${at}" is not a moment: write a second of the scene, $voice.word or $beat.n` };
}

export interface SoundEvent { timeSec: number; name: string; file?: string; origin?: 'atelier' | 'projet' | 'programme' | 'calcul'; scene?: string; credit?: string; /** Second of the film where it is loudest, when measured. */ hitSec?: number }

/** The credits the film owes, one line per sound, said once. */
export const soundCredits = (events: { credit?: string }[]): string[] => [...new Set(events.map((e) => e.credit).filter((c): c is string => !!c))];

/** A credits file beside the video, for the description of a post. Removed when the film owes none. */
export function writeCredits(mp4: string, credits: string[]): string | undefined {
  const file = mp4.replace(/\.\w+$/, '.credits.txt');
  if (!credits.length) { fs.rmSync(file, { force: true }); return undefined; }
  fs.writeFileSync(file, `Sons\n${credits.map((c) => `- ${c}`).join('\n')}\n`, 'utf8');
  return file;
}

type Transcript = { sampleRate: number; words: { w: string; start: number }[] };
const isTranscript = (x: unknown): x is Transcript => typeof (x as Transcript)?.sampleRate === 'number' && Array.isArray((x as Transcript)?.words);
/** The words of the voice, in seconds of the film, from the transcripts the film imports (`data voix ./voix/transcription.json`). */
export function transcriptWords(data: Record<string, unknown> | undefined, baseDir: string): Word[] {
  const words: Word[] = [];
  for (const value of Object.values(data ?? {})) {
    let t: unknown = value;
    if (typeof value === 'string' && /\.json$/i.test(value)) { try { t = JSON.parse(fs.readFileSync(path.resolve(baseDir, value), 'utf8')); } catch { continue; } }
    if (isTranscript(t)) for (const w of t.words) words.push({ w: w.w, start: w.start / t.sampleRate });
  }
  return words.sort((a, b) => a.start - b.start);
}

/** Integrated loudness of a file in LUFS, or null when nothing is heard. */
export function loudnessOf(file: string): number | null {
  const r = spawnSync('ffmpeg', ['-hide_banner', '-nostats', '-i', file, '-vn', '-af', 'ebur128', '-f', 'null', '-'], { encoding: 'utf8', maxBuffer: 64 << 20 });
  const m = /I:\s*(-?[\d.]+) LUFS/.exec((r.stderr ?? '').slice((r.stderr ?? '').lastIndexOf('Summary:')));
  return m && Number(m[1]) > -70 ? Number(m[1]) : null;
}

export interface SoundNote { code: 'son-inconnu' | 'son-pres-coupe' | 'trop-de-sons' | 'aucun-son' | 'musique-sur-voix' | 'son-calcule'; at?: number; scene?: string; say: string }
const r2 = (x: number) => Math.round(x * 100) / 100;

/**
 * What a director of sound would say before the render, from the film alone: sounds that do not exist, sounds a few
 * frames off a cut, too many sounds or none, a music that will cover the voice. Never blocks: these are notes.
 */
export function soundNotes(input: { events: SoundEvent[]; problems: string[]; cuts: number[]; durationSec: number; fps: number; hasVoice: boolean; hasMusic: boolean; voiceMusicGapDb?: number | null; genre?: string }): SoundNote[] {
  const genre = genreOf(input.genre);
  const notes: SoundNote[] = input.problems.map((p) => ({ code: 'son-inconnu' as const, say: p }));
  const frame = 1 / (input.fps || 30);
  for (const e of input.events) {
    // A whoosh starts before its cut and hits on it: what counts is the second it is loudest.
    const hit = e.hitSec ?? e.timeSec;
    const near = input.cuts.filter((c) => c > 0).map((c) => ({ c, d: hit - c })).sort((a, b) => Math.abs(a.d) - Math.abs(b.d))[0];
    // On the cut, or up to 3 frames after it (the eye reads before the ear): right. Before it, or a little later: off.
    if (near && Math.abs(near.d) <= 0.25 && (near.d < -frame / 2 || near.d > 3.5 * frame)) {
      const frames = Math.round(Math.abs(near.d) / frame);
      notes.push({ code: 'son-pres-coupe', at: r2(e.timeSec), scene: e.scene, say: `"${e.name}" hits ${frames} frames ${near.d < 0 ? 'before' : 'after'} the cut at ${r2(near.c)} s: make it hit on the cut, or at least 0.3 s away` });
    }
    if (e.origin === 'calcul' && (COMPUTED_SOUNDS as readonly string[]).includes(e.name)) notes.push({ code: 'son-calcule', at: r2(e.timeSec), scene: e.scene, say: `"${e.name}" is a computed sound: sound_find may give a recorded one for this moment` });
  }
  const per30 = genre?.strongPer30s ?? 6;
  const most = Math.max(per30, Math.round((input.durationSec / 30) * per30));
  const strong = input.events.filter((e) => !/click|key|tick|typing|type-key/.test(e.name)).length;
  if (strong > most) notes.push({ code: 'trop-de-sons', say: `${strong} sounds for ${r2(input.durationSec)} s: keep the ${most} strongest moments${genre ? ` (${input.genre})` : ''}, a sound on everything is a sound on nothing` });
  if (!input.events.length && (input.hasVoice || input.hasMusic) && input.durationSec >= 6 && input.genre !== 'ambient') notes.push({ code: 'aucun-son', say: 'No sound moment: list the 3 to 6 moments that deserve one (get_skill mde/son-design), then sound_find' });
  const under = genre?.musicUnderVoiceDb ?? 14;
  if (input.hasVoice && input.hasMusic && typeof input.voiceMusicGapDb === 'number' && input.voiceMusicGapDb < under) {
    notes.push({ code: 'musique-sur-voix', say: `The music is only ${r2(input.voiceMusicGapDb)} dB under the voice: it may cover the words (measured on the files; the lowering under the voice takes little off). Lower music.volume to be at least ${under} dB under the voice${genre ? ` for this kind of film` : ''}` });
  }
  return notes;
}

/**
 * The second where a sound hits: the first 10 ms that come within 6 dB of its loudest. A whoosh hits late, a click at
 * once; a cue is placed so that this second falls on the picture.
 */
export function attackOf(file: string): number {
  const rate = 8000;
  const raw = spawnSync('ffmpeg', ['-v', 'error', '-i', file, '-ac', '1', '-ar', String(rate), '-f', 'f32le', '-'], { maxBuffer: 256 << 20 }).stdout as Buffer;
  const x = new Float32Array(raw.buffer.slice(raw.byteOffset, raw.byteOffset + raw.byteLength));
  const step = rate / 100;
  const rms: number[] = [];
  for (let i = 0; i + step <= x.length; i += step) {
    let sum = 0;
    for (let k = i; k < i + step; k++) sum += x[k]! * x[k]!;
    rms.push(Math.sqrt(sum / step));
  }
  const top = Math.max(0, ...rms);
  if (!top) return 0;
  const hit = rms.findIndex((r) => r >= top / 2);
  return Math.round((hit * step / rate) * 100) / 100;
}
