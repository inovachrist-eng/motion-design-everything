import type { CompileInput } from '../structure.ts';

export type Json = Record<string, any>;
export const RATE = 48_000;

/** Synthetic narration: every word lasts 0.35 s, without a pause. */
export function transcriptOf(texts: string[], secPerWord = 0.35): Json {
  const words = texts.join(' ').split(/\s+/).filter((w) => /[\p{L}\p{N}%]/u.test(w));
  const len = Math.round(secPerWord * RATE);
  return { audioSha256: 'test', sampleRate: RATE, durationSamples: words.length * len, words: words.map((w, i) => ({ w, start: i * len, end: (i + 1) * len, confidence: 0.95 })) };
}

export const manifest = (): Json => ({
  sha256: 'x', origin: 'https://example.org/tokyo', author: 'A', license: 'CC-BY-SA-4.0', attribution: 'A',
  subjects: ['rue', 'passants'], checkedBy: 'human', burnedInText: false, logo: false, identifiablePeople: false,
});

export function sequence(n = ''): Json {
  return {
    key: `paradox${n}`,
    scenes: [
      {
        key: `shock-number${n}`, idea: 'La dette atteint un niveau hors norme',
        beats: [{
          key: 'number', say: 'La dette publique du Japon représente 207 % de son PIB.', function: 'figure',
          show: [{ key: 'debt-jp', kind: 'number', value: 207, unit: '% du PIB', source: 'FMI 2025', place: 'center', size: 'hero', on: '207 %', lifecycle: 'morph-carrier', sharedKey: 'jp-debt' }],
          camera: { mode: 'hold', subject: 'debt-jp', framing: 'close' },
        }],
      },
      {
        key: `compare-france${n}`, idea: 'C’est presque le double de la France',
        beats: [
          {
            key: 'bars', say: 'En France, on est à 112 %.', function: 'comparison',
            show: [{
              key: 'chart', kind: 'bar-chart', unit: '% du PIB', source: 'FMI 2025', place: 'main', lifecycle: 'ephemeral', exitMotion: 'recede',
              data: [{ id: 'jp', label: 'Japon', value: 207, sharedKey: 'jp-debt' }, { id: 'fr', label: 'France', value: 112, on: 'France' }],
            }],
            camera: { mode: 'reveal', subject: 'chart.fr', framing: 'medium' },
          },
          {
            key: 'street', say: 'Et pourtant, à Tokyo, personne ne panique.', function: 'context',
            show: [{ key: 'tokyo', kind: 'clip', asset: 'tokyoStreet', must: ['rue', 'passants'], place: 'full', lifecycle: 'ephemeral', exitMotion: 'cut-with-scene' }],
            camera: { mode: 'push', subject: 'tokyo', framing: 'wide' },
          },
        ],
      },
    ],
  };
}

export const saysOf = (p: Json): string[] => p.acts.flatMap((a: Json) => a.sequences.flatMap((q: Json) => q.scenes.flatMap((s: Json) => s.beats.map((b: Json) => b.say))));

export function validInput(): { project: Json; transcript: Json; assets: Json } {
  const project = {
    $schema: 'mde/v8', title: 'La dette japonaise', transcriptRef: './t.json', profile: 'documentary.no-actor',
    assets: { tokyoStreet: { src: './media/tokyo.mp4', manifest: './media/tokyo.media.json' } },
    acts: [{ key: 'prologue', sequences: [sequence()] }],
  };
  return { project, transcript: transcriptOf(saysOf(project)), assets: { tokyoStreet: { exists: true, durationSec: 12, manifest: manifest() } } };
}

/** A project of one scene per beat, for rules that need a specific staging. */
export function film(beats: Json[], over: { profile?: string; perScene?: boolean; secPerWord?: number } = {}): CompileInput & { project: Json; transcript: Json; assets: Json } {
  const scenes = over.perScene === false
    ? [{ key: 'only', idea: 'Idée', beats }]
    : beats.map((b, i) => ({ key: `s${i + 1}`, idea: 'Idée', beats: [b] }));
  const project = { $schema: 'mde/v8', title: 'Test', transcriptRef: './t.json', profile: over.profile ?? 'documentary.no-actor', assets: {} as Json, acts: [{ key: 'acte', sequences: [{ key: 'seq', scenes }] }] };
  return { project, transcript: transcriptOf(saysOf(project), over.secPerWord), assets: {} };
}
/** Ten distinct words, 3.5 s at the default pace. */
export const say10 = (i: number) => Array.from({ length: 10 }, (_, k) => `mot${String.fromCharCode(97 + i)}${String.fromCharCode(97 + k)}`).join(' ');
export const textObj = (i: number, extra: Json = {}): Json => ({ key: `t${i}`, kind: 'text', text: 'Une idée simple', place: 'center', size: 'title', exitMotion: 'dissolve', ...extra });
export const beat = (i: number, show: Json[], extra: Json = {}): Json => ({ key: `b${i}`, say: say10(i), function: 'statement', show, camera: { mode: 'hold', subject: show[0]?.key ?? 't0', framing: 'wide', continuity: 'reset' }, ...extra });
export const box3d = (i: number, extra: Json = {}): Json => ({ key: `t${i}`, kind: 'scene3d', depicts: 'pièce de monnaie', purpose: 'emblem', place: 'full', exitMotion: 'cut-with-scene', ...extra });
