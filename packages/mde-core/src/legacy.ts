/**
 * Reads MDE v5/v6/v7 storyboards. It recovers texts, data and order, never the staging:
 * these formats hold seconds and coordinates, not spoken words or intentions.
 */
import { Diagnostics, type Diagnostic } from './diagnostics.ts';
import { lint, type LintInput, type LintObject, type Shares } from './lint.ts';
import type { ProfileName } from './rules.ts';
import type { Register } from './schema.ts';
import { secToTick, type Tick } from './ticks.ts';

type Json = Record<string, any>;
interface FlatScene { scene: Json; key: string; actKey: string; sequenceKey: string }

/** Layout → what the viewer sees: kind and share of the frame. */
const LAYOUTS: Record<string, { kind: string; register: Register; area: number }> = {
  'kinetic-text': { kind: 'text', register: 'editorial', area: 0.35 },
  punchline: { kind: 'text', register: 'editorial', area: 0.35 },
  'chapter-card': { kind: 'text', register: 'editorial', area: 0.35 },
  'strikethrough-stamp': { kind: 'text', register: 'editorial', area: 0.35 },
  'before-after': { kind: 'matrix', register: 'editorial', area: 0.5 },
  'quote-cinema': { kind: 'quote', register: 'editorial', area: 0.35 },
  stats: { kind: 'number', register: 'editorial', area: 0.4 },
  'decomposition-tree': { kind: 'tree', register: 'editorial', area: 0.5 },
  'comparison-matrix': { kind: 'matrix', register: 'editorial', area: 0.5 },
  'timeline-rail': { kind: 'timeline', register: 'editorial', area: 0.5 },
  'donut-breakdown': { kind: 'donut', register: 'editorial', area: 0.5 },
  'data-chart': { kind: 'bar-chart', register: 'editorial', area: 0.5 },
  'flow-diagram': { kind: 'flow', register: 'editorial', area: 0.5 },
  'metaphor-diagram': { kind: 'flow', register: 'editorial', area: 0.5 },
  'video-overlay-card': { kind: 'clip', register: 'media', area: 0.9 },
  'character-stage': { kind: 'actor', register: 'actor', area: 0.5 },
  'isometric-voxel': { kind: 'scene3d', register: 'spatial3d', area: 0.5 },
  'spatial-3d': { kind: 'scene3d', register: 'spatial3d', area: 1 },
  'spatial-world': { kind: 'scene3d', register: 'spatial3d', area: 1 },
};
const METAPHORS: Record<string, string> = { 'balance-scale': 'balance', 'horizon-timeline': 'timeline', 'closed-circuit': 'flow', 'age-pyramid': 'bar-chart', 'pressure-gauge': 'number' };

const slug = (s: unknown, fallback: string) => String(s ?? '').normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/^(scene|ch|seq)\./, '').replace(/[^a-z0-9]+/g, '-').replace(/^[^a-z]+|-+$/g, '') || fallback;

export function flattenLegacy(doc: Json): FlatScene[] {
  const list: FlatScene[] = [];
  const push = (scene: Json, actKey: string, sequenceKey: string) => list.push({ scene, key: String(scene.key ?? scene.id ?? `scene-${list.length + 1}`), actKey, sequenceKey });
  for (const [c, ch] of (doc.chapters ?? []).entries()) {
    const actKey = String(ch.key ?? `acte-${c + 1}`);
    for (const [q, seq] of (ch.sequences ?? []).entries()) for (const s of seq.scenes ?? []) push(s, actKey, String(seq.key ?? `${actKey}.${q}`));
    for (const s of ch.scenes ?? []) push(s, actKey, `${actKey}.0`);
  }
  for (const s of doc.scenes ?? []) push(s, 'acte-1', 'acte-1.0');
  return list;
}

export interface LegacyReading { ok: boolean; shares: Shares; diagnostics: Diagnostic[]; input: LintInput }

export function readLegacy(doc: Json, profile?: ProfileName): LegacyReading {
  const scenes = flattenLegacy(doc);
  if (!scenes.length) throw new Error('Aucune scène trouvée : ce fichier n’est pas un storyboard MDE v5, v6 ou v7.');
  const input: LintInput = { profile: 'documentary.no-actor', total: 0, scenes: [], beats: [], objects: [], moves: [] };
  let start: Tick = 0;
  const grow = secToTick(0.45);
  for (const { scene, key, actKey, sequenceKey } of scenes) {
    const end = start + secToTick(Number(scene.durationSec ?? scene.minDuration ?? 5));
    const at = (sec: unknown) => Math.min(end, start + secToTick(Math.max(0, Number(sec ?? 0))));
    const layout = String(scene.layout ?? 'text');
    const shape = LAYOUTS[layout] ?? { kind: layout, register: 'editorial' as const, area: 0.5 };
    const kind = layout === 'metaphor-diagram' ? METAPHORS[scene.content?.kind] ?? 'flow' : shape.kind;
    input.scenes.push({ key, sequenceKey, linkedToPrevious: false });
    const cues: Json[] = scene.cues ?? scene.beats ?? [];
    const changes: [Tick, Tick][] = [[start, Math.min(end, start + grow)], ...cues.map((c): [Tick, Tick] => [at(c.atSec), Math.min(end, at(c.atSec) + grow)])];
    if (kind === 'clip') changes.push([start, end]);
    const main: LintObject = { key: `${key}/${layout}`, sceneKey: key, kind, register: shape.register, place: shape.area >= 0.9 ? 'full' : 'main', enter: start, exit: end, area: shape.area, changes };
    input.objects.push(main);

    if (layout === 'spatial-world') {
      const c: Json = scene.content ?? {};
      main.changes = [[start, Math.min(end, start + grow)]];
      for (const m of c.meshes ?? []) main.changes.push([at(m.enterSec), at(Number(m.enterSec ?? 0) + 0.45)]);
      const add = (list: Json[], kindOf: string, register: Register, area: (x: Json) => number) => list.forEach((x, i) => {
        const [enter, exit] = [at(x.enterSec), x.exitSec === undefined ? end : at(x.exitSec)];
        if (exit > enter) input.objects.push({ key: String(x.key ?? `${key}/${kindOf}-${i}`), sceneKey: key, kind: kindOf, register, place: 'free', enter, exit, area: area(x), changes: [[enter, Math.min(exit, enter + grow)]] });
      });
      add(c.plates ?? [], 'photo', 'media', (x) => (Number(x.widthPx ?? 560) * Number(x.heightPx ?? 350)) / (1920 * 1080));
      add(c.callouts ?? [], 'text', 'editorial', () => 0.06);
      // Zones only cut the shot into beats; their free-form names are ignored.
      const zones: Json[] = c.zones?.length ? c.zones : [{ startSec: 0, endSec: Infinity }];
      zones.forEach((z, i) => {
        const [a, b] = [at(z.startSec), i === zones.length - 1 ? end : at(z.endSec)];
        if (b > a) input.beats.push({ key: `${key}#${i + 1}`, sceneKey: key, actKey, function: null, framing: '', start: a, end: b });
      });
      const way: Json[] = c.cameraWaypoints ?? [];
      for (let i = 1; i < way.length; i++) {
        const [p, n] = [way[i - 1]!, way[i]!];
        const d = (axis: number) => (Number(n.eye[axis]) - Number(p.eye[axis])) / 1000;
        // A coordinate waypoint names no subject: nothing can justify the move.
        input.moves.push({ sceneKey: key, start: at(p.atSec), end: at(n.atSec), motivated: false, delta: { x: d(0), y: d(1), zoom: d(2), roll: Number(n.rollDeg ?? 0) - Number(p.rollDeg ?? 0) } });
      }
    } else {
      input.beats.push({ key, sceneKey: key, actKey, function: null, framing: '', start, end });
    }
    start = end;
  }
  input.total = start;
  input.profile = profile ?? (input.objects.some((o) => o.register === 'actor') ? 'documentary' : 'documentary.no-actor');
  const out = new Diagnostics();

  const shares = lint(input, out);
  return { ok: out.ok, shares, diagnostics: out.items, input };
}

const TODO = 'À compléter';
export interface MigrationNote { sceneKey: string; what: string; need: string }
export interface MigrationResult { project: Json; notes: MigrationNote[]; recovered: number; scenes: number }

const numberIn = (v: unknown): { value: number; unit: string } | null => {
  const m = String(v ?? '').replace(/[\u00a0\u202f]/g, ' ').match(/^\s*(?:≈\s*)?([+-]?\d[\d ]*(?:[.,]\d+)?)\s*(.*)$/);
  return m ? { value: Number(m[1]!.replace(/ /g, '').replace(',', '.')), unit: m[2]!.trim() } : null;
};

/** Best-effort draft in mde/v8. Missing knowledge becomes an explicit blank that the compiler refuses. */
export function migrateLegacy(doc: Json): MigrationResult {
  const flat = flattenLegacy(doc);
  const notes: MigrationNote[] = [];
  let recovered = 0;
  const acts: Json[] = [];
  const seenScene = new Set<string>();
  const seenSequence = new Set<string>();
  const unique = (seen: Set<string>, base: string) => {
    let key = base;
    for (let i = 2; seen.has(key); i++) key = `${base}-${i}`;
    seen.add(key);
    return key;
  };
  for (const { scene, key, actKey, sequenceKey } of flat) {
    const note = (what: string, need: string) => notes.push({ sceneKey: key, what, need });
    const c: Json = scene.content ?? {};
    const source = scene.sourceTag ?? c.source ?? TODO;
    const base = { key: 'main', place: 'main', lifecycle: 'ephemeral', exitMotion: 'recede' };
    const nodes = (list: Json[], label: (x: Json) => unknown, detail?: (x: Json) => unknown) => list.map((x, i) => ({ id: `n${i + 1}`, label: String(label(x) ?? TODO), ...(detail?.(x) ? { detail: String(detail(x)) } : {}) }));
    const data = (list: Json[], value: (x: Json) => unknown) => {
      const parsed = list.map((x, i) => ({ id: `d${i + 1}`, label: String(x.label ?? x.age ?? TODO), n: numberIn(value(x)) }));
      return parsed.every((x) => x.n) ? { unit: parsed[0]?.n?.unit || String(c.unit ?? '').trim() || TODO, data: parsed.map(({ id, label, n }) => ({ id, label, value: n!.value })) } : null;
    };
    let main: Json | null = null;
    switch (scene.layout) {
      case 'data-chart': { const d = data(c.points ?? c.bars ?? [], (x) => x.value); if (d?.data.length) main = { ...base, kind: c.type === 'line' ? 'line-chart' : 'bar-chart', source, ...d }; break; }
      case 'donut-breakdown': { const d = data(c.segments ?? [], (x) => x.value); if (d?.data.length) main = { ...base, kind: 'donut', source, ...d, unit: c.segments[0]?.unit ?? d.unit }; break; }
      case 'comparison-matrix': main = { ...base, kind: 'matrix', source, columns: c.columns ?? [TODO], rows: (c.rows ?? []).map((r: Json, i: number) => ({ id: `r${i + 1}`, label: String(r.name ?? TODO), cells: r.cells ?? [TODO] })) }; break;
      case 'timeline-rail': main = { ...base, kind: 'timeline', nodes: nodes(c.milestones ?? [], (x) => `${x.year} ${x.label}`, (x) => x.detail) }; break;
      case 'decomposition-tree': { const n = nodes([c.root ?? {}, ...(c.branches ?? [])], (x) => x.label, (x) => x.detail); main = { ...base, kind: 'tree', nodes: n, links: n.slice(1).map((x) => ['n1', x.id]) }; break; }
      case 'flow-diagram': { const n = nodes([...(c.sources ?? []), c.target ?? {}], (x) => x.label); main = { ...base, kind: 'flow', nodes: n, links: n.slice(0, -1).map((x) => [x.id, n.at(-1)!.id]) }; break; }
      case 'quote-cinema': main = { ...base, kind: 'quote', text: String(c.text ?? TODO), author: String(c.author ?? TODO), source }; break;
      case 'metaphor-diagram':
        if (c.kind === 'balance-scale') { const d = data([c.left ?? {}, c.right ?? {}], (x) => x.value); if (d) main = { ...base, kind: 'balance', source, ...d }; }
        else if (c.kind === 'horizon-timeline') main = { ...base, kind: 'timeline', nodes: nodes(c.events ?? [], (x) => `${x.year} ${x.title}`, (x) => x.detail) };
        else if (c.kind === 'closed-circuit') { const n = nodes(c.nodes ?? [], (x) => x.label, (x) => x.sub); main = { ...base, kind: 'flow', nodes: n, links: n.map((x, i) => [x.id, n[(i + 1) % n.length]!.id]) }; }
        break;
      case 'stats': { const n = numberIn(c.items?.[0]?.value); if (n) main = { ...base, place: 'center', kind: 'number', value: n.value, ...(n.unit ? { unit: n.unit } : {}), source }; if ((c.items?.length ?? 0) > 1) note(`${c.items.length - 1} autre(s) chiffre(s) non repris`, 'Un beat par chiffre, ou un graphique'); break; }
      case 'video-overlay-card': note('Clip vidéo', 'Un fichier existant avec sa fiche de licence'); break;
      case 'character-stage': note('Personnage SVG', 'Une autre image : aucun équivalent automatique'); break;
      case 'spatial-world': note(`Monde 3D : ${(c.cameraWaypoints ?? []).length} positions de caméra et ${(c.meshes ?? []).length} volumes abandonnés`, 'Une image par idée, en 2D ou avec un média réel');
        if (c.callouts?.length) note(`Textes affichés : ${c.callouts.map((x: Json) => `« ${[x.headline, x.subline].filter(Boolean).join(', ')} »`).join(' ')}`, 'À replacer dans le bon beat'); break;
      default: break;
    }
    if (main) recovered += 1;
    else main = { ...base, place: 'center', kind: 'text', text: String(scene.title ?? c.callouts?.[0]?.headline ?? TODO), size: 'title' };
    note('Texte prononcé', 'La phrase exacte de la narration dans « say »');
    if (scene.cameraMove) note(`Caméra « ${scene.cameraMove} »`, 'Une intention : l’ancien réglage n’était qu’un effet d’entrée');

    let act = acts.find((x) => x.legacy === actKey);
    if (!act) acts.push((act = { legacy: actKey, key: slug(actKey, `acte-${acts.length + 1}`), sequences: [] }));
    let seq = act.sequences.find((x: Json) => x.legacy === sequenceKey);
    if (!seq) act.sequences.push((seq = { legacy: sequenceKey, key: unique(seenSequence, slug(sequenceKey, `sequence-${act.sequences.length + 1}`)), scenes: [] }));
    const sceneKey = unique(seenScene, slug(key, `scene-${seenScene.size + 1}`));
    main.key = `${sceneKey}-main`;
    seq.scenes.push({ key: sceneKey, idea: String(scene.title ?? TODO), beats: [{ key: 'beat-1', say: TODO, function: 'statement', show: [main], camera: { mode: 'hold', subject: main.key, framing: 'medium' } }] });
  }
  for (const act of acts) { delete act.legacy; for (const seq of act.sequences) delete seq.legacy; }
  const actors = flat.some((f) => f.scene.layout === 'character-stage');
  if (actors) notes.push({ sceneKey: '', what: 'Profil', need: 'Le projet converti utilise le profil sans personnage' });
  return { project: { $schema: 'mde/v8', title: String(doc.title ?? TODO), transcriptRef: './audio/transcript.aligned.json', profile: 'documentary.no-actor', fps: Number(doc.direction?.fps ?? 24), assets: {}, acts }, notes, recovered, scenes: flat.length };
}
