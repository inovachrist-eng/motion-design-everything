/**
 * MDE v7 Unified Component Manifests & Targetable Slot Registry (Part 6 & Part 10).
 * Single source of truth for:
 * - component versioning, status, cost profiles, compatible backends
 * - exact targetableSlots resolution per scene (eliminating phantom cue targets)
 * - strict TargetKind <-> Action compatibility matrix
 * - low-token AI discoverability (`queryMdeCapabilities`)
 * - redundancy detection before creating new components
 */
import type { BackendId } from './backends.ts';
import type { LayoutFamily } from './layout-registry.ts';
import type { SceneNode } from './scene-graph.ts';
import type { ArtistiqueSceneSpec, SceneCueEvent } from './types.ts';

export type SlotKind =
  | 'text'
  | 'badge'
  | 'card'
  | 'series'
  | 'point'
  | 'bar'
  | 'segment'
  | 'node'
  | 'flow'
  | 'character'
  | 'media'
  | 'camera'
  | 'element';

export type CueActionName = NonNullable<SceneCueEvent['action']>;

export interface SlotDescriptor {
  slotId: string;
  aliases?: string[];
  kind: SlotKind;
  label?: string;
}

export interface ComponentCostProfile {
  baseDomNodes: number;
  perItemDomNodes: number;
  usesVideo?: boolean;
  usesWebgl?: boolean;
  usesWasm?: boolean;
}

export interface MdeComponentManifest {
  id: string;
  version: string;
  status: 'stable' | 'experimental' | 'deprecated';
  deprecatedBy?: string;
  family: LayoutFamily;
  intentTags: string[];
  description: string;
  durationBounds: { min: number; ideal: number; max: number };
  requiredContentFields: string[];
  allowedContentFields?: string[];
  costProfile: ComponentCostProfile;
  compatibleBackends: BackendId[];
  slotKindsHint: string[];
  resolveSlots: (scene: ArtistiqueSceneSpec) => SlotDescriptor[];
}

export const SUPPORTED_ACTIONS_BY_SLOT_KIND: Record<SlotKind, ReadonlySet<CueActionName>> = {
  text: new Set(['reveal', 'hide', 'focus', 'highlight', 'zoom', 'strike', 'stamp']),
  badge: new Set(['reveal', 'hide', 'focus', 'highlight', 'stamp']),
  card: new Set(['reveal', 'hide', 'focus', 'highlight', 'zoom', 'strike', 'stamp']),
  series: new Set(['reveal', 'hide', 'focus', 'highlight', 'zoom']),
  point: new Set(['reveal', 'hide', 'focus', 'highlight', 'zoom']),
  bar: new Set(['reveal', 'hide', 'focus', 'highlight', 'zoom']),
  segment: new Set(['reveal', 'hide', 'focus', 'highlight', 'zoom']),
  node: new Set(['reveal', 'hide', 'focus', 'highlight', 'zoom']),
  flow: new Set(['reveal', 'hide', 'focus', 'highlight']),
  character: new Set(['reveal', 'hide', 'focus', 'highlight', 'trigger', 'attitude']),
  media: new Set(['reveal', 'hide', 'focus', 'highlight', 'zoom', 'pan']),
  camera: new Set(['pan', 'zoom', 'focus', 'highlight']),
  element: new Set(['reveal', 'hide', 'focus', 'highlight', 'zoom', 'pan', 'strike', 'stamp']),
};

export function getSceneContentBag(scene: ArtistiqueSceneSpec): Record<string, any> {
  if (scene.content && typeof scene.content === 'object') return scene.content as Record<string, any>;
  if (scene.data && typeof scene.data === 'object') return scene.data as Record<string, any>;
  if (scene.archetypeData && typeof scene.archetypeData === 'object') return scene.archetypeData as Record<string, any>;
  return {};
}

function collectBaseSlots(scene: ArtistiqueSceneSpec): SlotDescriptor[] {
  const slots: SlotDescriptor[] = [{ slotId: 'stage', kind: 'camera', label: 'Scene stage/camera' }];
  if (scene.title && scene.title.trim()) {
    slots.push({ slotId: 'title', kind: 'text', label: 'Scene title' });
  }
  if (scene.subtitle && scene.subtitle.trim()) {
    slots.push({ slotId: 'subtitle', kind: 'text', label: 'Scene subtitle' });
  }
  if (scene.badge?.text) {
    slots.push({ slotId: 'badge', kind: 'badge', label: 'Scene badge' });
  }
  if (scene.sourceTag) {
    slots.push({ slotId: 'sourceTag', kind: 'badge', label: 'Source tag' });
  }
  return slots;
}

function collectCompositionSlots(nodes: SceneNode[] | undefined, out: SlotDescriptor[]): void {
  if (!Array.isArray(nodes)) return;
  for (const n of nodes) {
    const key = (n as any).key || n.id;
    if (key) {
      out.push({
        slotId: String(key),
        aliases: n.id && n.id !== key ? [n.id] : undefined,
        kind: n.type === 'text' ? 'text' : n.type === 'video' || n.type === 'image' ? 'media' : 'element',
        label: n.type,
      });
    }
    if (n.children?.length) collectCompositionSlots(n.children, out);
  }
}

function resolveArraySlots(
  arr: unknown,
  prefix: string,
  kind: SlotKind,
  out: SlotDescriptor[],
  idField?: string,
): void {
  if (!Array.isArray(arr)) return;
  arr.forEach((item, i) => {
    const aliases: string[] = [`content.${prefix}[${i}]`];
    if (idField && item && typeof item === 'object' && typeof (item as any)[idField] === 'string') {
      const idVal = String((item as any)[idField]);
      aliases.push(`${prefix}[${idVal}]`, `content.${prefix}[${idVal}]`, idVal);
    }
    out.push({ slotId: `${prefix}[${i}]`, aliases, kind });
  });
}

function makeDefaultResolver(
  extra?: (scene: ArtistiqueSceneSpec, bag: Record<string, any>, slots: SlotDescriptor[]) => void,
) {
  return (scene: ArtistiqueSceneSpec): SlotDescriptor[] => {
    const slots = collectBaseSlots(scene);
    const bag = getSceneContentBag(scene);
    if (scene.composition?.elements?.length) {
      collectCompositionSlots(scene.composition.elements, slots);
    }
    if (extra) extra(scene, bag, slots);
    return slots;
  };
}

const MANIFEST_LIST: MdeComponentManifest[] = [
  {
    id: 'kinetic-text',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['kinetic', 'typography', 'title', 'opening', 'outro'],
    description: 'Vector kinetic typography (word-pop, char-spring, mask-rise, outline-draw).',
    durationBounds: { min: 2, ideal: 8, max: 16 },
    requiredContentFields: [],
    allowedContentFields: ['kineticMode', 'emphasis'],
    costProfile: { baseDomNodes: 18, perItemDomNodes: 2 },
    compatibleBackends: ['html-tailwind-gsap', 'editorial-svg'],
    slotKindsHint: ['title', 'subtitle?', 'badge?', 'stage'],
    resolveSlots: makeDefaultResolver(),
  },
  {
    id: 'character-stage',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['character', 'avatar', 'dialogue', 'interview', 'lip-sync', 'rive'],
    description: 'Hybrid Editorial Flat Vector v3 + optional Rive WASM actor on 3-layer parallax stage.',
    durationBounds: { min: 3, ideal: 12, max: 26 },
    requiredContentFields: ['characterRef'],
    allowedContentFields: ['characterRef', 'secondaryCharacterRef', 'backdrop', 'pose', 'expression', 'dialogue', 'parallax'],
    costProfile: { baseDomNodes: 64, perItemDomNodes: 18, usesWasm: false },
    compatibleBackends: ['editorial-svg', 'rive-wasm', 'html-tailwind-gsap'],
    slotKindsHint: ['title', 'character:<ref>', 'dialogue[i]', 'stage'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      const speakers = new Set<string>();
      const primary = bag.characterRef || scene.characterRef;
      const secondary = bag.secondaryCharacterRef || scene.secondaryCharacterRef;
      const dialogue = Array.isArray(bag.dialogue) ? bag.dialogue : scene.dialogue || [];
      if (primary) speakers.add(String(primary));
      if (secondary) speakers.add(String(secondary));
      for (const turn of dialogue) {
        if (turn?.speaker) speakers.add(String(turn.speaker));
      }
      for (const sp of speakers) {
        slots.push({ slotId: `character:${sp}`, aliases: [sp], kind: 'character', label: `Character ${sp}` });
      }
      resolveArraySlots(dialogue, 'dialogue', 'card', slots);
    }),
  },
  {
    id: 'metaphor-diagram',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['metaphor', 'circuit', 'balance', 'pyramid', 'gauge', 'timeline', 'economy'],
    description: 'Animated documentary flat vector metaphors (closed-circuit, balance-scale, age-pyramid, pressure-gauge, horizon-timeline).',
    durationBounds: { min: 5, ideal: 14, max: 28 },
    requiredContentFields: ['kind'],
    allowedContentFields: ['kind', 'nodes', 'flows', 'centerMetric', 'centerLabel', 'left', 'right', 'cohorts', 'fromYear', 'toYear', 'metric', 'valuePct', 'reading', 'minLabel', 'maxLabel', 'markers', 'events'],
    costProfile: { baseDomNodes: 36, perItemDomNodes: 6 },
    compatibleBackends: ['editorial-svg', 'html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'nodes[i]', 'flows[i]', 'content.left', 'content.right', 'cohorts[i]', 'markers[i]', 'events[i]'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      const kind = String(bag.kind || '');
      if (kind === 'closed-circuit') {
        if (bag.centerMetric) slots.push({ slotId: 'content.center', aliases: ['center'], kind: 'card' });
        resolveArraySlots(bag.nodes, 'nodes', 'node', slots);
        resolveArraySlots(bag.flows, 'flows', 'flow', slots);
      } else if (kind === 'balance-scale') {
        slots.push({ slotId: 'content.beam', aliases: ['beam'], kind: 'card' });
        if (bag.left) slots.push({ slotId: 'content.left', aliases: ['left'], kind: 'card' });
        if (bag.right) slots.push({ slotId: 'content.right', aliases: ['right'], kind: 'card' });
      } else if (kind === 'age-pyramid') {
        if (bag.metric) slots.push({ slotId: 'content.metric', aliases: ['metric'], kind: 'badge' });
        resolveArraySlots(bag.cohorts, 'cohorts', 'bar', slots);
      } else if (kind === 'pressure-gauge') {
        slots.push({ slotId: 'content.gauge', aliases: ['gauge'], kind: 'card' });
        if (bag.reading) slots.push({ slotId: 'content.reading', aliases: ['reading'], kind: 'badge' });
        resolveArraySlots(bag.markers, 'markers', 'card', slots);
      } else if (kind === 'horizon-timeline') {
        slots.push({ slotId: 'content.track', aliases: ['track'], kind: 'series' });
        resolveArraySlots(bag.events, 'events', 'node', slots);
      }
    }),
  },
  {
    id: 'data-chart',
    version: '7.0.0',
    status: 'stable',
    family: 'data-viz',
    intentTags: ['chart', 'bar', 'line', 'diverging', 'benchmark', 'metrics'],
    description: 'Animated SVG line chart or horizontal/diverging bar chart.',
    durationBounds: { min: 4, ideal: 12, max: 26 },
    requiredContentFields: ['type', 'points'],
    allowedContentFields: ['type', 'title', 'unit', 'points'],
    costProfile: { baseDomNodes: 28, perItemDomNodes: 5 },
    compatibleBackends: ['html-tailwind-gsap', 'editorial-svg'],
    slotKindsHint: ['title', 'subtitle?', 'bars[i] (bar only)', 'points[i] (line only)', 'content.line'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      const chartObj = scene.chart || bag;
      const chartType = String(chartObj?.type || 'bar');
      const pts = Array.isArray(chartObj?.points) ? chartObj.points : [];
      if (chartType === 'line') {
        slots.push({ slotId: 'content.line', aliases: ['line'], kind: 'series' });
        resolveArraySlots(pts, 'points', 'point', slots);
      } else {
        resolveArraySlots(pts, 'bars', 'bar', slots);
      }
    }),
  },
  {
    id: 'donut-breakdown',
    version: '7.0.0',
    status: 'stable',
    family: 'data-viz',
    intentTags: ['donut', 'pie', 'breakdown', 'share', 'ratio'],
    description: 'Animated SVG donut chart with semantic token roles and addressable segment slots.',
    durationBounds: { min: 4, ideal: 12, max: 24 },
    requiredContentFields: ['segments'],
    allowedContentFields: ['centerValue', 'centerLabel', 'source', 'segments'],
    costProfile: { baseDomNodes: 30, perItemDomNodes: 4 },
    compatibleBackends: ['html-tailwind-gsap', 'editorial-svg'],
    slotKindsHint: ['title', 'content.ring', 'content.center', 'segments[i]', 'segments[id]'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      slots.push({ slotId: 'content.ring', aliases: ['ring'], kind: 'series' });
      if (bag.centerValue) slots.push({ slotId: 'content.center', aliases: ['center'], kind: 'card' });
      resolveArraySlots(bag.segments, 'segments', 'segment', slots, 'id');
    }),
  },
  {
    id: 'video-overlay-card',
    version: '7.0.0',
    status: 'stable',
    family: 'cinema-media',
    intentTags: ['video', 'broll', 'archive', 'overlay', 'documentary'],
    description: 'Real B-roll or framed archive video coexisting with editorial vector callouts and trend lines.',
    durationBounds: { min: 3, ideal: 10, max: 22 },
    requiredContentFields: ['mediaRef'],
    allowedContentFields: ['mediaRef', 'videoSrc', 'src', 'frameMode', 'yearBadge', 'callouts', 'trendLine', 'loop', 'trimStart', 'playbackRate'],
    costProfile: { baseDomNodes: 18, perItemDomNodes: 3, usesVideo: true },
    compatibleBackends: ['html-tailwind-gsap', 'ffmpeg-muxer'],
    slotKindsHint: ['title', 'subtitle?', 'content.video', 'callouts[i]', 'content.trendLine'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      slots.push({ slotId: 'content.video', aliases: ['video'], kind: 'media' });
      if (bag.trendLine) slots.push({ slotId: 'content.trendLine', aliases: ['trendLine'], kind: 'series' });
      resolveArraySlots(bag.callouts, 'callouts', 'badge', slots);
    }),
  },
  {
    id: 'flow-diagram',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['pipeline', 'flow', 'architecture', 'packets'],
    description: 'Multi-source Bézier pipeline with traveling data packets converging on a target card.',
    durationBounds: { min: 4, ideal: 12, max: 24 },
    requiredContentFields: ['sources', 'target'],
    allowedContentFields: ['sources', 'edgeLabel', 'target'],
    costProfile: { baseDomNodes: 32, perItemDomNodes: 6 },
    compatibleBackends: ['editorial-svg', 'html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'sources[i]', 'content.target', 'wires[i]'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      const fd = scene.flowDiagram || bag;
      resolveArraySlots(fd?.sources, 'sources', 'node', slots, 'id');
      if (fd?.sources?.length) {
        fd.sources.forEach((_: unknown, i: number) => {
          slots.push({ slotId: `wires[${i}]`, aliases: [`content.wires[${i}]`], kind: 'flow' });
        });
      }
      if (fd?.target) slots.push({ slotId: 'content.target', aliases: ['target'], kind: 'card' });
    }),
  },
  {
    id: 'timeline-rail',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['history', 'milestones', 'chronology', 'roadmap'],
    description: 'Horizontal animated progress rail with playhead and milestone cards.',
    durationBounds: { min: 4, ideal: 12, max: 24 },
    requiredContentFields: ['milestones'],
    allowedContentFields: ['milestones'],
    costProfile: { baseDomNodes: 24, perItemDomNodes: 5 },
    compatibleBackends: ['html-tailwind-gsap', 'editorial-svg'],
    slotKindsHint: ['title', 'subtitle?', 'milestones[i]'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      const tr = scene.timelineRail || bag;
      resolveArraySlots(tr?.milestones, 'milestones', 'node', slots);
    }),
  },
  {
    id: 'cycle-loop',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['loop', 'iteration', 'feedback', 'agents'],
    description: 'Orbital feedback loop with sweeping progress arc and live iteration counter.',
    durationBounds: { min: 4, ideal: 12, max: 22 },
    requiredContentFields: ['steps'],
    allowedContentFields: ['centerLabel', 'centerSublabel', 'steps'],
    costProfile: { baseDomNodes: 26, perItemDomNodes: 5 },
    compatibleBackends: ['html-tailwind-gsap', 'editorial-svg'],
    slotKindsHint: ['title', 'content.center', 'steps[i]'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      const cl = scene.cycleLoop || bag;
      slots.push({ slotId: 'content.center', aliases: ['center'], kind: 'card' });
      resolveArraySlots(cl?.steps, 'steps', 'node', slots);
    }),
  },
  {
    id: 'decomposition-tree',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['tree', 'hierarchy', 'breakdown', 'causes'],
    description: 'Anchor card connected via orthogonal SVG paths to stacked branch cards.',
    durationBounds: { min: 4, ideal: 12, max: 24 },
    requiredContentFields: ['branches'],
    allowedContentFields: ['root', 'branches', 'sourceTag'],
    costProfile: { baseDomNodes: 24, perItemDomNodes: 5 },
    compatibleBackends: ['editorial-svg', 'html-tailwind-gsap'],
    slotKindsHint: ['title', 'content.root', 'branches[i]'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      if (bag.root) slots.push({ slotId: 'content.root', aliases: ['root'], kind: 'card' });
      resolveArraySlots(bag.branches, 'branches', 'card', slots);
    }),
  },
  {
    id: 'before-after',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['before', 'after', 'comparison', 'contrast', 'wipe'],
    description: 'Semantic light legacy card vs dark target card with optional scanner wipe.',
    durationBounds: { min: 4, ideal: 12, max: 24 },
    requiredContentFields: ['before', 'after'],
    allowedContentFields: ['before', 'after', 'scannerWipe', 'verdict', 'sourceTag'],
    costProfile: { baseDomNodes: 24, perItemDomNodes: 4 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'content.before', 'content.after', 'content.verdict'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      if (bag.before) slots.push({ slotId: 'content.before', aliases: ['before'], kind: 'card' });
      if (bag.after) slots.push({ slotId: 'content.after', aliases: ['after'], kind: 'card' });
      if (bag.verdict) slots.push({ slotId: 'content.verdict', aliases: ['verdict'], kind: 'badge' });
    }),
  },
  {
    id: 'comparison-matrix',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['matrix', 'table', 'comparison', 'audit'],
    description: 'Structured comparison table with high-contrast checks and error pills.',
    durationBounds: { min: 4, ideal: 11, max: 22 },
    requiredContentFields: ['rows'],
    allowedContentFields: ['firstColumnLabel', 'rowHeader', 'columns', 'rows', 'sourceTag'],
    costProfile: { baseDomNodes: 22, perItemDomNodes: 6 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'rows[i]'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      resolveArraySlots(bag.rows, 'rows', 'card', slots);
    }),
  },
  {
    id: 'strikethrough-stamp',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['myth', 'refutation', 'stamp', 'correction'],
    description: 'Animated red strikethrough, ghosting opacity, and spring-loaded tilted stamp.',
    durationBounds: { min: 3, ideal: 8, max: 16 },
    requiredContentFields: ['claim'],
    allowedContentFields: ['claim', 'stamp', 'reality', 'sourceTag'],
    costProfile: { baseDomNodes: 14, perItemDomNodes: 1 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'content.claim', 'content.stamp', 'content.reality'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      slots.push({ slotId: 'content.claim', aliases: ['claim'], kind: 'text' });
      slots.push({ slotId: 'content.stamp', aliases: ['stamp'], kind: 'badge' });
      if (bag.reality) slots.push({ slotId: 'content.reality', aliases: ['reality'], kind: 'card' });
    }),
  },
  {
    id: 'chapter-card',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['chapter', 'act', 'break', 'respiration'],
    description: 'High-impact chapter divider with animated accent bar and display title.',
    durationBounds: { min: 2, ideal: 6, max: 14 },
    requiredContentFields: [],
    allowedContentFields: ['chapter', 'sourceTag'],
    costProfile: { baseDomNodes: 12, perItemDomNodes: 1 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'stage'],
    resolveSlots: makeDefaultResolver(),
  },
  {
    id: 'punchline',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['punchline', 'minimal', 'statement', 'conclusion'],
    description: 'Minimalist statement frame surrounded by generous breathing space.',
    durationBounds: { min: 2, ideal: 6, max: 14 },
    requiredContentFields: [],
    allowedContentFields: ['kicker', 'left', 'operator', 'right', 'icon', 'sourceTag'],
    costProfile: { baseDomNodes: 14, perItemDomNodes: 1 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'content.statement'],
    resolveSlots: makeDefaultResolver((_scene, _bag, slots) => {
      slots.push({ slotId: 'content.statement', aliases: ['statement'], kind: 'text' });
    }),
  },
  {
    id: 'quote-cinema',
    version: '7.0.0',
    status: 'stable',
    family: 'cinema-media',
    intentTags: ['quote', 'interview', 'citation', 'cinema'],
    description: 'Editorial full-frame citation card with attributed author and role.',
    durationBounds: { min: 4, ideal: 11, max: 22 },
    requiredContentFields: ['text', 'author'],
    allowedContentFields: ['text', 'author', 'role', 'year'],
    costProfile: { baseDomNodes: 16, perItemDomNodes: 1 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'content.quote', 'content.author'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      if (scene.quote?.text || bag.text) slots.push({ slotId: 'content.quote', aliases: ['quote'], kind: 'text' });
      if (scene.quote?.author || bag.author) slots.push({ slotId: 'content.author', aliases: ['author'], kind: 'card' });
    }),
  },
  {
    id: 'stats',
    version: '7.0.0',
    status: 'stable',
    family: 'data-viz',
    intentTags: ['stats', 'kpi', 'numbers', 'metrics'],
    description: 'Dynamic multi-column high-contrast metric cards.',
    durationBounds: { min: 3, ideal: 9, max: 18 },
    requiredContentFields: ['items'],
    allowedContentFields: ['items'],
    costProfile: { baseDomNodes: 18, perItemDomNodes: 4 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'items[i]'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      const items = Array.isArray(bag.items) ? bag.items : scene.stats || [];
      resolveArraySlots(items, 'items', 'card', slots);
    }),
  },
  {
    id: 'features',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['features', 'list', 'cards', 'benefits'],
    description: 'Grid of editorial feature cards with Lucide/brand icons.',
    durationBounds: { min: 3, ideal: 9, max: 18 },
    requiredContentFields: ['items'],
    allowedContentFields: ['items'],
    costProfile: { baseDomNodes: 18, perItemDomNodes: 4 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'items[i]'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      const items = Array.isArray(bag.items) ? bag.items : scene.features || [];
      resolveArraySlots(items, 'items', 'card', slots);
    }),
  },
  {
    id: 'isometric-voxel',
    version: '7.0.0',
    status: 'stable',
    family: 'spatial-3d',
    intentTags: ['3d', 'isometric', 'voxel', 'layers', 'stack'],
    description: 'Multi-face isometric 3D SVG layer stack over a dashed wireframe grid.',
    durationBounds: { min: 4, ideal: 11, max: 22 },
    requiredContentFields: ['layers'],
    allowedContentFields: ['layers', 'sourceTag'],
    costProfile: { baseDomNodes: 24, perItemDomNodes: 6 },
    compatibleBackends: ['editorial-svg', 'html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'layers[i]'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      resolveArraySlots(bag.layers, 'layers', 'node', slots);
    }),
  },
  {
    id: 'spatial-3d',
    version: '7.0.0',
    status: 'stable',
    family: 'spatial-3d',
    intentTags: ['3d', 'orbit', 'spatial', 'network', 'nodes'],
    description: 'Deterministic Canvas 3D orbital projection with depth-sorted nodes and label repulsion.',
    durationBounds: { min: 4, ideal: 12, max: 24 },
    requiredContentFields: [],
    allowedContentFields: ['nodes'],
    costProfile: { baseDomNodes: 20, perItemDomNodes: 3, usesWebgl: false },
    compatibleBackends: ['canvas-2d-3d', 'html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'nodes[i]'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      resolveArraySlots(bag.nodes, 'nodes', 'node', slots);
    }),
  },
  {
    id: 'spatial-world',
    version: '7.1.0',
    status: 'stable',
    family: 'spatial-3d',
    intentTags: ['3d', 'webgl', 'camera', 'spline', 'continuous', 'cinema', 'dof', 'audio-reactive', 'spatial-world'],
    description: 'True continuous WebGL1 3D volumetric cinema stage with 6-DOF Catmull-Rom camera spline, lit 3D monuments, shockwaves, bokeh, Rack Focus DOF photo plates, and audio-reactive 3D spectrum.',
    durationBounds: { min: 4, ideal: 30, max: 90 },
    requiredContentFields: ['zones', 'cameraWaypoints'],
    allowedContentFields: ['zones', 'cameraWaypoints', 'meshes', 'shockwaves', 'plates', 'callouts'],
    costProfile: { baseDomNodes: 32, perItemDomNodes: 6, usesWebgl: true },
    compatibleBackends: ['webgl-shader', 'html-tailwind-gsap'],
    slotKindsHint: ['zones[i]', 'meshes[i]', 'plates[i]', 'callouts[i]'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      resolveArraySlots(bag.zones, 'zones', 'section', slots);
      resolveArraySlots(bag.meshes, 'meshes', 'node', slots);
      resolveArraySlots(bag.plates, 'plates', 'card', slots);
      resolveArraySlots(bag.callouts, 'callouts', 'card', slots);
    }),
  },
  {
    id: 'comparison-arena',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['versus', 'arena', 'languages', 'logos'],
    description: 'Side-by-side showcase cards with unboxed official brand logos.',
    durationBounds: { min: 4, ideal: 10, max: 20 },
    requiredContentFields: ['items'],
    allowedContentFields: ['mode', 'items'],
    costProfile: { baseDomNodes: 18, perItemDomNodes: 5 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'items[i]'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      const ca = scene.comparisonArena || bag;
      resolveArraySlots(ca?.items, 'items', 'card', slots);
    }),
  },
  {
    id: 'migration-grid',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['migration', 'checklist', 'modules'],
    description: 'Directory perimeter tracking progressive module migration with live counter.',
    durationBounds: { min: 4, ideal: 10, max: 20 },
    requiredContentFields: ['items'],
    allowedContentFields: ['folder', 'items', 'sourceTag'],
    costProfile: { baseDomNodes: 20, perItemDomNodes: 4 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'items[i]'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      resolveArraySlots(bag.items, 'items', 'card', slots);
    }),
  },
  {
    id: 'hybrid-tool-cards',
    version: '7.0.0',
    status: 'stable',
    family: 'code-terminal',
    intentTags: ['cli', 'tools', 'commands', 'terminal'],
    description: 'Cards embedding dark monospace CLI command bars and status pills.',
    durationBounds: { min: 4, ideal: 10, max: 20 },
    requiredContentFields: ['tools'],
    allowedContentFields: ['tools', 'sourceTag'],
    costProfile: { baseDomNodes: 18, perItemDomNodes: 5 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'tools[i]'],
    resolveSlots: makeDefaultResolver((_scene, bag, slots) => {
      resolveArraySlots(bag.tools, 'tools', 'card', slots);
    }),
  },
  {
    id: 'code',
    version: '7.0.0',
    status: 'stable',
    family: 'code-terminal',
    intentTags: ['code', 'snippet', 'shiki'],
    description: 'Shiki syntax-highlighted CodeSurface with auto-wrap and line numbers.',
    durationBounds: { min: 4, ideal: 12, max: 24 },
    requiredContentFields: ['lines'],
    allowedContentFields: ['filename', 'badge', 'lines'],
    costProfile: { baseDomNodes: 24, perItemDomNodes: 3 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'content.code'],
    resolveSlots: makeDefaultResolver((_scene, _bag, slots) => {
      slots.push({ slotId: 'content.code', aliases: ['code'], kind: 'card' });
    }),
  },
  {
    id: 'code-evolution',
    version: '7.0.0',
    status: 'stable',
    family: 'code-terminal',
    intentTags: ['diff', 'refactor', 'code-diff'],
    description: 'Side-by-side Light vs Dark Shiki code diff.',
    durationBounds: { min: 4, ideal: 12, max: 24 },
    requiredContentFields: ['beforeLines', 'afterLines'],
    allowedContentFields: ['beforeLabel', 'beforeLines', 'afterLabel', 'afterLines'],
    costProfile: { baseDomNodes: 32, perItemDomNodes: 3 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'content.before', 'content.after'],
    resolveSlots: makeDefaultResolver((_scene, _bag, slots) => {
      slots.push({ slotId: 'content.before', aliases: ['before'], kind: 'card' });
      slots.push({ slotId: 'content.after', aliases: ['after'], kind: 'card' });
    }),
  },
  {
    id: 'editorial-data',
    version: '7.0.0',
    status: 'stable',
    family: 'data-viz',
    intentTags: ['dot-matrix', 'segmented-bar', 'ratio'],
    description: 'Editorial dot-matrix or segmented bar visualization.',
    durationBounds: { min: 3, ideal: 9, max: 18 },
    requiredContentFields: [],
    allowedContentFields: ['mode', 'percent', 'activeLabel', 'remainingLabel', 'dots', 'multiplier', 'caption'],
    costProfile: { baseDomNodes: 30, perItemDomNodes: 1 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?'],
    resolveSlots: makeDefaultResolver(),
  },
  {
    id: 'inline-char-diff',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['bug', 'diff', 'precision'],
    description: 'Side-by-side strings highlighting subtle logic bugs.',
    durationBounds: { min: 3, ideal: 8, max: 16 },
    requiredContentFields: [],
    allowedContentFields: ['left', 'right', 'flag'],
    costProfile: { baseDomNodes: 16, perItemDomNodes: 1 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'content.left', 'content.right'],
    resolveSlots: makeDefaultResolver((_scene, _bag, slots) => {
      slots.push({ slotId: 'content.left', aliases: ['left'], kind: 'card' });
      slots.push({ slotId: 'content.right', aliases: ['right'], kind: 'card' });
    }),
  },
  {
    id: 'latency-brace',
    version: '7.0.0',
    status: 'stable',
    family: 'data-viz',
    intentTags: ['latency', 'io', 'timeline'],
    description: 'Dual stacked horizontal timelines sharing hatched I/O wait time.',
    durationBounds: { min: 4, ideal: 10, max: 18 },
    requiredContentFields: [],
    allowedContentFields: ['aLabel', 'bLabel', 'note'],
    costProfile: { baseDomNodes: 18, perItemDomNodes: 1 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title'],
    resolveSlots: makeDefaultResolver(),
  },
  {
    id: 'cinema-title',
    version: '7.0.0',
    status: 'stable',
    family: 'cinema-media',
    intentTags: ['hook', 'intro', 'photo', 'kenburns'],
    description: 'Full-bleed cinematic opening with Ken Burns image scrim.',
    durationBounds: { min: 3, ideal: 8, max: 18 },
    requiredContentFields: [],
    allowedContentFields: ['mediaRef'],
    costProfile: { baseDomNodes: 14, perItemDomNodes: 1 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'badge?', 'stage'],
    resolveSlots: makeDefaultResolver(),
  },
  {
    id: 'split-story',
    version: '7.0.0',
    status: 'stable',
    family: 'cinema-media',
    intentTags: ['story', 'photo', 'split'],
    description: 'Split layout pairing high-res photo/media with structured narrative cards.',
    durationBounds: { min: 4, ideal: 10, max: 20 },
    requiredContentFields: [],
    allowedContentFields: ['items', 'mediaRef'],
    costProfile: { baseDomNodes: 20, perItemDomNodes: 4 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'items[i]'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      resolveArraySlots(bag.items || scene.features, 'items', 'card', slots);
    }),
  },
  {
    id: 'browser-tour',
    version: '7.0.0',
    status: 'stable',
    family: 'web-capture',
    intentTags: ['website', 'demo', 'live', 'scroll'],
    description: 'Crisp 2D browser window displaying a live Playwright capture.',
    durationBounds: { min: 5, ideal: 14, max: 28 },
    requiredContentFields: [],
    allowedContentFields: ['url', 'waypoints', 'mediaRef'],
    costProfile: { baseDomNodes: 22, perItemDomNodes: 1 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'stage'],
    resolveSlots: makeDefaultResolver(),
  },
  {
    id: 'collage-nostalgia',
    version: '7.0.0',
    status: 'stable',
    family: 'cinema-media',
    intentTags: ['archive', 'collage', 'gallery'],
    description: 'Layered angled photo collage cards with depth drift.',
    durationBounds: { min: 4, ideal: 11, max: 22 },
    requiredContentFields: ['items'],
    allowedContentFields: ['items'],
    costProfile: { baseDomNodes: 20, perItemDomNodes: 4 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'items[i]'],
    resolveSlots: makeDefaultResolver((scene, bag, slots) => {
      resolveArraySlots(bag.items || scene.collage, 'items', 'card', slots);
    }),
  },
  {
    id: 'cta',
    version: '7.0.0',
    status: 'stable',
    family: 'editorial-2d',
    intentTags: ['cta', 'outro', 'command'],
    description: 'Closing call-to-action with dark monospace command block.',
    durationBounds: { min: 3, ideal: 7, max: 14 },
    requiredContentFields: ['command'],
    allowedContentFields: ['command', 'note'],
    costProfile: { baseDomNodes: 14, perItemDomNodes: 1 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'content.cta'],
    resolveSlots: makeDefaultResolver((_scene, _bag, slots) => {
      slots.push({ slotId: 'content.cta', aliases: ['cta'], kind: 'card' });
    }),
  },
  {
    id: 'hero',
    version: '7.0.0',
    status: 'deprecated',
    deprecatedBy: 'kinetic-text',
    family: 'editorial-2d',
    intentTags: ['hero', 'intro', 'legacy'],
    description: 'Legacy hero scene (prefer kinetic-text or cinema-title).',
    durationBounds: { min: 2, ideal: 8, max: 16 },
    requiredContentFields: [],
    costProfile: { baseDomNodes: 16, perItemDomNodes: 2 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'subtitle?', 'badge?'],
    resolveSlots: makeDefaultResolver(),
  },
  {
    id: 'custom-tailwind',
    version: '7.0.0',
    status: 'experimental',
    family: 'editorial-2d',
    intentTags: ['custom', 'html', 'escape-hatch'],
    description: 'Legacy custom HTML escape hatch (prefer composition Scene Graph in MDE v7).',
    durationBounds: { min: 2, ideal: 8, max: 20 },
    requiredContentFields: [],
    costProfile: { baseDomNodes: 30, perItemDomNodes: 2 },
    compatibleBackends: ['html-tailwind-gsap'],
    slotKindsHint: ['title', 'stage'],
    resolveSlots: makeDefaultResolver(),
  },
];

const MANIFEST_MAP = new Map<string, MdeComponentManifest>(MANIFEST_LIST.map((m) => [m.id, m]));

export function getComponentManifest(layoutId: string | undefined): MdeComponentManifest | undefined {
  if (!layoutId) return undefined;
  return MANIFEST_MAP.get(layoutId);
}

export function listComponentManifests(): MdeComponentManifest[] {
  return [...MANIFEST_MAP.values()];
}

export function resolveSceneSlot(
  scene: ArtistiqueSceneSpec,
  target: string,
): { slot?: SlotDescriptor; validSlotIds: string[] } {
  const manifest = getComponentManifest(scene.layout);
  const slots = manifest
    ? manifest.resolveSlots(scene)
    : (() => {
        const base = collectBaseSlots(scene);
        if (scene.composition?.elements?.length) {
          collectCompositionSlots(scene.composition.elements, base);
        }
        return base;
      })();

  const validSlotIds = slots.map((s) => s.slotId);
  const found = slots.find(
    (s) => s.slotId === target || (s.aliases && s.aliases.includes(target)),
  );
  return { slot: found, validSlotIds };
}

/**
 * Low-token AI discoverability endpoint (Part 10 — anti token bloat).
 * Returns compact component signatures without dumping the whole repo.
 */
export function queryMdeCapabilities(opts: {
  componentId?: string;
  family?: LayoutFamily;
  intent?: string;
  backend?: BackendId;
} = {}): Array<{
  id: string;
  version: string;
  status: string;
  family: string;
  durationBounds: { min: number; ideal: number; max: number };
  requiredContentFields: string[];
  targetableSlots: string[];
  compatibleBackends: BackendId[];
}> {
  const q = (opts.intent || '').trim().toLowerCase();
  return MANIFEST_LIST.filter((m) => {
    if (opts.componentId && m.id !== opts.componentId) return false;
    if (opts.family && m.family !== opts.family) return false;
    if (opts.backend && !m.compatibleBackends.includes(opts.backend)) return false;
    if (q && !m.id.includes(q) && !m.description.toLowerCase().includes(q) && !m.intentTags.some((t) => t.includes(q))) {
      return false;
    }
    return true;
  }).map((m) => ({
    id: m.id,
    version: m.version,
    status: m.status,
    family: m.family,
    durationBounds: m.durationBounds,
    requiredContentFields: m.requiredContentFields,
    targetableSlots: m.slotKindsHint,
    compatibleBackends: m.compatibleBackends,
  }));
}

/**
 * Controlled creation check (Part 6): detects if a proposed component overlaps heavily
 * with an existing manifest before adding redundant components.
 */
export function detectRedundantComponent(candidate: {
  id: string;
  intentTags: string[];
  slotKindsHint: string[];
}): { redundant: boolean; closestId?: string; similarity: number } {
  const cSet = new Set([
    ...candidate.intentTags.map((t) => t.toLowerCase()),
    ...candidate.slotKindsHint.map((t) => t.toLowerCase()),
  ]);
  let bestSim = 0;
  let bestId: string | undefined;
  for (const m of MANIFEST_LIST) {
    if (m.id === candidate.id) continue;
    const mSet = new Set([
      ...m.intentTags.map((t) => t.toLowerCase()),
      ...m.slotKindsHint.map((t) => t.toLowerCase()),
    ]);
    const inter = [...cSet].filter((x) => mSet.has(x)).length;
    const union = new Set([...cSet, ...mSet]).size || 1;
    const sim = inter / union;
    if (sim > bestSim) {
      bestSim = sim;
      bestId = m.id;
    }
  }
  return { redundant: bestSim >= 0.72, closestId: bestId, similarity: Number(bestSim.toFixed(3)) };
}
