import { z } from 'zod';
import { ICON_NAMES } from './icons.ts';
import { MOODS, TRANSITIONS } from './staging.ts';
import { SUPPORTED_FPS } from './ticks.ts';

const key = z.string().regex(/^[a-z][a-z0-9-]*$/, 'lettres minuscules, chiffres et tirets');
const text = z.string().trim().min(1);

export const FUNCTIONS = ['figure', 'comparison', 'trend', 'context', 'testimony', 'mechanism', 'question', 'statement', 'rupture'] as const;
export const PLACES = ['full', 'main', 'center', 'left', 'right', 'inset', 'lower', 'top'] as const;
export const TONES = ['ink', 'muted', 'accent', 'secondary', 'positive', 'warning'] as const;

const base = {
  key,
  place: z.enum(PLACES),
  size: z.enum(['hero', 'title', 'body', 'label']).optional(),
  tone: z.enum(TONES).optional(),
  on: text.optional(),
  lifecycle: z.enum(['ephemeral', 'morph-carrier', 'act-anchor']).default('ephemeral'),
  exitMotion: z.enum(['recede', 'slide-out', 'collapse', 'dissolve', 'cut-with-scene']).optional(),
  /** How long an ephemeral object stays. Default: its beat, or its scene when it leaves with the cut. */
  until: z.enum(['beat', 'scene']).optional(),
  sharedKey: key.optional(),
};

const datum = z.strictObject({
  id: key, label: text, value: z.number().finite(),
  tone: z.enum(TONES).optional(), on: text.optional(), sharedKey: key.optional(),
});
const icon = z.enum(ICON_NAMES).optional();
const node = z.strictObject({ id: key, label: text, detail: text.optional(), icon, on: text.optional() });
const chart = { ...base, unit: text, source: text.optional(), data: z.array(datum).min(1) };
const media = { ...base, asset: text, must: z.array(text).default([]) };

export const objectSchema = z.discriminatedUnion('kind', [
  z.strictObject({ ...base, kind: z.literal('number'), value: z.number().finite(), unit: text.optional(), source: text.optional(), /** v9: what the figure is about, as a large emblem beside it. */ icon, art: z.enum(['left', 'right']).optional() }),
  z.strictObject({ ...base, kind: z.literal('text'), text, icon,
    /** v9: the words to underline with a marker, and the side of the big emblem. */
    mark: text.optional(), art: z.enum(['left', 'right', 'above']).optional() }),
  z.strictObject({ ...base, kind: z.literal('quote'), text, author: text, source: text.optional() }),
  z.strictObject({ ...chart, kind: z.literal('bar-chart') }),
  z.strictObject({ ...chart, kind: z.literal('line-chart') }),
  z.strictObject({ ...chart, kind: z.literal('donut') }),
  z.strictObject({ ...chart, kind: z.literal('balance') }),
  z.strictObject({ ...base, kind: z.literal('flow'), nodes: z.array(node).min(2), links: z.array(z.tuple([key, key])).min(1) }),
  z.strictObject({ ...base, kind: z.literal('tree'), nodes: z.array(node).min(2), links: z.array(z.tuple([key, key])).min(1) }),
  z.strictObject({ ...base, kind: z.literal('timeline'), nodes: z.array(node).min(2) }),
  z.strictObject({
    ...base, kind: z.literal('matrix'), source: text.optional(), columns: z.array(text).min(1),
    rows: z.array(z.strictObject({ id: key, label: text, cells: z.array(text).min(1), on: text.optional() })).min(1),
  }),
  z.strictObject({ ...media, kind: z.literal('clip') }),
  z.strictObject({ ...media, kind: z.literal('photo') }),
  z.strictObject({ ...media, kind: z.literal('document') }),
  z.strictObject({ ...base, kind: z.literal('actor'), pose: text, emotion: text }),
  z.strictObject({
    ...base, kind: z.literal('scene3d'), depicts: text,
    purpose: z.enum(['relief', 'emblem', 'data-to-world']).optional(),
    value: z.number().finite().optional(), readsFrom: key.optional(),
  }),
]);

export const cameraSchema = z.strictObject({
  mode: z.enum(['hold', 'push', 'pull', 'track', 'reveal', 'rack']),
  subject: text,
  framing: z.enum(['wide', 'medium', 'close']),
  transitionStyle: z.enum(['smooth', 'snappy', 'cut']).default('smooth'),
  continuity: z.enum(['carry', 'reset']).default('carry'),
});

export const beatSchema = z.strictObject({
  /** An empty `say` is an interlude: the picture lives while nobody speaks. */
  key, say: z.string().trim(), function: z.enum(FUNCTIONS), show: z.array(objectSchema).default([]), camera: cameraSchema,
});
export const sceneSchema = z.strictObject({
  key, idea: text, beats: z.array(beatSchema).min(1),
  /** v9 only. Without them, the compiler chooses according to what the scene says. */
  mood: z.enum(MOODS).optional(), decor: text.optional(), enter: z.enum(TRANSITIONS).optional(),
});
export const sequenceSchema = z.strictObject({ key, scenes: z.array(sceneSchema).min(1) });
export const actSchema = z.strictObject({ key, sequences: z.array(sequenceSchema).min(1) });

export const projectSchema = z.strictObject({
  /** "mde/v9" is the same language, staged in depth. */
  $schema: z.enum(['mde/v8', 'mde/v9']),
  title: text,
  tokensRef: text.optional(),
  transcriptRef: text,
  profile: z.enum(['documentary', 'documentary.no-actor']),
  fps: z.number().refine((v) => SUPPORTED_FPS.includes(v), 'cadence non prise en charge').default(24),
  assets: z.record(z.string(), z.strictObject({ src: text, manifest: text, /** v9: folder of the picture cut into depth planes. */ plans: text.optional() })).default({}),
  acts: z.array(actSchema).min(1),
});

export type Project = z.infer<typeof projectSchema>;
export type SceneObject = z.infer<typeof objectSchema>;
export type Kind = SceneObject['kind'];
export type Beat = z.infer<typeof beatSchema>;
export type CameraIntent = z.infer<typeof cameraSchema>;

export const mediaManifestSchema = z.object({
  sha256: z.string().min(1),
  origin: z.string().min(1),
  author: z.string().optional(),
  license: z.string().optional(),
  attribution: z.string().optional(),
  subjects: z.array(z.string()),
  checkedBy: z.enum(['human', 'vision-model']),
  burnedInText: z.boolean(),
  logo: z.boolean(),
  identifiablePeople: z.boolean(),
  generated: z.boolean().default(false),
});
export type MediaManifest = z.infer<typeof mediaManifestSchema>;

export const transcriptSchema = z.object({
  audioSha256: z.string(),
  sampleRate: z.number().int().positive(),
  durationSamples: z.number().int().positive(),
  words: z.array(z.object({
    w: z.string().min(1), start: z.number().int().min(0), end: z.number().int().positive(),
    confidence: z.number().min(0).max(1), reviewed: z.boolean().optional(),
  })).min(1),
});
export type Transcript = z.infer<typeof transcriptSchema>;

const REGISTER = {
  clip: 'media', photo: 'media', document: 'media', actor: 'actor', scene3d: 'spatial3d',
} as const;
export type Register = 'editorial' | 'media' | 'actor' | 'spatial3d';
/** The register follows from what is drawn; authors cannot declare it. */
export const registerOf = (kind: Kind): Register => (REGISTER as Partial<Record<Kind, Register>>)[kind] ?? 'editorial';

export type Part = { id: string; label: string; on?: string | undefined; sharedKey?: string | undefined };
/** Addressable pieces of an object ("chart.fr"). */
export function partsOf(o: SceneObject): Part[] {
  if ('data' in o) return o.data;
  if ('nodes' in o) return o.nodes;
  if ('rows' in o) return o.rows;
  return [];
}
