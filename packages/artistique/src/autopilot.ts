import { buildBudgetedDefaultCues } from './time-budget.ts';
import type {
  ArtistiqueLayout,
  ArtistiqueSceneSpec,
  CameraMoveDirection,
  MdeProjectSpec,
  MotionVerb,
  SceneCueEvent,
  TransitionType,
} from './types.ts';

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
