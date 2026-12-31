import { z } from 'zod';

export const SHARED_SCHEMAS_VERSION = '0.2.0';

export const MdeFormatSchema = z.union([
  z.enum(['16:9', '9:16', '1:1']),
  z.string().regex(/^\d+(?:\.\d+)?:\d+(?:\.\d+)?$/),
]);
export const MdeThemeSchema = z.enum(['light-editorial', 'dark-studio']);
export const MdeMoodSchema = z.enum([
  'light-editorial',
  'dark-studio',
  'nostalgia-warm',
  'oxide-rust',
  'midnight-blue',
]);

export const MdeLayoutSchema = z.enum([
  'hero',
  'features',
  'stats',
  'code',
  'cta',
  'cinema-title',
  'browser-tour',
  'split-story',
  'code-evolution',
  'data-chart',
  'collage-nostalgia',
  'quote-cinema',
  'flow-diagram',
  'cycle-loop',
  'timeline-rail',
  'comparison-arena',
  'custom-tailwind',
]);

export const MdeTransitionTypeSchema = z.enum([
  'cut',
  'dissolve',
  'fadeblack',
  'smoothleft',
  'smoothright',
  'wipeleft',
  'circleopen',
  'zoomin',
  'whip-pan-left',
  'whip-pan-right',
  'zoom-punch',
  'split-curtain',
  'glitch-cut',
  'luma-matte',
]);

export const MdeTransitionSchema = z.object({
  type: MdeTransitionTypeSchema,
  duration: z.number().min(0).max(1.5).optional(),
  sfx: z.string().min(1).optional(),
});

export const MdeFeatureSchema = z.object({
  icon: z.string().min(1),
  label: z.string().min(1),
  detail: z.string().optional(),
});

export const MdeStatSchema = z.object({
  icon: z.string().min(1),
  value: z.string().min(1),
  label: z.string().min(1),
  accent: z.enum(['blue', 'emerald', 'ink', 'amber']).optional(),
});

export const MdeCodeSchema = z.object({
  filename: z.string().min(1),
  badge: z.string().optional(),
  lines: z.array(z.string()).min(1),
});

export const MdeCodeDiffSchema = z.object({
  beforeLabel: z.string().min(1),
  beforeLines: z.array(z.string()).min(1),
  afterLabel: z.string().min(1),
  afterLines: z.array(z.string()).min(1),
});

export const MdeChartPointSchema = z.object({
  label: z.string().min(1),
  value: z.number(),
  highlight: z.boolean().optional(),
  note: z.string().optional(),
});

export const MdeChartSchema = z.object({
  type: z.enum(['bar', 'line', 'timeline']),
  title: z.string().min(1),
  unit: z.string().optional(),
  points: z.array(MdeChartPointSchema).min(1),
});

export const MdeQuoteSchema = z.object({
  text: z.string().min(1),
  author: z.string().min(1),
  role: z.string().optional(),
  year: z.string().optional(),
});

export const MdeCollageItemSchema = z.object({
  title: z.string().min(1),
  year: z.string().min(1),
  subtitle: z.string().optional(),
  imagePath: z.string().optional(),
  mediaRef: z.string().optional(),
  accent: z.enum(['amber', 'blue', 'emerald', 'rose']).optional(),
});

export const MdeKeyframeSchema = z.object({
  time: z.number().min(0),
  value: z.number(),
  easing: z.enum(['linear', 'easeIn', 'easeOut', 'easeInOut', 'backOut']).optional(),
});

export const MdePropertyAnimationSchema = z.object({
  property: z.enum(['opacity', 'x', 'y', 'scale', 'rotate', 'rotateX', 'rotateY', 'widthPct']),
  keyframes: z.array(MdeKeyframeSchema).min(1),
});

export const MdeTimelineTrackSchema = z.object({
  target: z.string().min(1),
  startTime: z.number().min(0).optional(),
  endTime: z.number().min(0).optional(),
  animations: z.array(MdePropertyAnimationSchema),
});

export const MdeTimelineSchema = z.object({
  duration: z.number().positive(),
  fps: z.number().int().min(15).max(60).optional(),
  tracks: z.array(MdeTimelineTrackSchema),
  markers: z
    .array(
      z.object({
        id: z.string().min(1),
        time: z.number().min(0),
        label: z.string().optional(),
        source: z.enum(['measured', 'estimated', 'manual']),
      }),
    )
    .optional(),
});

export const MdeAudioSegmentSchema = z.object({
  id: z.string().min(1),
  start: z.number().min(0),
  end: z.number().min(0),
  text: z.string().min(1),
  events: z
    .array(
      z.object({
        time: z.number().min(0),
        target: z.string().min(1),
        action: z.enum(['animate-in', 'animate-out', 'highlight', 'set']),
        property: z.enum(['opacity', 'x', 'y', 'scale', 'rotate', 'rotateX', 'rotateY', 'widthPct']).optional(),
        value: z.number().optional(),
        duration: z.number().positive().optional(),
      }),
    )
    .optional(),
});

export const MdeSceneAudioSchema = z.object({
  voice: z.string().optional(),
  source: z.enum(['measured', 'estimated']).optional(),
  segments: z.array(MdeAudioSegmentSchema).optional(),
});

export const MdeSceneNodeSchema: z.ZodType<Record<string, unknown>> = z.lazy(() =>
  z.object({
    id: z.string().min(1),
    type: z.enum(['group', 'shape', 'text', 'image', 'video', 'code', 'chart', 'browser', 'badge', 'card', 'caption']),
    visible: z.boolean().optional(),
    content: z.string().optional(),
    source: z.string().optional(),
    transform: z
      .object({
        x: z.number().optional(),
        y: z.number().optional(),
        width: z.union([z.number(), z.string()]).optional(),
        height: z.union([z.number(), z.string()]).optional(),
        scale: z.number().optional(),
        rotate: z.number().optional(),
        rotateX: z.number().optional(),
        rotateY: z.number().optional(),
        opacity: z.number().min(0).max(1).optional(),
        zIndex: z.number().int().optional(),
      })
      .optional(),
    style: z.record(z.string(), z.union([z.string(), z.number()])).optional(),
    props: z.record(z.string(), z.unknown()).optional(),
    children: z.array(MdeSceneNodeSchema).optional(),
  }),
);

export const MdeCompositionSchema = z.object({
  width: z.number().int().positive().optional(),
  height: z.number().int().positive().optional(),
  background: z.string().optional(),
  elements: z.array(MdeSceneNodeSchema),
});

export const MdeBackgroundLayerSchema = z.object({
  type: z.enum(['solid', 'paper-dot-grid', 'animated-gradient', 'mesh-aurora', 'grid-pulse', 'particles', 'image-kenburns', 'video']),
  color: z.string().optional(),
  colors: z.array(z.string()).optional(),
  src: z.string().optional(),
  mediaRef: z.string().optional(),
  opacity: z.number().min(0).max(1).optional(),
  scrim: z.number().min(0).max(1).optional(),
  speed: z.number().positive().optional(),
  count: z.number().int().min(1).max(60).optional(),
  zoomFrom: z.number().positive().optional(),
  zoomTo: z.number().positive().optional(),
});

export const MdeBackgroundSchema = z.union([
  z.string().min(1),
  MdeBackgroundLayerSchema,
  z.object({
    type: z.literal('sequence'),
    items: z
      .array(
        MdeBackgroundLayerSchema.extend({
          startSec: z.number().min(0),
          fadeSec: z.number().min(0).max(5).optional(),
        }),
      )
      .min(1),
  }),
]);

export const MdeSceneSchema = z.object({
  id: z.string().min(1),
  layout: MdeLayoutSchema.optional(),
  mood: MdeMoodSchema.optional(),
  act: z.string().optional(),
  badge: z.object({ icon: z.string().min(1), text: z.string().min(1) }).optional(),
  title: z.string().optional(),
  highlight: z.string().optional(),
  subtitle: z.string().optional(),
  voiceover: z.string().optional(),
  narrationMode: z.enum(['voiceover', 'silent', 'clip-audio']).optional(),
  durationSec: z.number().positive().optional(),
  minDuration: z.number().min(1).max(180).optional(),
  transition: MdeTransitionSchema.optional(),
  mediaRef: z.string().optional(),
  imagePath: z.string().optional(),
  browserUrl: z.string().optional(),
  browserScroll: z.boolean().optional(),
  browserWaypoints: z.array(z.number().min(-90).max(0)).optional(),
  subtitleStyle: z.enum(['editorial', 'minimal', 'off']).optional(),
  background: MdeBackgroundSchema.optional(),
  composition: MdeCompositionSchema.optional(),
  timeline: MdeTimelineSchema.optional(),
  audio: MdeSceneAudioSchema.optional(),
  features: z.array(MdeFeatureSchema).optional(),
  stats: z.array(MdeStatSchema).optional(),
  code: MdeCodeSchema.optional(),
  codeDiff: MdeCodeDiffSchema.optional(),
  chart: MdeChartSchema.optional(),
  chartRef: z.string().optional(),
  quote: MdeQuoteSchema.optional(),
  collage: z.array(MdeCollageItemSchema).optional(),
  cta: z.object({ command: z.string().min(1), note: z.string().optional() }).optional(),
  customHtml: z.string().optional(),
  customHtmlRef: z.string().optional(),
  use: z.string().min(1).optional(),
  layers: z.array(z.record(z.string(), z.unknown())).optional(),
  'scene-3d': z.record(z.string(), z.unknown()).optional(),
  'scene-hdr': z.record(z.string(), z.unknown()).optional(),
}).superRefine((scene, ctx) => {
  const mode = scene.narrationMode ?? 'voiceover';
  if (mode === 'voiceover' && scene.voiceover !== undefined && scene.voiceover.trim().length === 0) {
    ctx.addIssue({
      code: z.ZodIssueCode.custom,
      path: ['voiceover'],
      message: 'voiceover must be non-empty unless narrationMode is "silent" or "clip-audio"',
    });
  }
});

export const MdeWebImportSchema = z.object({
  url: z.string().url(),
  width: z.number().int().min(320).max(2560).optional(),
  height: z.number().int().min(240).max(2560).optional(),
  fullPage: z.boolean().optional(),
  colorScheme: z.enum(['light', 'dark']).optional(),
  actions: z
    .array(
      z.object({
        type: z.string().min(1),
        timeSec: z.number().min(0).optional(),
        selector: z.string().optional(),
        y: z.number().optional(),
        ms: z.number().optional(),
      }),
    )
    .optional(),
});

export const MdeImportsSchema = z.object({
  assets: z
    .record(z.string(), z.object({ type: z.enum(['image', 'video', 'audio']), src: z.string().min(1) }))
    .optional(),
  web: z.record(z.string(), MdeWebImportSchema).optional(),
  data: z.record(z.string(), z.string().min(1)).optional(),
  audio: z.record(z.string(), z.string().min(1)).optional(),
});

export const MdeVoiceSchema = z.union([
  z.string().min(1),
  z.object({
    voice: z.string().optional(),
    id: z.string().optional(),
    lang: z.string().optional(),
    rate: z.string().optional(),
    provider: z.string().optional(),
  }),
]);

export const MdeDirectionSchema = z.object({
  format: MdeFormatSchema.optional(),
  theme: MdeThemeSchema.optional(),
  mood: MdeMoodSchema.optional(),
  fps: z.number().int().min(15).max(60).optional(),
  filmGrain: z.number().min(0).max(0.2).optional(),
  syncMode: z.enum(['voice', 'fixed']).optional(),
  captions: z.boolean().optional(),
  voice: MdeVoiceSchema.optional(),
  voiceRate: z.string().optional(),
  defaultTransition: MdeTransitionSchema.optional(),
  music: z
    .object({
      path: z.string().optional(),
      ref: z.string().optional(),
      volume: z.number().min(0).max(1).optional(),
    })
    .optional(),
});

export const MdeProjectSchema = z.object({
  $schema: z.enum(['mde/v4', 'mde/v5', 'mde/v6']).optional(),
  schemaVersion: z.string().optional(),
  revision: z.number().int().min(0).optional(),
  id: z.string().min(1).optional(),
  title: z.string().min(1).optional(),
  format: MdeFormatSchema.optional(),
  theme: MdeThemeSchema.optional(),
  fps: z.number().int().min(15).max(60).optional(),
  voice: MdeVoiceSchema.optional(),
  voiceRate: z.string().optional(),
  music: z.object({ path: z.string().optional(), volume: z.number().min(0).max(1).optional() }).optional(),
  imports: MdeImportsSchema.optional(),
  direction: MdeDirectionSchema.optional(),
  scenes: z.array(MdeSceneSchema).min(1),
});

export type ValidatedMdeProject = z.infer<typeof MdeProjectSchema>;

export interface MdeValidationError {
  path: string;
  message: string;
  suggestion: string;
}

export function validateMdeSpec(
  raw: unknown,
): { ok: true; data: ValidatedMdeProject } | { ok: false; errors: MdeValidationError[] } {
  const parsed = MdeProjectSchema.safeParse(raw);
  if (parsed.success) {
    return { ok: true, data: parsed.data };
  }
  const errors: MdeValidationError[] = parsed.error.issues.map((issue) => {
    const p = issue.path.join('.') || '$root';
    let suggestion = 'Check field type and required properties against MDE v5 schema.';
    if (p.includes('layout')) {
      suggestion =
        'Use one of: hero, features, stats, code, cta, cinema-title, browser-tour, split-story, code-evolution, data-chart, collage-nostalgia, quote-cinema, custom-tailwind.';
    } else if (p.includes('mood')) {
      suggestion = 'Use one of: light-editorial, dark-studio, nostalgia-warm, oxide-rust, midnight-blue.';
    } else if (p.includes('voiceover')) {
      suggestion = 'Every scene requires a non-empty narration string in "voiceover".';
    } else if (p === 'scenes') {
      suggestion = 'Provide a non-empty array of scenes under "scenes".';
    }
    return { path: p, message: issue.message, suggestion };
  });
  if (raw && typeof raw === 'object' && Array.isArray((raw as { scenes?: unknown[] }).scenes)) {
    (raw as { scenes: unknown[] }).scenes.forEach((sc, idx) => {
      if (sc && typeof sc === 'object') {
        const s = sc as { narrationMode?: unknown; voiceover?: unknown };
        const mode = s.narrationMode ?? 'voiceover';
        const p = `scenes.${idx}.voiceover`;
        if (
          mode === 'voiceover' &&
          typeof s.voiceover === 'string' &&
          s.voiceover.trim().length === 0 &&
          !errors.some((e) => e.path === p)
        ) {
          errors.push({
            path: p,
            message: 'voiceover must be non-empty unless narrationMode is "silent" or "clip-audio"',
            suggestion: 'Every scene requires a non-empty narration string in "voiceover".',
          });
        }
      }
    });
  }
  return { ok: false, errors };
}

export function normalizeMdeSpec(raw: ValidatedMdeProject): ValidatedMdeProject {
  const cloned = structuredClone(raw);
  const isV5 = cloned.$schema === 'mde/v5' || cloned.schemaVersion?.startsWith('5');
  cloned.schemaVersion = cloned.schemaVersion || (isV5 ? '5.0' : '4.0');
  cloned.direction = {
    format: cloned.format || '16:9',
    theme: cloned.theme || 'light-editorial',
    fps: cloned.fps || 30,
    syncMode: isV5 ? 'voice' : 'fixed',
    captions: false,
    ...(cloned.direction || {}),
  };
  return cloned;
}
