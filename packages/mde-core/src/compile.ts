import crypto from 'node:crypto';
import { Diagnostics, type Diagnostic } from './diagnostics.ts';
import { evalTrack, type CameraPose, type IrObject, type IrProject, type IrResource, type IrSequence, type Rect, type Track } from './ir.ts';
import type { IrStation } from './staging.ts';
import { contains, estimateProbe, framePose, overlapArea, placeObject, project as toScreen, shiftPlaced, STAGE, STATION_PITCH, type MeasureProbe } from './layout.ts';
import { lintIr } from './lint-ir.ts';
import { RULES } from './rules.ts';
import { chooseMood, chooseTransition, type Mood, type TransitionStyle } from './staging.ts';
import { partsOf, registerOf, transcriptSchema, type Beat, type SceneObject } from './schema.ts';
import { checkStructure, parseProject, type CompileInput } from './structure.ts';
import { fpsOf, frameToTick, nearestFrame, secToTick, snap, ticksPerFrame, tickToSec, type Tick } from './ticks.ts';
import { findPhrase, tokenize, transcriptTokens, type Token } from './words.ts';

export interface CompileResult { ok: boolean; diagnostics: Diagnostic[]; ir: IrProject | null }

const ENTER = 0.45;
const EXIT = 0.4;
const MORPH = 0.7;
const SEGMENT_SEC = 10;
/** Long enough to be read as a movement, short enough not to hold back the voice. */
const PASSAGE = 0.85;

interface TimedBeat { beat: Beat; path: string; sceneKey: string; from: number; to: number; start: Tick; end: Tick }

const CHARTS = new Set(['bar-chart', 'line-chart', 'donut']);
const IMAGES = new Set(['photo', 'clip', 'document']);
/** Shapes the stage knows how to turn into one another. */
export function canMorph(from: SceneObject, to: SceneObject, viaPart: boolean): boolean {
  if (viaPart) return from.kind === 'number' && CHARTS.has(to.kind);
  return (from.kind === to.kind && (from.kind === 'number' || from.kind === 'text')) || (IMAGES.has(from.kind) && IMAGES.has(to.kind));
}

export function compileProject(input: CompileInput, options: { probe?: MeasureProbe } = {}): CompileResult {
  const out = new Diagnostics();
  const probe = options.probe ?? estimateProbe;
  const done = (ir: IrProject | null): CompileResult => ({ ok: out.ok && ir !== null, diagnostics: out.items, ir });

  // 1-3. Shape, contracts, references.
  const p = parseProject(input.project, out);
  if (!p) return done(null);
  const assets = input.assets ?? {};
  checkStructure(p, assets, out);

  // 4. Narration to ticks.
  if (input.transcript === null) {
    out.add('MDE8_TRANSCRIPT_INVALID', { propertyPath: 'transcriptRef', rootCause: `Transcription absente : ${p.transcriptRef}.`, suggestedFix: 'Aligner la narration mot à mot et enregistrer transcript.aligned.json à cet endroit.' });
    return done(null);
  }
  const tr = transcriptSchema.safeParse(input.transcript);
  if (!tr.success) {
    out.add('MDE8_TRANSCRIPT_INVALID', { propertyPath: 'transcript', rootCause: `Transcription illisible : ${tr.error.issues[0]?.path.join('.')} ${tr.error.issues[0]?.message}.`, suggestedFix: 'Fournir un transcript.aligned.json complet.' });
    return done(null);
  }
  const words = transcriptTokens(tr.data, out);
  if (!words) return done(null);
  const { tokens } = words;
  const fps = fpsOf(p.fps);
  const perFrame = ticksPerFrame(fps);
  const totalTicks = Math.ceil(words.total / perFrame) * perFrame;
  const at = (sec: number): Tick => snap(secToTick(sec), fps);

  const anchorOk = (token: Token, sceneKey: string, propertyPath: string, objectKey?: string) => {
    if (token.confidence >= RULES.minAnchorConfidence || token.reviewed) return;
    out.add('MDE8_ANCHOR_LOW_CONFIDENCE', {
      sceneKey, propertyPath, ...(objectKey ? { objectKey } : {}), measured: { confidence: token.confidence },
      rootCause: `Le mot « ${token.t} » est mal reconnu dans l’audio.`, suggestedFix: 'Vérifier ce mot à l’écoute et le marquer relu, ou choisir un autre mot.',
    });
  };

  const timed = new Map<Beat, TimedBeat>();
  const ordered: TimedBeat[] = [];
  const silences = new Map<number, string[]>();
  let cursor = 0;
  for (const [a, act] of p.acts.entries()) for (const [q, seq] of act.sequences.entries()) for (const [s, scene] of seq.scenes.entries()) for (const [b, beat] of scene.beats.entries()) {
    const path = `acts[${a}].sequences[${q}].scenes[${s}].beats[${b}]`;
    const said = tokenize(beat.say);
    if (!said.length) {
      // Interludes share the silence between the last word and the next one.
      const from = cursor ? tokens[cursor - 1]!.end : 0;
      silences.set(cursor, [...(silences.get(cursor) ?? []), path]);
      const nth = silences.get(cursor)!.length;
      const t: TimedBeat = { beat, path, sceneKey: scene.key, from: cursor, to: cursor, start: snap(from, fps), end: totalTicks };
      if (nth === 1 && ordered.length) ordered.at(-1)!.end = t.start;
      ordered.push(t);
      timed.set(beat, t);
      continue;
    }
    const bad = said.findIndex((t, k) => tokens[cursor + k]?.t !== t);
    if (bad >= 0) {
      const heard = tokens.slice(cursor + Math.max(0, bad), cursor + Math.max(0, bad) + 5).map((t) => t.t).join(' ');
      out.add('MDE8_SAY_MISMATCH', {
        sceneKey: scene.key, propertyPath: `${path}.say`,
        rootCause: `Le texte écrit « ${said.slice(Math.max(0, bad), bad + 5).join(' ')} » ne correspond pas à l’audio « ${heard || 'fin de la narration'} ».`,
        suggestedFix: 'Copier mot pour mot la suite de la narration.',
      });
      return done(null);
    }
    const t: TimedBeat = { beat, path, sceneKey: scene.key, from: cursor, to: cursor + said.length, start: ordered.length ? snap(tokens[cursor]!.start, fps) : 0, end: totalTicks };
    if (ordered.length) {
      ordered.at(-1)!.end = t.start;
      anchorOk(tokens[cursor]!, scene.key, `${path}.say`);
    }
    ordered.push(t);
    timed.set(beat, t);
    cursor = t.to;
  }
  if (cursor < tokens.length) {
    out.add('MDE8_NARRATION_NOT_COVERED', {
      measured: { missingWords: tokens.length - cursor, atSec: tickToSec(tokens[cursor]!.start) },
      rootCause: `La narration continue après le dernier beat : « ${tokens.slice(cursor, cursor + 6).map((t) => t.t).join(' ')}… ».`,
      suggestedFix: 'Ajouter des beats jusqu’à la fin du texte.',
    });
    return done(null);
  }
  for (const [word, paths] of silences) {
    const group = ordered.filter((t) => paths.includes(t.path));
    const from = group[0]!.start;
    const to = word < tokens.length ? snap(tokens[word]!.start, fps) : totalTicks;
    group.forEach((t, i) => {
      t.start = snap(from + ((to - from) * i) / group.length, fps);
      t.end = i + 1 < group.length ? snap(from + ((to - from) * (i + 1)) / group.length, fps) : to;
    });
  }
  for (const t of ordered) {
    const sec = tickToSec(t.end - t.start);
    if (sec < RULES.beatSec.min || sec > RULES.beatSec.max) {
      out.add('MDE8_BEAT_DURATION', { sceneKey: t.sceneKey, propertyPath: t.path, measured: { sec }, rootCause: `Ce beat dure ${sec} s ; attendu : ${RULES.beatSec.min} à ${RULES.beatSec.max} s.`, suggestedFix: sec > RULES.beatSec.max ? 'Le couper en deux idées.' : 'Le fusionner avec son voisin.' });
    }
  }

  const wordTick = (on: string, t: TimedBeat, propertyPath: string, objectKey: string): Tick => {
    const needle = tokenize(on);
    const hits = findPhrase(tokens, needle, t.from, t.to);
    const where = { sceneKey: t.sceneKey, objectKey, propertyPath };
    if (hits.length !== 1) {
      if (hits.length) out.add('MDE8_WORD_AMBIGUOUS', { ...where, measured: { occurrences: hits.length }, rootCause: `« ${on} » est prononcé ${hits.length} fois dans ce beat.`, suggestedFix: 'Citer un mot de plus pour lever le doute.' });
      else out.add('MDE8_WORD_NOT_FOUND', { ...where, rootCause: `« ${on} » n’est pas prononcé dans ce beat.`, suggestedFix: 'Citer un mot présent dans « say ».' });
      return t.start;
    }
    anchorOk(tokens[hits[0]!]!, t.sceneKey, propertyPath, objectKey);
    return Math.max(t.start, snap(tokens[hits[0]!]!.start, fps));
  };

  // 5-6. Measure and resolve, one continuous stage per sequence.
  const sequences: IrSequence[] = [];
  const depth = p.$schema === 'mde/v9';
  const moods: Mood[] = [];
  let stationCount = 0;
  const passages: { style: TransitionStyle; sceneKey: string }[] = [];
  const lastSequence = p.acts.at(-1)!.sequences.at(-1)!;
  const resources: IrResource[] = [];
  for (const act of p.acts) {
    const anchors: IrObject[] = [];
    const actEnd = timed.get(act.sequences.at(-1)!.scenes.at(-1)!.beats.at(-1)!)!.end;
    for (const seq of act.sequences) {
      const first = timed.get(seq.scenes[0]!.beats[0]!)!;
      const end = timed.get(seq.scenes.at(-1)!.beats.at(-1)!)!.end;
      const ir: IrSequence = { key: seq.key, actKey: act.key, start: first.start, end, scenes: [], objects: [], camera: [], cameraMoves: [], moves: [], stations: [], transitions: [], curtain: { in: depth && sequences.length > 0, out: depth && seq !== lastSequence }, segments: [] };
      const source = new Map<string, { o: SceneObject; obj: IrObject; sceneIndex: number; path: string }>();

      // A scene that receives a shared object stays on the same spot; any other idea gets a new one.
      const stations: number[] = [];
      seq.scenes.forEach((scene, i) => {
        const carried = new Set(i ? seq.scenes[i - 1]!.beats.flatMap((b) => b.show).filter((o) => o.lifecycle === 'morph-carrier').map((o) => o.sharedKey) : []);
        const linked = scene.beats.some((b) => b.show.some((o) => [o.sharedKey, ...partsOf(o).map((d) => d.sharedKey)].some((k) => k && carried.has(k))));
        stations.push(i ? stations[i - 1]! + (linked ? 0 : 1) : 0);
      });

      for (const an of anchors) ir.objects.push({ ...structuredClone(an), life: { enter: ir.start, settled: ir.start, exitStart: end, exit: end }, opacity: [{ at: ir.start, value: 1, ease: 'hold' }] });

      seq.scenes.forEach((scene, sceneIndex) => {
        const beats = scene.beats.map((b) => timed.get(b)!);
        const sceneEnd = beats.at(-1)!.end;
        ir.scenes.push({ key: scene.key, idea: scene.idea, start: beats[0]!.start, end: sceneEnd, beats: beats.map((t) => ({ key: t.beat.key, sceneKey: scene.key, function: t.beat.function, start: t.start, end: t.end, framing: t.beat.camera.framing, subject: t.beat.camera.subject })) });
        for (const t of beats) t.beat.show.forEach((o, i) => {
          const path = `${t.path}.show[${i}]`;
          const originX = o.lifecycle === 'act-anchor' ? 0 : stations[sceneIndex]! * STATION_PITCH;
          const placed = shiftPlaced(placeObject(o, probe, depth), originX);
          const where = { sceneKey: scene.key, objectKey: o.key, propertyPath: path };
          if (placed.overflow) {
            out.add('MDE8_TEXT_OUT_OF_SAFE_AREA', { ...where, measured: { overflowPx: placed.overflow.px, basis: probe.basis }, rootCause: `« ${placed.overflow.text} » dépasse sa zone de ${placed.overflow.px} px.`, suggestedFix: 'Raccourcir le texte, réduire « size » ou choisir une zone plus large.' });
          }
          for (const x of placed.texts) {
            const lines = x.text.split('\n');
            if (x.role === 'title' && lines.length > 1 && !lines.at(-1)!.includes(' ')) out.add('MDE8_TITLE_WIDOW', { ...where, measured: { basis: probe.basis }, rootCause: `« ${lines.at(-1)} » reste seul sur la dernière ligne.`, suggestedFix: 'Raccourcir ou reformuler le titre.' });
          }
          const enter = o.on ? wordTick(o.on, t, `${path}.on`, o.key) : t.start;
          const until = o.until ?? (o.exitMotion === 'cut-with-scene' ? 'scene' : 'beat');
          const exit = o.lifecycle === 'act-anchor' ? Math.min(actEnd, end) : o.lifecycle === 'morph-carrier' || until === 'scene' ? sceneEnd : t.end;
          const cut = o.exitMotion === 'cut-with-scene' || o.lifecycle === 'act-anchor';
          const exitStart = cut ? exit : Math.max(enter, exit - at(EXIT));
          const settled = Math.min(enter + at(ENTER), exitStart);
          const slotEnter: Record<string, Tick> = {};
          // An object that stays for the scene may react to any later word of that scene.
          const span = until === 'scene' ? { ...t, to: beats.at(-1)!.to } : t;
          for (const part of partsOf(o)) slotEnter[part.id] = part.on ? wordTick(part.on, span, `${path}.${part.id}.on`, `${o.key}.${part.id}`) : enter;
          const register = registerOf(o.kind);
          const obj: IrObject = {
            key: o.key, kind: o.kind, register, owner: `${scene.key}/${t.beat.key}`, sceneKey: scene.key,
            life: { enter, settled, exitStart, exit }, lifecycle: o.lifecycle, exitMotion: o.exitMotion ?? null, place: o.place,
            z: register === 'media' ? 1 : register === 'spatial3d' ? 2 : register === 'editorial' ? 3 : 4,
            box: [{ at: enter, value: placed.box, ease: 'hold' }],
            opacity: [{ at: enter, value: 0, ease: 'hold' }, { at: settled, value: 1, ease: 'smooth' }, ...(cut ? [] : [{ at: exitStart, value: 1, ease: 'hold' as const }, { at: exit, value: 0, ease: 'smooth' as const }])],
            slots: placed.slots, slotEnter, texts: placed.texts, shapes: placed.shapes, originX, onMedia: false, props: o,
          };
          ir.objects.push(obj);
          source.set(o.key, { o, obj, sceneIndex, path });
          if (o.lifecycle === 'act-anchor') anchors.push(obj);
          if (o.kind === 'clip' || o.kind === 'scene3d') resources.push({ id: `${seq.key}/${o.key}`, type: o.kind === 'clip' ? 'video' : 'scene3d', owner: obj.owner, acquire: enter, release: exit });
        });
      });

      // Magic moves: one carrier, exactly one destination, in the next scene.
      const linked = new Set<string>();
      for (const { o, obj, sceneIndex, path } of source.values()) {
        if (!o.sharedKey) continue;
        const where = { sceneKey: obj.sceneKey, objectKey: o.key, propertyPath: `${path}.sharedKey` };
        if (o.lifecycle !== 'morph-carrier') continue;
        const targets = [...source.values()].filter((x) => x.sceneIndex === sceneIndex + 1).flatMap((x) => [
          ...(x.o.sharedKey === o.sharedKey ? [{ x, part: null as string | null }] : []),
          ...partsOf(x.o).filter((d) => d.sharedKey === o.sharedKey).map((d) => ({ x, part: d.id })),
        ]);
        if (targets.length !== 1) {
          out.add('MDE8_SHAREDKEY_UNPAIRED', { ...where, measured: { destinations: targets.length }, rootCause: `« ${o.sharedKey} » a ${targets.length} destination(s) dans la scène suivante ; il en faut une.`, suggestedFix: 'Mettre ce sharedKey sur un seul objet ou une seule valeur de la scène suivante, dans la même séquence.' });
          continue;
        }
        const { x, part } = targets[0]!;
        linked.add(`${x.o.key}|${part ?? ''}`);
        if (!canMorph(o, x.o, part !== null)) {
          out.add('MDE8_SHAREDKEY_PAIR_UNSUPPORTED', { ...where, rootCause: `Un objet « ${o.kind} » ne sait pas devenir « ${x.o.kind}${part ? `.${part}` : ''} ».`, suggestedFix: 'Paires possibles : nombre vers nombre, nombre vers valeur de graphique, texte vers texte, image vers image. Sinon, utiliser un travelling.' });
          continue;
        }
        const arrive = part ? x.obj.slotEnter[part]! : x.obj.life.enter;
        const moveEnd = Math.min(Math.max(arrive, x.obj.life.enter + at(MORPH / 2)), x.obj.life.exit);
        const moveStart = Math.max(obj.life.enter, moveEnd - at(MORPH));
        const media = obj.register === 'media';
        const [a, b] = [obj.texts[0], x.obj.texts.find((q) => (part ? q.part === part && q.role === 'value' : true))];
        if (!media && (!a || !b)) throw new Error(`Magic move ${o.key}: no text to carry`);
        const fromRect = media ? obj.box[0]!.value : a!.box;
        const toRect = media ? x.obj.box[0]!.value : b!.box;
        obj.life = { ...obj.life, settled: Math.min(obj.life.settled, moveStart), exitStart: moveStart, exit: moveEnd };
        obj.opacity = [{ at: obj.life.enter, value: 0, ease: 'hold' }, { at: obj.life.settled, value: 1, ease: 'smooth' }, { at: moveEnd, value: 1, ease: 'hold' }];
        // The shape grows while the figure travels, and is full when it lands.
        // It lands on something already settled, so nothing shifts under it.
        x.obj.life.settled = Math.min(x.obj.life.exitStart, moveEnd);
        x.obj.opacity[1] = { ...x.obj.opacity[1]!, at: x.obj.life.settled };
        if (part) x.obj.slotEnter[part] = Math.max(x.obj.life.enter, moveEnd - at(MORPH / 2));
        ir.moves.push({ sharedKey: o.sharedKey, from: o.key, to: part ? `${x.o.key}.${part}` : x.o.key, start: moveStart, end: moveEnd, fromRect, toRect,
          path: [{ at: moveStart, value: fromRect, ease: 'hold' }, { at: moveEnd, value: toRect, ease: 'smooth' }],
          content: media ? { type: 'media' } : { type: 'text', fromId: a!.id, toId: b!.id } });
      }
      for (const { o, obj, path } of source.values()) {
        const orphan = [...(o.sharedKey && o.lifecycle !== 'morph-carrier' ? [''] : []), ...partsOf(o).filter((d) => d.sharedKey).map((d) => d.id)].filter((part) => !linked.has(`${o.key}|${part}`));
        if (orphan.length) out.add('MDE8_SHAREDKEY_UNPAIRED', { sceneKey: obj.sceneKey, objectKey: o.key, propertyPath: path, measured: { destinations: 0 }, rootCause: 'Ce sharedKey attend un objet porté dans la scène précédente, qui n’existe pas.', suggestedFix: 'Mettre un objet "morph-carrier" avec le même sharedKey dans la scène précédente, ou retirer la clé.' });
      }

      for (const o of ir.objects) o.onMedia = o.register !== 'media' && ir.objects.some((m) => m.register === 'media' && m.place === 'full' && m.originX === o.originX && m.life.enter < o.life.exit && m.life.exit > o.life.enter);

      if (depth) seq.scenes.forEach((scene, i) => {
        const originX = stations[i]! * STATION_PITCH;
        const { start, end: until } = ir.scenes[i]!;
        const known = ir.stations.find((x) => x.originX === originX);
        if (known) { known.end = until; return; }
        const full = scene.beats[0]!.show.some((o) => o.place === 'full');
        // Behind a full picture nothing shows: it neither uses nor breaks the alternation.
        const mood = scene.mood ?? (full ? 'night' : chooseMood(scene.beats[0]!.function, moods));
        if (!full) moods.push(mood);
        ir.stations.push({ originX, mood, decor: full ? null : scene.decor ?? null, full, start, end: until, index: stationCount++ });
      });

      resolveCamera(ir, seq.scenes.flatMap((s) => s.beats.map((b) => timed.get(b)!)));
      for (const { o, obj, path } of source.values()) {
        const r = resources.find((x) => x.id === `${seq.key}/${o.key}`);
        if (r) r.release = obj.life.exit;
        if (o.kind !== 'clip') continue;
        const have = assets[o.asset]?.durationSec;
        const need = tickToSec(obj.life.exit - obj.life.enter);
        if (have !== undefined && have < need) out.add('MDE8_MEDIA_TOO_SHORT', { sceneKey: obj.sceneKey, objectKey: o.key, propertyPath: path, measured: { clipSec: have, neededSec: need }, rootCause: `Le clip dure ${have} s mais reste ${need} s à l’écran.`, suggestedFix: 'Raccourcir le beat ou ajouter un second plan. Pas de boucle.' });
      }
      checkSpace(ir);
      ir.segments = segment(ir);
      sequences.push(ir);
    }
  }

  function resolveCamera(ir: IrSequence, beats: TimedBeat[]): void {
    let pose: CameraPose | null = null;
    let previousSubject = '';
    let station = 0;
    for (const t of beats) {
      const cam = t.beat.camera;
      const where = { sceneKey: t.sceneKey, objectKey: cam.subject, propertyPath: `${t.path}.camera` };
      const [objectKey = '', part] = cam.subject.split('.');
      const obj = ir.objects.find((o) => o.key === objectKey);
      if (!obj || (part && !obj.slots[part])) {
        out.add('MDE8_SUBJECT_UNKNOWN', { ...where, rootCause: `La caméra vise « ${cam.subject} », introuvable dans la séquence.`, suggestedFix: 'Citer la clé d’un objet montré, ou « objet.élément ».' });
        continue;
      }
      if (obj.life.enter >= t.end || obj.life.exit <= t.start) {
        out.add('MDE8_SUBJECT_NOT_VISIBLE', { ...where, rootCause: `« ${cam.subject} » n’est pas à l’écran pendant ce beat.`, suggestedFix: 'Viser un objet visible, ou prolonger celui-ci avec until "scene".' });
        continue;
      }
      const subject: Rect = part ? obj.slots[part]! : obj.box[0]!.value;
      const full = obj.place === 'full' && !part;
      const local = (r: Rect): Rect => ({ ...r, x: r.x - obj.originX });
      let target = full ? { cx: STAGE.w / 2, cy: STAGE.h / 2, zoom: cam.mode === 'push' ? 1.06 : 1 } : framePose(local(cam.mode === 'reveal' ? obj.box[0]!.value : subject), cam.framing);
      if (!target) {
        out.add('MDE8_FRAMING_IMPOSSIBLE', { ...where, measured: { subjectWidthPx: Math.round(subject.w) }, rootCause: `« ${cam.subject} » est trop petit pour un cadrage « ${cam.framing} ».`, suggestedFix: 'Agrandir l’objet, viser son parent ou choisir un cadrage plus large.' });
        continue;
      }
      target = { ...target, cx: target.cx + obj.originX };
      const arrives = pose !== null && station !== obj.originX;
      const fresh = pose === null || cam.continuity === 'reset';
      const still = cam.mode === 'hold' || cam.mode === 'rack';
      if (!fresh && still) {
        if (arrives || (!full && !contains({ x: 0, y: 0, ...STAGE }, toScreen(subject, pose!)))) {
          out.add('MDE8_FRAMING_IMPOSSIBLE', { ...where, measured: { zoom: Number(pose!.zoom.toFixed(2)) }, rootCause: `Le cadre reste fixe mais « ${cam.subject} » en sort.`, suggestedFix: 'Utiliser track, pull ou reveal pour l’atteindre, ou continuity "reset" pour couper.' });
        }
        target = pose!;
      }
      const from: CameraPose = fresh ? (still || full ? target : { cx: obj.originX + STAGE.w / 2, cy: STAGE.h / 2, zoom: 1 }) : pose!;
      const station0 = station;
      station = obj.originX;
      if (fresh || !ir.camera.length) ir.camera.push({ at: t.start, value: from, ease: 'hold' });
      const distance = Math.hypot(target.cx - from.cx, target.cy - from.cy) / STAGE.w + Math.abs(Math.log(target.zoom / from.zoom));
      const trigger = [...ir.objects].filter((o) => o.owner === `${t.sceneKey}/${t.beat.key}`);
      let landed = t.start;
      const motivated = cam.subject !== previousSubject || trigger.length > 0;
      if (distance > 0.01 || cam.mode === 'rack') {
        const wanted = part ? obj.slotEnter[part]! : obj.life.enter;
        // A travel leaves on the first word: waiting would show an empty spot.
        const travels = arrives && !fresh;
        if (travels && depth) {
          const [a, b] = [station0, obj.originX].map((x) => ir.stations.find((s) => s.originX === x)!) as [IrStation, IrStation];
          const scene = p!.acts.flatMap((x) => x.sequences).flatMap((x) => x.scenes).find((x) => x.key === t.sceneKey)!;
          const style = scene.enter ?? chooseTransition({ fn: t.beat.function, kinds: t.beat.show.map((o) => o.kind), toFull: b.full, fromFull: a.full }, passages.map((x) => x.style));
          passages.push({ style, sceneKey: t.sceneKey });
          // The next set arrives with its first word. Until then we stay on what we were watching: an empty set says nothing.
          const first = Math.min(...ir.objects.filter((o) => o.originX === obj.originX).flatMap((o) => (o.slots && Object.keys(o.slotEnter).length ? Object.values(o.slotEnter) : [o.life.enter])));
          const begin = Math.max(t.start, Math.min(first - at(PASSAGE * 0.7), t.end - at(PASSAGE)));
          const end = Math.min(begin + at(PASSAGE), t.end);
          landed = end;
          a.end = Math.max(a.end, end);
          ir.transitions.push({ style, from: a.originX, to: b.originX, start: begin, end, pose: { ...from, cx: from.cx - a.originX } });
          ir.camera.push({ at: begin, value: from, ease: 'hold' }, { at: begin, value: target, ease: 'hold' });
          ir.cameraMoves.push({ beatKey: t.beat.key, sceneKey: t.sceneKey, mode: cam.mode, subject: cam.subject, start: begin, end, motivated });
          for (const o of ir.objects) linger(o, obj, t.start, end);
          pose = target;
          previousSubject = cam.subject;
          continue;
        }
        const start = travels ? t.start : Math.min(Math.max(t.start, wanted), t.end - perFrame);
        const length = cam.transitionStyle === 'cut' ? 0 : at(0.6 + Math.min(1, distance) * 1.2);
        const end = Math.min(start + length, t.end);
        landed = end;
        ir.camera.push({ at: start, value: from, ease: 'hold' }, { at: end, value: target, ease: cam.transitionStyle === 'snappy' ? 'snappy' : 'smooth' });
        ir.cameraMoves.push({ beatKey: t.beat.key, sceneKey: t.sceneKey, mode: cam.mode, subject: cam.subject, start, end, motivated });
        if (travels) for (const o of ir.objects) linger(o, obj, t.start, end);
      }
      pose = target;
      previousSubject = cam.subject;

      const cutOff = ir.objects.find((o) => o.place !== 'full' && o.key !== objectKey && o.lifecycle !== 'act-anchor' && Math.max(o.life.settled, landed) < Math.min(o.life.exitStart, t.end) && o.texts.some((l) => {
        const r = toScreen(l.box, target!);
        const frame = { x: 0, y: 0, ...STAGE };
        return overlapArea(r, frame) > 0 && !contains(frame, r);
      }));
      if (cutOff) out.add('MDE8_TEXT_CUT_BY_CAMERA', { ...where, objectKey: cutOff.key, rootCause: `Le cadrage coupe un texte de « ${cutOff.key} ».`, suggestedFix: 'Élargir le cadrage, ou faire sortir cet objet avant.' });
    }
    if (!ir.camera.length) ir.camera.push({ at: ir.start, value: { cx: STAGE.w / 2, cy: STAGE.h / 2, zoom: 1 }, ease: 'hold' });
  }

  /** During a travel, what we leave goes out with the frame, and what we reach is already there. */
  function linger(o: IrObject, subject: IrObject, start: Tick, end: Tick): void {
    if (o.lifecycle === 'act-anchor') return;
    if (o.originX !== subject.originX && o.life.exit === start) {
      o.life = { ...o.life, exitStart: end, exit: end };
      o.opacity = o.opacity.filter((k) => k.at <= o.life.settled);
    } else if (o.originX === subject.originX && o.life.enter === start && o.register === 'media') {
      o.life = { ...o.life, settled: start };
      o.opacity = [{ at: start, value: 1, ease: 'hold' }, ...o.opacity.filter((k) => k.at >= o.life.exitStart)];
    }
  }

  function checkSpace(ir: IrSequence): void {
    const solid = ir.objects.filter((o) => o.place !== 'full');
    for (const [i, a] of solid.entries()) for (const b of solid.slice(i + 1)) {
      // A carrier overlaps its destination on purpose.
      if (ir.moves.some((m) => [m.from, m.to.split('.')[0]].includes(a.key) && [m.from, m.to.split('.')[0]].includes(b.key))) continue;
      const together = Math.min(a.life.exitStart, b.life.exitStart) - Math.max(a.life.enter, b.life.enter);
      const [ra, rb] = [a.box[0]!.value, b.box[0]!.value];
      const share = overlapArea(ra, rb) / Math.max(1, Math.min(ra.w * ra.h, rb.w * rb.h));
      if (together > 0 && share > 0.01) {
        out.add('MDE8_COLLISION', { sceneKey: b.sceneKey, objectKey: b.key, measured: { overlapPct: Math.round(share * 100), togetherSec: tickToSec(together) }, rootCause: `« ${b.key} » recouvre « ${a.key} ».`, suggestedFix: 'Changer « place », ou faire sortir le premier avant l’entrée du second.' });
      }
    }
  }

  function segment(ir: IrSequence): IrSequence['segments'] {
    const size = Math.floor(secToTick(SEGMENT_SEC) / perFrame);
    const firstFrame = nearestFrame(ir.start, fps);
    const lastFrame = nearestFrame(ir.end, fps);
    const list: IrSequence['segments'] = [];
    for (let f = firstFrame; f < lastFrame; f += size) {
      const endFrame = Math.min(f + size, lastFrame);
      const [a, b] = [frameToTick(f, fps), frameToTick(endFrame, fps)];
      // What happens just outside can still show inside (a fading credit), hence the margin.
      const [lo, hi] = [a - secToTick(1), b + secToTick(1)];
      const near = <T,>(track: Track<T>) => track.filter((k, i) => (track[i + 1]?.at ?? Infinity) >= lo && (track[i - 1]?.at ?? -Infinity) <= hi);
      const content = fromStart({ frames: endFrame - f, fps, basis: probe.basis, objects: ir.objects.filter((o) => o.life.enter < hi && o.life.exit > lo), camera: near(ir.camera), moves: ir.moves.filter((m) => m.start < hi && m.end > lo),
        ...(depth ? { stations: ir.stations.filter((x) => x.start < hi && x.end > lo).map((x) => ({ ...x, start: x.start - a, end: x.end - a })), transitions: ir.transitions.filter((x) => x.start < hi && x.end > lo).map((x) => ({ ...x, start: x.start - a, end: x.end - a })), curtain: [ir.curtain.in && ir.start > lo ? ir.start - a : null, ir.curtain.out && ir.end < hi ? ir.end - a : null] } : {}) }, a);
      list.push({ index: list.length, startFrame: f, endFrame, fingerprint: crypto.createHash('sha256').update(JSON.stringify(content)).digest('hex').slice(0, 16) });
    }
    return list;
  }

  /** Same content, timed from the segment: moving a sequence in the film does not change its pictures. */
  function fromStart<T extends { objects: IrObject[]; camera: Track<CameraPose>; moves: IrSequence['moves'] }>(c: T, zero: Tick): T {
    const track = <V,>(t: Track<V>): Track<V> => t.map((k) => ({ ...k, at: k.at - zero }));
    const all = (r: Record<string, Tick>) => Object.fromEntries(Object.entries(r).map(([k, v]) => [k, v - zero]));
    return {
      ...c, camera: track(c.camera),
      objects: c.objects.map((o) => ({ ...o, life: all(o.life) as IrObject['life'], box: track(o.box), opacity: track(o.opacity), slotEnter: all(o.slotEnter) })),
      moves: c.moves.map((m) => ({ ...m, start: m.start - zero, end: m.end - zero, path: track(m.path) })),
    };
  }

  for (const type of ['video', 'scene3d'] as const) {
    const list = resources.filter((r) => r.type === type);
    for (const r of list) {
      const live = list.filter((x) => x.acquire <= r.acquire && x.release > r.acquire);
      if (live.length > RULES.resourcePeak[type]) {
        out.add('MDE8_RESOURCE_PEAK', { objectKey: r.id, measured: { atSec: tickToSec(r.acquire), simultaneous: live.length, max: RULES.resourcePeak[type] }, rootCause: `${live.length} ressources « ${type} » en même temps ; maximum ${RULES.resourcePeak[type]}.`, suggestedFix: 'Faire sortir un élément plus tôt.' });
        break;
      }
    }
  }

  const ir: IrProject = { schema: 'mde/v8-ir', title: p.title, look: depth ? 'depth' : 'flat', profile: p.profile, fps, width: 1920, height: 1080, totalTicks, measuredBy: probe.basis, sequences, resources };
  assertIr(ir);
  // A transition loses its meaning as soon as it becomes a habit.
  passages.forEach((x, i) => {
    if (i > 1 && passages[i - 1]!.style === x.style && passages[i - 2]!.style === x.style) out.add('MDE9_LINT_REPEATED_TRANSITION', { sceneKey: x.sceneKey, rootCause: `Trois transitions « ${x.style} » de suite.`, suggestedFix: 'Retirer « enter » pour laisser le moteur choisir, ou en citer une autre.' });
  });
  for (const style of new Set(passages.map((x) => x.style))) {
    const share = passages.filter((x) => x.style === style).length / passages.length;
    if (passages.length >= 10 && share > 0.35) out.add('MDE9_LINT_REPEATED_TRANSITION', { measured: { pct: Math.round(share * 100), maxPct: 35 }, rootCause: `« ${style} » sert à ${Math.round(share * 100)} % des passages du film.`, suggestedFix: 'Varier « enter », ou laisser le moteur choisir.' });
  }
  lintIr(ir, out);
  return done(ir);
}

/** `ensures` contracts. A failure here is a compiler bug, never an authoring mistake. */
export function assertIr(ir: IrProject): void {
  const perFrame = ticksPerFrame(ir.fps);
  const onFrame = (t: Tick, what: string) => { if (!Number.isSafeInteger(t) || t % perFrame !== 0) throw new Error(`IR: ${what} is not on a frame (${t})`); };
  let cursor = 0;
  for (const seq of ir.sequences) {
    if (seq.start !== cursor) throw new Error(`IR: gap before sequence ${seq.key}`);
    cursor = seq.end;
    for (const o of seq.objects) {
      const { enter, settled, exitStart, exit } = o.life;
      for (const [k, v] of Object.entries(o.life)) onFrame(v, `${o.key}.${k}`);
      if (!(enter <= settled && settled <= exitStart && exitStart <= exit && exit <= seq.end)) throw new Error(`IR: bad life for ${o.key}`);
    }
    for (const m of seq.moves) {
      const got = evalTrack(m.path, m.end);
      for (const k of ['x', 'y', 'w', 'h'] as const) if (Math.abs(got[k] - m.toRect[k]) > 1) throw new Error(`IR: ${m.from} misses ${m.to}`);
    }
    for (const track of [seq.camera, ...seq.objects.flatMap((o) => [o.box, o.opacity])]) {
      for (let i = 1; i < track.length; i++) if (track[i]!.at < track[i - 1]!.at) throw new Error(`IR: unsorted track in ${seq.key}`);
    }
  }
  if (cursor !== ir.totalTicks) throw new Error('IR: sequences do not cover the film');
}
