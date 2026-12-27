/**
 * Documentary linter. It reads what is on screen (registers, areas, durations, changes),
 * never a name chosen by the author. Both the v8 IR and legacy films feed the same input.
 */
import type { Diagnostics } from './diagnostics.ts';
import { profileOf, RULES, type ProfileName } from './rules.ts';
import type { Register } from './schema.ts';
import { secToTick, tickToSec, type Tick } from './ticks.ts';

export interface LintObject {
  key: string;
  sceneKey: string;
  kind: string;
  register: Register;
  place: string;
  enter: Tick;
  exit: Tick;
  /** Share of the frame, 0 to 1. */
  area: number;
  /** Intervals during which its content visibly changes. */
  changes: [Tick, Tick][];
  purpose?: string | undefined;
  dataWithout2d?: boolean;
}
export interface LintMove { sceneKey: string; start: Tick; end: Tick; motivated: boolean; delta: { x: number; y: number; zoom: number; roll: number } }
export interface LintBeat { key: string; sceneKey: string; actKey: string; function: string | null; framing: string; start: Tick; end: Tick }
export interface LintScene { key: string; sequenceKey: string; linkedToPrevious: boolean }
export interface LintInput { profile: ProfileName; total: Tick; scenes: LintScene[]; beats: LintBeat[]; objects: LintObject[]; moves: LintMove[] }
export interface Shares { editorial: number; media: number; actor: number; spatial3d: number; empty: number }

const pct = (v: number) => Math.round(v * 1000) / 10;
const visible = (o: LintObject, t: Tick) => o.enter <= t && o.exit > t;
const largest = (list: LintObject[]) => list.reduce<LintObject | null>((best, o) => (!best || o.area > best.area ? o : best), null);

/** Screen time by register: at each instant, the largest visible object decides. */
export function registerShares(input: LintInput): Shares {
  const time: Shares = { editorial: 0, media: 0, actor: 0, spatial3d: 0, empty: 0 };
  const cuts = [...new Set([0, input.total, ...input.objects.flatMap((o) => [o.enter, o.exit])])].filter((t) => t >= 0 && t <= input.total).sort((a, b) => a - b);
  const byEnter = [...input.objects].sort((a, b) => a.enter - b.enter);
  let live: LintObject[] = [];
  let next = 0;
  for (let i = 0; i + 1 < cuts.length; i++) {
    const t = cuts[i]!;
    while (next < byEnter.length && byEnter[next]!.enter <= t) live.push(byEnter[next++]!);
    live = live.filter((o) => o.exit > t);
    time[largest(live)?.register ?? 'empty'] += cuts[i + 1]! - t;
  }
  for (const k of Object.keys(time) as (keyof Shares)[]) time[k] /= Math.max(1, input.total);
  return time;
}

export function lint(input: LintInput, out: Diagnostics): Shares {
  const profile = profileOf(input.profile);
  const shares = registerShares(input);

  if (shares.spatial3d > profile.max3d) out.add('MDE8_LINT_3D_SHARE', { measured: { pct: pct(shares.spatial3d), maxPct: pct(profile.max3d) }, rootCause: `La 3D occupe ${pct(shares.spatial3d)} % du film.`, suggestedFix: 'Garder la 3D pour quelques plans courts dont le rôle est précis.' });
  const range = (code: 'MDE8_LINT_EDITORIAL_SHARE' | 'MDE8_LINT_MEDIA_SHARE' | 'MDE8_LINT_ACTOR_SHARE', name: string, v: number, r: number[] | null) => {
    if (r && (v < r[0]! || v > r[1]!)) out.add(code, { measured: { pct: pct(v), minPct: pct(r[0]!), maxPct: pct(r[1]!) }, rootCause: `${name} : ${pct(v)} % du film.`, suggestedFix: 'Relire les fonctions des beats et leur image, pas seulement le quota.' });
  };
  range('MDE8_LINT_EDITORIAL_SHARE', 'Éditorial et données', shares.editorial, profile.editorial);
  if (shares.media < RULES.minMediaShare) out.add('MDE8_LINT_MEDIA_TOO_LOW', { measured: { pct: pct(shares.media), minPct: pct(RULES.minMediaShare) }, rootCause: `Les images réelles n’occupent que ${pct(shares.media)} % du film.`, suggestedFix: 'Montrer des lieux, documents ou archives sur les beats de contexte.' });
  else range('MDE8_LINT_MEDIA_SHARE', 'Médias réels', shares.media, profile.media);
  range('MDE8_LINT_ACTOR_SHARE', 'Personnages', shares.actor, profile.actor);

  for (const o of input.objects) {
    if (o.register !== 'spatial3d') continue;
    const at = { sceneKey: o.sceneKey, objectKey: o.key };
    const sec = tickToSec(o.exit - o.enter);
    if (sec > RULES.threeD.maxShotSec) out.add('MDE8_LINT_3D_SHOT_TOO_LONG', { ...at, measured: { sec, maxSec: RULES.threeD.maxShotSec }, rootCause: `Ce plan 3D dure ${sec} s.`, suggestedFix: 'Le raccourcir, puis continuer l’idée en 2D ou avec un média réel.' });
    if (!o.purpose || !RULES.threeD.purposes.includes(o.purpose)) out.add('MDE8_LINT_3D_NO_PURPOSE', { ...at, rootCause: 'Rien ne justifie la 3D ici.', suggestedFix: 'Déclarer purpose (relief, emblem, data-to-world), ou choisir une autre image.' });
    if (o.dataWithout2d) out.add('MDE8_LINT_3D_DATA_WITHOUT_2D', { ...at, rootCause: 'Une donnée n’est lisible qu’en 3D.', suggestedFix: 'Montrer d’abord la valeur dans un graphique 2D, puis le citer dans readsFrom.' });
  }

  // Composition of each beat, taken on its last moment.
  const composition = input.beats.map((b) => {
    const seen = input.objects.filter((o) => visible(o, b.end - 1));
    return { b, seen, signature: `${seen.map((o) => `${o.kind}@${o.place}`).sort().join('+')}|${b.framing}` };
  });
  const maxRow = RULES.maxSameCompositionInARow;
  for (let i = 0; i < composition.length;) {
    let j = i + 1;
    while (j < composition.length && composition[j]!.signature === composition[i]!.signature) j++;
    if (j - i > maxRow) out.add('MDE8_LINT_REPEATED_COMPOSITION', { sceneKey: composition[i]!.b.sceneKey, measured: { inARow: j - i, max: maxRow }, rootCause: `${j - i} beats de suite ont la même composition.`, suggestedFix: 'Changer ce qui est montré ou le cadrage. Renommer un élément n’y change rien.' });
    i = j;
  }
  for (const act of new Set(input.beats.map((b) => b.actKey))) {
    const list = composition.filter((c) => c.b.actKey === act);
    if (list.length < RULES.dominantKindMinBeats) continue;
    const count = new Map<string, number>();
    for (const c of list) {
      const main = largest(c.seen)?.kind;
      if (main) count.set(main, (count.get(main) ?? 0) + 1);
    }
    for (const [kind, n] of count) {
      if (n / list.length > RULES.maxDominantKindShare) out.add('MDE8_LINT_DOMINANT_KIND', { measured: { pct: pct(n / list.length), maxPct: pct(RULES.maxDominantKindShare) }, rootCause: `« ${kind} » domine ${n} beats sur ${list.length} dans l’acte « ${act} ».`, suggestedFix: 'Varier les images selon la fonction de chaque phrase.' });
    }
  }

  // Stillness: only content changes and motivated camera moves count.
  const active = [...input.objects.flatMap((o) => o.changes), ...input.moves.filter((m) => m.motivated).map((m) => [m.start, m.end] as [Tick, Tick])].sort((a, b) => a[0] - b[0]);
  const gaps: [Tick, Tick][] = [];
  let until = 0;
  for (const [a, b] of [...active, [input.total, input.total] as [Tick, Tick]]) {
    if (a > until) gaps.push([until, a]);
    until = Math.max(until, b);
  }
  const worst = new Map<string, [Tick, Tick]>();
  let lastBreath = -Infinity;
  for (const [a, b] of gaps) {
    if (b - a <= secToTick(RULES.maxStaticSec)) continue;
    const beats = input.beats.filter((x) => x.start < b && x.end > a);
    const breath = b - a <= secToTick(RULES.breath.maxSec) && beats.length > 0 && beats.every((x) => x.function !== null && RULES.breath.functions.includes(x.function));
    if (!breath) {
      const key = beats[0]?.sceneKey ?? '';
      const known = worst.get(key);
      if (!known || b - a > known[1] - known[0]) worst.set(key, [a, b]);
      continue;
    }
    if (a - lastBreath < secToTick(RULES.breath.perSec)) out.add('MDE8_LINT_BREATH_TOO_FREQUENT', { sceneKey: beats[0]!.sceneKey, measured: { sinceLastSec: tickToSec(a - lastBreath) }, rootCause: 'Deux pauses visuelles trop rapprochées.', suggestedFix: 'Garder la pause la plus utile et faire évoluer l’autre plan.' });
    lastBreath = a;
  }
  for (const [sceneKey, [a, b]] of worst) out.add('MDE8_LINT_STATIC_SHOT', { sceneKey, measured: { sec: tickToSec(b - a), maxSec: RULES.maxStaticSec, atSec: tickToSec(a) }, rootCause: `Rien ne change à l’image pendant ${tickToSec(b - a)} s.`, suggestedFix: 'Faire évoluer le contenu sur un mot (« on »), ou couper le beat en deux idées.' });

  // Camera.
  for (const sceneKey of new Set(input.moves.filter((m) => !m.motivated).map((m) => m.sceneKey))) {
    const n = input.moves.filter((m) => m.sceneKey === sceneKey && !m.motivated).length;
    out.add('MDE8_LINT_UNMOTIVATED_CAMERA', { sceneKey, measured: { moves: n }, rootCause: `${n} mouvement(s) de caméra sans nouveau sujet ni déclencheur.`, suggestedFix: 'Utiliser mode "hold" et faire évoluer le contenu.' });
  }
  const flips: { at: Tick; sceneKey: string; sequence: string | undefined }[] = [];
  const eps = { x: 0.01, y: 0.01, zoom: 0.01, roll: 0.2 };
  // A trajectory ends where the sequence does: a cut is not a reversal.
  const sequenceOf = new Map(input.scenes.map((s) => [s.key, s.sequenceKey]));
  let last: Partial<Record<keyof LintMove['delta'], number>> = {};
  let sequence: string | undefined;
  for (const m of [...input.moves].sort((a, b) => a.start - b.start)) {
    if (sequenceOf.get(m.sceneKey) !== sequence) last = {};
    sequence = sequenceOf.get(m.sceneKey);
    let flipped = false;
    for (const axis of Object.keys(eps) as (keyof LintMove['delta'])[]) {
      const v = m.delta[axis];
      if (Math.abs(v) < eps[axis]) continue;
      if (last[axis] !== undefined && Math.sign(last[axis]) !== Math.sign(v)) flipped = true;
      last[axis] = v;
    }
    if (flipped) flips.push({ at: m.start, sceneKey: m.sceneKey, sequence });
  }
  const shaky = new Map<string, number>();
  for (const [i, f] of flips.entries()) {
    const n = flips.slice(i).filter((x) => x.sequence === f.sequence && x.at - f.at <= secToTick(RULES.cameraReversals.windowSec)).length;
    if (n > RULES.cameraReversals.max) shaky.set(f.sceneKey, Math.max(shaky.get(f.sceneKey) ?? 0, n));
  }
  for (const [sceneKey, n] of shaky) out.add('MDE8_LINT_CAMERA_OSCILLATION', { sceneKey, measured: { reversals: n, windowSec: RULES.cameraReversals.windowSec }, rootCause: `La caméra change ${n} fois de sens en ${RULES.cameraReversals.windowSec} s.`, suggestedFix: 'Garder un seul mouvement par idée.' });

  const passages = input.scenes.filter((s, i) => i > 0 && input.scenes[i - 1]!.sequenceKey === s.sequenceKey);
  if (passages.length) {
    const share = passages.filter((s) => s.linkedToPrevious).length / passages.length;
    if (share < RULES.minLinkedScenes) out.add('MDE8_LINT_UNLINKED_SCENES', { measured: { pct: pct(share), minPct: pct(RULES.minLinkedScenes) }, rootCause: `${pct(share)} % des passages entre scènes sont reliés.`, suggestedFix: 'Porter un objet avec sharedKey, ou enchaîner par un travelling (mode "track").' });
  }
  return shares;
}
