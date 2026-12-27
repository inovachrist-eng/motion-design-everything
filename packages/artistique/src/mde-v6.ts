import fs from 'node:fs';
import path from 'node:path';
import { getStylePack } from './style-packs.ts';
import type {
  ArtistiqueFormat,
  ArtistiqueSceneSpec,
  MdeI18nMap,
  MdeProjectSpec,
  SceneCueEvent,
} from './types.ts';

const LAYOUT_TO_LEGACY_KEY: Record<string, keyof ArtistiqueSceneSpec> = {
  'flow-diagram': 'flowDiagram',
  'cycle-loop': 'cycleLoop',
  'timeline-rail': 'timelineRail',
  'comparison-arena': 'comparisonArena',
  'code-evolution': 'codeDiff',
  code: 'code',
  'data-chart': 'chart',
  features: 'features',
  stats: 'stats',
  'quote-cinema': 'quote',
  'collage-nostalgia': 'collage',
  cta: 'cta',
};

const LEGACY_KEYS = [
  'flowDiagram',
  'cycleLoop',
  'timelineRail',
  'comparisonArena',
  'codeDiff',
  'code',
  'chart',
  'features',
  'stats',
  'quote',
  'collage',
  'cta',
  'archetypeData',
] as const;

function interpolateValue(val: unknown, params: Record<string, unknown>): unknown {
  if (typeof val === 'string') {
    return val.replace(/\{\{\s*([a-zA-Z0-9_.-]+)\s*\}\}/g, (_, k) =>
      params[k] !== undefined ? String(params[k]) : `{{${k}}}`,
    );
  }
  if (Array.isArray(val)) return val.map((item) => interpolateValue(item, params));
  if (val && typeof val === 'object') {
    const out: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(val as Record<string, unknown>)) {
      out[k] = interpolateValue(v, params);
    }
    return out;
  }
  return val;
}

/**
 * Migrates an MDE v4/v5 project spec to unified MDE v6 format (`scene.content`).
 * Removes redundant legacy root payload keys once moved into `scene.content`.
 */
export function migrateV5ToV6(raw: MdeProjectSpec): MdeProjectSpec {
  const spec = structuredClone(raw);
  spec.$schema = 'mde/v6';
  spec.schemaVersion = '6.0.0';

  for (const scene of spec.scenes || []) {
    const preferredKey = scene.layout ? LAYOUT_TO_LEGACY_KEY[scene.layout] : undefined;
    const candidateKey =
      (preferredKey && scene[preferredKey] !== undefined ? preferredKey : undefined) ||
      LEGACY_KEYS.find((k) => scene[k] !== undefined);

    if (candidateKey && scene.content === undefined) {
      const payload = scene[candidateKey];
      if (Array.isArray(payload)) {
        scene.content = { items: payload };
      } else if (payload && typeof payload === 'object') {
        scene.content = payload as Record<string, unknown>;
      }
      delete scene[candidateKey];
    }
  }

  return spec;
}

/**
 * Hydrates MDE v6 declarative features (`content`, `macros`, `triggers`) into the
 * runtime fields consumed by `compiler.ts` and `validateMdeStrict`.
 * 100% safe and idempotent on v4/v5 specs.
 */
export function hydrateV6ToRuntime(raw: MdeProjectSpec): MdeProjectSpec {
  const spec = structuredClone(raw);
  const bpm = Math.max(40, Math.min(240, Number(spec.direction?.bpm ?? 120)));
  const beatSec = 60 / bpm;

  for (const scene of spec.scenes || []) {
    // 1. Expand scene macros into non-present scene properties
    if (scene.macros?.length && spec.macros) {
      for (const call of scene.macros) {
        const def = spec.macros[call.use];
        if (!def) continue;
        const params: Record<string, unknown> = { ...(def.defaults || {}), ...call };
        delete params.use;
        const expanded = interpolateValue(def.template, params) as Record<string, unknown>;
        for (const [k, v] of Object.entries(expanded)) {
          if ((scene as unknown as Record<string, unknown>)[k] === undefined) {
            (scene as unknown as Record<string, unknown>)[k] = v;
          }
        }
      }
    }

    // 2. Hydrate unified `scene.data` (v7) / `scene.content` (v6) back into the legacy runtime field expected by compiler/validator
    if (scene.data && typeof scene.data === 'object' && !scene.content) {
      scene.content = scene.data;
    }
    if (scene.content && typeof scene.content === 'object') {
      const legacyKey = scene.layout ? LAYOUT_TO_LEGACY_KEY[scene.layout] : 'archetypeData';
      const targetKey = legacyKey || 'archetypeData';
      if (scene[targetKey] === undefined) {
        const isArrayField =
          targetKey === 'features' || targetKey === 'stats' || targetKey === 'collage';
        if (isArrayField && Array.isArray(scene.content.items)) {
          (scene as unknown as Record<string, unknown>)[targetKey] = scene.content.items;
        } else {
          (scene as unknown as Record<string, unknown>)[targetKey] = scene.content;
        }
      }
    }

    // 3. Compile `scene.triggers[]` (`onWord` / `onBeat` / `atSec`) into `scene.cues[]`
    if (scene.triggers?.length) {
      const cues: SceneCueEvent[] = [...(scene.cues || [])];
      for (const tr of scene.triggers) {
        const atSec =
          tr.atSec !== undefined
            ? tr.atSec
            : tr.onBeat !== undefined
              ? Number((Math.max(0, tr.onBeat - 1) * beatSec).toFixed(3))
              : 0.2;
        const mappedAction = tr.action === 'camera-punch' ? 'pan' : tr.action;
        cues.push({
          atSec,
          atWord: tr.onWord,
          reveal: tr.target,
          action: mappedAction,
          sfx: tr.sfx,
        });
      }
      scene.cues = cues;
    }
  }

  return spec;
}

/**
 * Expands `spec.variants[]` into standalone hydrated specs for multi-format (`16:9`/`9:16`/`1:1`)
 * and multi-language (`i18n` / `i18nRef`) rendering from a single `.mde.json` source.
 */
export function expandVariants(
  raw: MdeProjectSpec,
  opts: { baseDir?: string } = {},
): Array<{ variantId: string; format: ArtistiqueFormat; lang?: string; spec: MdeProjectSpec }> {
  if (!raw.variants?.length) {
    return [
      {
        variantId: 'default',
        format: raw.direction?.format || raw.format || '16:9',
        spec: hydrateV6ToRuntime(raw),
      },
    ];
  }

  let sharedI18n: MdeI18nMap = structuredClone(raw.i18n || {});
  if (raw.i18nRef && opts.baseDir) {
    const refPath = path.resolve(opts.baseDir, raw.i18nRef);
    if (fs.existsSync(refPath)) {
      try {
        sharedI18n = { ...sharedI18n, ...JSON.parse(fs.readFileSync(refPath, 'utf8')) };
      } catch {
        // ignore unreadable external i18nRef
      }
    }
  }

  return raw.variants.map((v) => {
    const cloned = structuredClone(raw);
    const fmt: ArtistiqueFormat = v.format || cloned.direction?.format || cloned.format || '16:9';
    cloned.format = fmt;
    cloned.direction = { ...(cloned.direction || {}), format: fmt };
    if (v.voice) {
      cloned.voice = v.voice;
      cloned.direction.voice = v.voice;
    }
    if (v.stylePack) {
      const pack = getStylePack(v.stylePack);
      if (pack) {
        cloned.theme = pack.theme;
        cloned.direction.theme = pack.theme;
        cloned.direction.palette = {
          canvas: pack.colors.canvas,
          cardDark: pack.colors.surfaceDark,
          ink: pack.colors.ink,
          muted: pack.colors.inkMuted,
          accent: pack.colors.accent,
        };
      }
    }

    let langDict = v.lang ? sharedI18n[v.lang] : undefined;
    if (v.i18nRef && opts.baseDir) {
      const refPath = path.resolve(opts.baseDir, v.i18nRef);
      if (fs.existsSync(refPath)) {
        try {
          const parsed = JSON.parse(fs.readFileSync(refPath, 'utf8'));
          langDict = v.lang && parsed[v.lang] ? parsed[v.lang] : parsed;
        } catch {
          // ignore unreadable variant i18nRef
        }
      }
    }
    if (langDict) {
      for (const scene of cloned.scenes || []) {
        const tr = scene.id ? langDict[scene.id] : undefined;
        if (!tr) continue;
        if (tr.title) scene.title = tr.title;
        if (tr.subtitle) scene.subtitle = tr.subtitle;
        if (tr.voiceover) scene.voiceover = tr.voiceover;
      }
    }

    delete cloned.variants;
    return {
      variantId: v.id,
      format: fmt,
      lang: v.lang,
      spec: hydrateV6ToRuntime(cloned),
    };
  });
}
