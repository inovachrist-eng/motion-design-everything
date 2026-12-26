import { buildBudgetedDefaultCues } from './time-budget.ts';
import { FORBIDDEN_ELECTRIC_BLUES } from './tokens.ts';
import type {
  ArtistiqueLayout,
  ArtistiqueSceneSpec,
  CameraMoveDirection,
  MdeProjectSpec,
  MotionVerb,
  SceneCueEvent,
  TransitionType,
} from './types.ts';
import { validateMdeStrict, type StrictValidationReport } from './validate.ts';

const CAMERA_CYCLE: CameraMoveDirection[] = [
  'pan-left',
  'zoom-in',
  'pan-up',
  'pan-right',
  'zoom-out',
  'pan-down',
];

const TRANSITION_CYCLE: TransitionType[] = [
  'dissolve',
  'smoothleft',
  'fadeblack',
  'wipeleft',
];

const EXEMPT_LONG_LAYOUTS = new Set([
  'browser-tour',
  'chapter-card',
  'cinema-title',
  'quote-cinema',
  'punchline',
]);

const META_PROMPT_STRIP_RE =
  /rythme\s+éditorial|3[–-]6s\s+par\s+beat|placeholder|\bTODO\b|MDE\s*v5|Living\s+Cinema|Editorial\s+Tech/gi;

function defaultVerbForLayout(layout?: ArtistiqueLayout): MotionVerb {
  switch (layout) {
    case 'stats':
    case 'features':
      return 'spring-pop';
    case 'flow-diagram':
    case 'decomposition-tree':
      return 'trace';
    case 'cinema-title':
    case 'quote-cinema':
      return 'drift';
    case 'punchline':
    case 'before-after':
      return 'snap';
    case 'spatial-3d':
    case 'cycle-loop':
      return 'orbit';
    case 'code':
    case 'browser-tour':
    case 'code-evolution':
      return 'glide';
    default:
      return 'reveal';
  }
}

/**
 * Computes a comfortable narration-aligned scene duration from the spoken line.
 */
export function estimateVoiceDurationSec(voiceover: string): number {
  const words = String(voiceover ?? '')
    .trim()
    .split(/\s+/)
    .filter(Boolean).length;
  const raw = words / 2.6 + 1.2;
  const clamped = Math.max(3.5, Math.min(14, raw));
  return Number(clamped.toFixed(1));
}

function buildDefaultCues(durSec: number, allowFocus = true): SceneCueEvent[] {
  return buildBudgetedDefaultCues(durSec, allowFocus);
}

/**
 * Smart deterministic director for low-reasoning models.
 * Fills missing durationSec, cameraMove, motionVerb, motionBlur, transitions, cues[],
 * and breaks visual monotony automatically on flat multi-scene projects.
 */
export function autoDirectMdeSpec(raw: MdeProjectSpec): {
  spec: MdeProjectSpec;
  applied: string[];
} {
  const spec = structuredClone(raw);
  const applied: string[] = [];

  if (!spec.direction) spec.direction = {};
  if (spec.direction.motionBlur === undefined) {
    spec.direction.motionBlur = 'auto';
    applied.push('direction.motionBlur=auto');
  }
  if (spec.direction.captions === undefined) {
    spec.direction.captions = false;
    applied.push('direction.captions=false');
  }

  const accentHex = spec.direction.palette?.accent || '#E85D22';
  const scenes = spec.scenes || [];
  const baseTheme = spec.direction.theme || spec.theme || 'light-editorial';

  // Detect monotony before mutating
  const allSameMood =
    scenes.length >= 6 && new Set(scenes.map((s) => s.mood || baseTheme)).size === 1;
  const allSameBg =
    scenes.length >= 6 &&
    new Set(
      scenes.map((s) =>
        typeof s.background === 'string' ? 'solid' : s.background?.type || 'default',
      ),
    ).size === 1;

  for (let i = 0; i < scenes.length; i++) {
    const scene = scenes[i];
    if (!scene.durationSec && !scene.minDuration) {
      scene.durationSec = estimateVoiceDurationSec(scene.voiceover || '');
      applied.push(`${scene.id}:durationSec=${scene.durationSec}`);
    }
    const dur = Number(scene.durationSec ?? scene.minDuration ?? 4);

    if (!scene.cameraMove) {
      scene.cameraMove = CAMERA_CYCLE[i % CAMERA_CYCLE.length];
      applied.push(`${scene.id}:cameraMove=${scene.cameraMove}`);
    }
    if (!scene.motionVerb) {
      scene.motionVerb = defaultVerbForLayout(scene.layout);
      applied.push(`${scene.id}:motionVerb=${scene.motionVerb}`);
    }
    if (!scene.motionBlur) {
      scene.motionBlur = 'auto';
      applied.push(`${scene.id}:motionBlur=auto`);
    }
    if (!scene.transition) {
      scene.transition = { type: TRANSITION_CYCLE[i % TRANSITION_CYCLE.length], duration: 0.4 };
      applied.push(`${scene.id}:transition=${scene.transition.type}`);
    }
    if (
      dur > 6 &&
      !EXEMPT_LONG_LAYOUTS.has(scene.layout || '') &&
      !(scene.cues?.length || scene.beats?.length)
    ) {
      scene.cues = buildDefaultCues(dur, scene.layout !== 'donut-breakdown' && scene.layout !== 'video-overlay-card');
      applied.push(`${scene.id}:cues=auto(3)`);
    }

    // Active anti-monotony contrast break on 1 in 3 scenes
    if (allSameMood && allSameBg && i % 3 === 1) {
      scene.mood = 'dark-studio';
      scene.background = {
        type: 'grain-gradient',
        colors: ['#0A0A0B', '#1E293B', accentHex],
      };
      applied.push(`${scene.id}:contrast-break=dark-studio`);
    }
  }

  return { spec, applied };
}

function stripMetaPrompt(text: string): string {
  return text.replace(META_PROMPT_STRIP_RE, '').replace(/\s+/g, ' ').trim();
}

function replaceForbiddenBlues(val: unknown, fallbackHex: string): { value: unknown; changed: boolean } {
  let changed = false;
  if (typeof val === 'string') {
    const out = val.replace(/#[0-9a-fA-F]{6}\b/g, (m) => {
      if (FORBIDDEN_ELECTRIC_BLUES.has(m.toUpperCase())) {
        changed = true;
        return fallbackHex;
      }
      return m;
    });
    return { value: out, changed };
  }
  if (Array.isArray(val)) {
    const mapped = val.map((item) => {
      const r = replaceForbiddenBlues(item, fallbackHex);
      if (r.changed) changed = true;
      return r.value;
    });
    return { value: mapped, changed };
  }
  if (val && typeof val === 'object') {
    const next: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(val as Record<string, unknown>)) {
      const r = replaceForbiddenBlues(v, fallbackHex);
      if (r.changed) changed = true;
      next[k] = r.value;
    }
    return { value: next, changed };
  }
  return { value: val, changed: false };
}

/**
 * Deterministically repairs common mistakes made by lightweight LLMs before validation/rendering.
 */
export function autofixMdeSpec(raw: MdeProjectSpec): {
  spec: MdeProjectSpec;
  fixed: string[];
  report: StrictValidationReport;
} {
  let spec = structuredClone(raw);
  const fixed: string[] = [];
  const theme = spec.direction?.theme || spec.theme || 'light-editorial';
  const isEditorial = theme === 'light-editorial';
  const safeAccent = spec.direction?.palette?.accent || '#E85D22';

  const seenIds = new Set<string>();
  const seenTitles = new Set<string>();
  const seenVos = new Set<string>();

  spec.scenes = (spec.scenes || []).map((scene, idx) => {
    // 1. Unique ID
    let id = (scene.id || `scene-${idx + 1}`).trim();
    if (seenIds.has(id)) {
      id = `${id}-${idx + 1}`;
      fixed.push(`id-dedup:${id}`);
    }
    seenIds.add(id);
    scene.id = id;

    // 2. Strip meta-prompt leaks
    for (const field of ['title', 'subtitle', 'voiceover', 'sourceTag'] as const) {
      const cur = scene[field];
      if (typeof cur === 'string' && META_PROMPT_STRIP_RE.test(cur)) {
        META_PROMPT_STRIP_RE.lastIndex = 0;
        const cleaned = stripMetaPrompt(cur);
        scene[field] = cleaned || (field === 'title' ? `Point ${idx + 1}` : 'Suite de la présentation.');
        fixed.push(`${id}:strip-meta:${field}`);
      }
      META_PROMPT_STRIP_RE.lastIndex = 0;
    }

    // 3. Unique non-empty title
    const rawTitle = (scene.title || `Point ${idx + 1}`).trim();
    const normTitle = rawTitle.toLowerCase().replace(/\s+/g, ' ');
    if (seenTitles.has(normTitle)) {
      scene.title = `${rawTitle} (${idx + 1})`;
      fixed.push(`${id}:title-dedup`);
    } else {
      scene.title = rawTitle;
    }
    seenTitles.add(scene.title.toLowerCase().replace(/\s+/g, ' '));

    // 4. Unique non-empty voiceover
    const rawVo = (scene.voiceover || '').trim() || scene.title || `Point clé numéro ${idx + 1}.`;
    const normVo = rawVo.toLowerCase().replace(/\s+/g, ' ');
    if (!scene.voiceover?.trim()) {
      scene.voiceover = rawVo;
      fixed.push(`${id}:voiceover-filled`);
    } else if (seenVos.has(normVo)) {
      scene.voiceover = `${rawVo} — Étape ${idx + 1}.`;
      fixed.push(`${id}:voiceover-dedup`);
    }
    seenVos.add(scene.voiceover.toLowerCase().replace(/\s+/g, ' '));

    // 5. Extend durationSec if narration exceeds 4.5 words/sec
    const words = scene.voiceover.trim().split(/\s+/).filter(Boolean).length;
    const dur = Number(scene.durationSec ?? scene.minDuration ?? 4);
    if (words > 0 && words / dur > 4.5) {
      scene.durationSec = Math.ceil((words / 3.2) * 10) / 10;
      fixed.push(`${id}:durationSec-extended=${scene.durationSec}`);
    }

    // 6. Replace forbidden electric blues in editorial mode
    if (isEditorial) {
      for (const k of ['background', 'archetypeData', 'flowDiagram', 'cycleLoop', 'timelineRail', 'comparisonArena'] as const) {
        if (scene[k] !== undefined) {
          const r = replaceForbiddenBlues(scene[k], safeAccent);
          if (r.changed) {
            (scene as unknown as Record<string, unknown>)[k] = r.value;
            fixed.push(`${id}:off-token-blue-fixed:${k}`);
          }
        }
      }
    }

    // 7. Fill minimal missing layout payloads
    if (scene.layout === 'code' && !scene.code?.lines?.length) {
      scene.code = { filename: 'example.ts', lines: ['export const ready = true;'] };
      fixed.push(`${id}:code-payload-filled`);
    }
    if (scene.layout === 'flow-diagram' && !scene.flowDiagram?.sources?.length) {
      scene.flowDiagram = {
        sources: [{ id: 'src-1', label: 'Entrée' }],
        target: { id: 'tgt-1', label: 'Résultat' },
      };
      fixed.push(`${id}:flow-payload-filled`);
    }
    if (scene.layout === 'comparison-matrix' && !(scene.archetypeData as any)?.rows?.length) {
      scene.archetypeData = {
        columns: ['Avant', 'Après'],
        rows: [{ name: scene.title, cells: ['na', 'ok'] }],
      };
      fixed.push(`${id}:matrix-payload-filled`);
    }

    return scene;
  });

  // 8. Prune orphan imports
  if (spec.imports) {
    const scenesBlob = JSON.stringify(spec.scenes || []);
    for (const grp of ['assets', 'web', 'data'] as const) {
      const obj = spec.imports[grp];
      if (!obj) continue;
      for (const key of Object.keys(obj)) {
        const ref = `${grp}.${key}`;
        if (!scenesBlob.includes(ref)) {
          delete obj[key];
          fixed.push(`orphan-import-removed:${ref}`);
        }
      }
    }
  }

  // 9. Apply autoDirector defaults (durationSec, cameraMove, motionVerb, motionBlur, cues[], anti-monotony)
  const directed = autoDirectMdeSpec(spec);
  spec = directed.spec;
  fixed.push(...directed.applied);

  return { spec, fixed, report: validateMdeStrict(spec) };
}

export type SceneIntent =
  | 'title'
  | 'story'
  | 'features'
  | 'stats'
  | 'compare'
  | 'code'
  | 'chart'
  | 'flow'
  | 'quote'
  | '3d'
  | 'web'
  | 'outro';

export interface IntentSceneItem {
  label: string;
  detail?: string;
  value?: string;
  icon?: string;
}

export interface IntentSceneInput {
  id?: string;
  intent: SceneIntent;
  title: string;
  voiceover: string;
  subtitle?: string;
  items?: IntentSceneItem[];
  codeLines?: string[];
  filename?: string;
  url?: string;
  author?: string;
  accent?: string;
}

/**
 * High-level 5-field API so low-reasoning models never have to construct deeply nested scene payloads.
 */
export function buildSceneFromIntent(input: IntentSceneInput): ArtistiqueSceneSpec {
  const dur = estimateVoiceDurationSec(input.voiceover);
  const id = input.id || `intent-${input.intent}-${Math.abs(hashText(input.title)).toString(36).slice(0, 5)}`;
  const items = input.items?.length
    ? input.items
    : [{ label: input.title, detail: input.subtitle || 'Point clé', value: '100%', icon: 'sparkles' }];

  const base: ArtistiqueSceneSpec = {
    id,
    title: input.title,
    subtitle: input.subtitle,
    voiceover: input.voiceover,
    durationSec: dur,
    motionBlur: 'auto',
    cues: dur > 6 ? buildDefaultCues(dur) : undefined,
  };

  switch (input.intent) {
    case 'title':
      return { ...base, layout: 'cinema-title', motionVerb: 'drift', cameraMove: 'zoom-in' };
    case 'story':
      return { ...base, layout: 'split-story', motionVerb: 'reveal', cameraMove: 'pan-left' };
    case 'features':
      return {
        ...base,
        layout: 'features',
        motionVerb: 'spring-pop',
        features: items.slice(0, 4).map((it) => ({
          icon: it.icon || 'zap',
          label: it.label,
          detail: it.detail,
        })),
      };
    case 'stats':
      return {
        ...base,
        layout: 'stats',
        motionVerb: 'spring-pop',
        stats: items.slice(0, 4).map((it) => ({
          icon: it.icon || 'activity',
          value: it.value || '×2',
          label: it.label,
          accent: 'blue',
        })),
      };
    case 'compare':
      return {
        ...base,
        layout: 'before-after',
        motionVerb: 'snap',
        archetypeData: {
          before: { label: items[0]?.label || 'Avant', items: [items[0]?.detail || 'Approche lente'] },
          after: { label: items[1]?.label || 'Après', items: [items[1]?.detail || 'Approche moderne'] },
          verdict: input.subtitle,
        },
      };
    case 'code':
      return {
        ...base,
        layout: 'code',
        motionVerb: 'glide',
        code: {
          filename: input.filename || 'index.ts',
          badge: 'LIVE',
          lines: input.codeLines?.length ? input.codeLines : ['export function run() {', '  return true;', '}'],
        },
      };
    case 'chart':
      return {
        ...base,
        layout: 'data-chart',
        motionVerb: 'counter',
        chart: {
          type: 'bar',
          title: input.title,
          points: items.slice(0, 6).map((it, idx) => ({
            label: it.label,
            value: Number.parseFloat(String(it.value ?? (idx + 1) * 20)) || (idx + 1) * 20,
            highlight: idx === items.length - 1,
            note: it.detail,
          })),
        },
      };
    case 'flow':
      return {
        ...base,
        layout: 'flow-diagram',
        motionVerb: 'trace',
        flowDiagram: {
          sources: items.slice(0, Math.max(1, items.length - 1)).map((it, idx) => ({
            id: `src-${idx}`,
            label: it.label,
            sublabel: it.detail,
            icon: it.icon || 'layers',
          })),
          target: {
            id: 'tgt-0',
            label: items.length > 1 ? items[items.length - 1].label : 'Sortie',
            sublabel: items.length > 1 ? items[items.length - 1].detail : input.subtitle,
            icon: items.length > 1 ? items[items.length - 1].icon || 'rocket' : 'rocket',
          },
        },
      };
    case 'quote':
      return {
        ...base,
        layout: 'quote-cinema',
        motionVerb: 'drift',
        quote: {
          text: input.subtitle || input.voiceover,
          author: input.author || input.title,
        },
      };
    case '3d':
      return {
        ...base,
        layout: 'spatial-3d',
        mood: 'dark-studio',
        motionVerb: 'orbit',
        archetypeData: {
          nodes: items.slice(0, 5).map((it, idx) => ({
            label: it.label,
            color: input.accent || '#38BDF8',
            size: idx === 0 ? 32 : 20,
            x: idx === 0 ? 0 : Math.cos((idx / Math.max(1, items.length - 1)) * Math.PI * 2) * 190,
            y: idx === 0 ? 0 : Math.sin((idx / Math.max(1, items.length - 1)) * Math.PI * 2) * 70,
            z: idx === 0 ? 0 : (idx % 2 === 0 ? 110 : -110),
          })),
        },
      };
    case 'web':
      return {
        ...base,
        layout: 'browser-tour',
        motionVerb: 'glide',
        browserUrl: input.url || 'https://example.com',
        browserScroll: true,
      };
    case 'outro':
    default:
      return { ...base, layout: 'punchline', motionVerb: 'snap' };
  }
}

function hashText(s: string): number {
  let h = 0;
  for (let i = 0; i < s.length; i++) {
    h = (h * 31 + s.charCodeAt(i)) | 0;
  }
  return h;
}
