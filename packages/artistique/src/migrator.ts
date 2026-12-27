/**
 * MDE v2..v6 -> v7 Deterministic Migrator & Hierarchy Flattener (Part 11).
 * Safely promotes `id` -> canonical `key`, unifies all 14 legacy payload keys into
 * `scene.content`, migrates `video-overlay-card` (`mode`/`callout` -> `frameMode`/`callouts`),
 * converts `beats[]`/`triggers[]` into keyed `cues[]`, and decouples character rigs.
 */
import type { MdeVisionFile } from './contracts.ts';
import type {
  ArtistiqueSceneSpec,
  CharacterRigSpec,
  MdeProjectSpec,
  SceneCueEvent,
} from './types.ts';

export const LEGACY_PAYLOAD_KEYS = [
  'data',
  'archetypeData',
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
] as const;

export interface FlattenedSceneRef {
  scene: ArtistiqueSceneSpec;
  chapterKey: string;
  chapterTitle: string;
  sequenceKey: string;
  sequenceTitle: string;
  jsonPath: string;
  flatIndex: number;
}

/**
 * Flattens both hierarchical `chapters[].sequences[].scenes[]` (MDE v7) and flat `scenes[]`
 * (MDE v2..v6/v7 simple) into a deterministic list with exact jsonPath metadata.
 */
export function flattenProjectScenes(spec: MdeProjectSpec): FlattenedSceneRef[] {
  const out: FlattenedSceneRef[] = [];
  if (Array.isArray(spec.chapters) && spec.chapters.length > 0) {
    spec.chapters.forEach((ch, ci) => {
      if (Array.isArray(ch.sequences) && ch.sequences.length > 0) {
        ch.sequences.forEach((seq, si) => {
          (seq.scenes || []).forEach((scene, ri) => {
            out.push({
              scene,
              chapterKey: ch.key,
              chapterTitle: ch.title,
              sequenceKey: seq.key,
              sequenceTitle: seq.title,
              jsonPath: `$.chapters[${ci}].sequences[${si}].scenes[${ri}]`,
              flatIndex: out.length,
            });
          });
        });
      } else {
        (ch.scenes || []).forEach((scene, ri) => {
          out.push({
            scene,
            chapterKey: ch.key,
            chapterTitle: ch.title,
            sequenceKey: `${ch.key}.default`,
            sequenceTitle: ch.title,
            jsonPath: `$.chapters[${ci}].scenes[${ri}]`,
            flatIndex: out.length,
          });
        });
      }
    });
    return out;
  }

  (spec.scenes || []).forEach((scene, i) => {
    out.push({
      scene,
      chapterKey: 'chapter.default',
      chapterTitle: spec.title || 'Main',
      sequenceKey: 'sequence.default',
      sequenceTitle: spec.title || 'Main',
      jsonPath: `$.scenes[${i}]`,
      flatIndex: i,
    });
  });
  return out;
}

function slugKey(raw: string): string {
  return raw
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9_.:-]+/g, '_')
    .replace(/^_+|_+$/g, '') || 'scene';
}

function migrateCharacterToV7(
  charKey: string,
  rig: CharacterRigSpec,
  stripVoiceForAudioTrack: boolean,
): CharacterRigSpec {
  const isRive = rig.renderer === 'rive' || rig.renderer === 'rive-wasm' || Boolean(rig.riveSrc || rig.riveRef);
  const out: CharacterRigSpec = {
    key: rig.key || `character.${slugKey(charKey)}`,
    name: rig.name,
    ...(rig.role ? { role: rig.role } : {}),
    ...(!stripVoiceForAudioTrack && rig.voice ? { voice: rig.voice } : {}),
    ...(!stripVoiceForAudioTrack && rig.voiceRate ? { voiceRate: rig.voiceRate } : {}),
    ...(rig.scale !== undefined ? { scale: rig.scale } : {}),
    appearance: {
      ...(rig.appearance || {}),
      ...(rig.paletteRole ? { paletteRole: rig.paletteRole } : {}),
      ...(rig.secondaryRole ? { secondaryRole: rig.secondaryRole } : {}),
      ...(rig.accentRole ? { accentRole: rig.accentRole } : {}),
      ...(rig.skinColor ? { skinColor: rig.skinColor } : {}),
      ...(rig.hairColor ? { hairColor: rig.hairColor } : {}),
      ...(rig.hairStyle ? { hairStyle: rig.hairStyle } : {}),
      ...(rig.glasses ? { glasses: rig.glasses } : {}),
      ...(rig.outfit ? { outfit: rig.outfit } : {}),
      ...(rig.prop ? { prop: rig.prop } : {}),
      ...(rig.beard !== undefined ? { beard: rig.beard } : {}),
      ...(rig.backdrop ? { backdrop: rig.backdrop } : {}),
    },
    backends: {
      default: rig.backends?.default || (isRive ? 'rive-wasm' : 'editorial-svg'),
      ...(isRive
        ? {
            rive: {
              ...(rig.backends?.rive || {}),
              ...(rig.riveSrc ? { riveSrc: rig.riveSrc } : {}),
              ...(rig.riveRef ? { assetRef: rig.riveRef } : {}),
              ...(rig.artboard ? { artboard: rig.artboard } : {}),
              ...(rig.stateMachine ? { stateMachine: rig.stateMachine } : {}),
            },
          }
        : { 'editorial-svg': rig.backends?.['editorial-svg'] || {} }),
    },
  };
  return out;
}

function migrateSceneToV7(
  rawScene: ArtistiqueSceneSpec,
  idx: number,
  seenKeys: Set<string>,
  idToKey: Map<string, string>,
): ArtistiqueSceneSpec {
  const s = structuredClone(rawScene) as Record<string, any>;
  const oldId = typeof s.id === 'string' && s.id.trim() ? s.id.trim() : undefined;
  let canonicalKey =
    typeof s.key === 'string' && s.key.trim()
      ? s.key.trim()
      : `scene.${slugKey(oldId || `s${String(idx + 1).padStart(2, '0')}`)}`;
  if (seenKeys.has(canonicalKey)) {
    canonicalKey = `${canonicalKey}_${idx + 1}`;
  }
  seenKeys.add(canonicalKey);
  if (oldId) idToKey.set(oldId, canonicalKey);
  s.key = canonicalKey;
  delete s.id;

  // Consolidate payload into unified `content`
  let content: Record<string, any> =
    s.content && typeof s.content === 'object' ? { ...s.content } : {};

  for (const legacyKey of LEGACY_PAYLOAD_KEYS) {
    if (s[legacyKey] !== undefined) {
      const val = s[legacyKey];
      if (Object.keys(content).length === 0) {
        if (Array.isArray(val)) {
          content = { items: val };
        } else if (val && typeof val === 'object') {
          content = { ...(val as Record<string, any>) };
        }
      }
      delete s[legacyKey];
    }
  }

  // Move character-stage fields into content
  if (s.layout === 'character-stage') {
    for (const ck of ['characterRef', 'secondaryCharacterRef', 'backdrop', 'pose', 'expression', 'dialogue', 'parallax'] as const) {
      if (s[ck] !== undefined) {
        if (content[ck] === undefined) content[ck] = s[ck];
        delete s[ck];
      }
    }
  }

  // Normalize video-overlay-card legacy keys (`mode` -> `frameMode`, `callout` -> `callouts[]`)
  if (s.layout === 'video-overlay-card') {
    if (content.mode !== undefined) {
      if (!content.frameMode) content.frameMode = content.mode;
      delete content.mode;
    }
    if (content.callout !== undefined) {
      if (!Array.isArray(content.callouts)) {
        content.callouts = [{ text: String(content.callout), tone: 'accent' }];
      }
      delete content.callout;
    }
  }

  if (Object.keys(content).length > 0) {
    s.content = content;
  }

  // Convert legacy `beats[]` and `triggers[]` into keyed `cues[]`
  const cues: SceneCueEvent[] = Array.isArray(s.cues) ? [...s.cues] : [];
  if (Array.isArray(s.beats)) {
    for (const b of s.beats) {
      cues.push({
        atSec: Number(b.atSec ?? 0.2),
        target: b.target || 'title',
        action: b.action || 'reveal',
        ...(b.sfx ? { sfx: b.sfx } : {}),
      });
    }
    delete s.beats;
  }
  if (Array.isArray(s.triggers)) {
    for (const tr of s.triggers) {
      cues.push({
        atSec: Number(tr.atSec ?? 0.2),
        ...(tr.onWord ? { atWord: tr.onWord } : {}),
        target: tr.target || 'title',
        action: tr.action === 'camera-punch' ? 'pan' : tr.action || 'reveal',
        ...(tr.sfx ? { sfx: tr.sfx } : {}),
      });
    }
    delete s.triggers;
  }

  if (cues.length > 0) {
    const kSlug = slugKey(canonicalKey.replace(/^scene\./, ''));
    s.cues = cues.map((c, ci) => ({
      key: c.key || `cue.${kSlug}.${ci}`,
      atSec: Number(c.atSec ?? 0),
      ...(c.atWord ? { atWord: c.atWord } : {}),
      ...(c.audioPeakRef !== undefined ? { audioPeakRef: c.audioPeakRef } : {}),
      target: c.target || c.targetKey || (typeof c.reveal === 'string' ? c.reveal : 'title'),
      action: c.action || (c.trigger ? 'trigger' : c.attitude ? 'attitude' : 'reveal'),
      ...(c.trigger ? { trigger: c.trigger } : {}),
      ...(c.attitude ? { attitude: c.attitude } : {}),
      ...(c.sfx ? { sfx: c.sfx } : {}),
    }));
  }

  return s as ArtistiqueSceneSpec;
}

export interface MigrateToV7Result {
  spec: MdeProjectSpec;
  vision?: MdeVisionFile;
  idToKey: Record<string, string>;
  changes: string[];
}

export function migrateToV7(
  rawSpec: MdeProjectSpec,
  opts: { vision?: MdeVisionFile } = {},
): MigrateToV7Result {
  const spec = structuredClone(rawSpec);
  const changes: string[] = [];
  const prevSchema = spec.$schema || 'unversioned';
  spec.$schema = 'mde/v7';
  spec.schemaVersion = '7.0.0';
  changes.push(`schema:${prevSchema}->mde/v7`);

  // Promote top-level format/theme/fps into direction
  spec.direction = {
    format: spec.direction?.format || spec.format || '16:9',
    fps: spec.direction?.fps || spec.fps || 24,
    ...(spec.direction || {}),
  };
  if (spec.theme && !spec.direction.theme) spec.direction.theme = spec.theme;
  delete spec.format;
  delete spec.theme;
  delete spec.fps;
  if (spec.id) {
    spec.key = spec.key || `project.${slugKey(spec.id)}`;
    delete spec.id;
  }

  const isAudioTrackMode = spec.direction.voiceSource === 'audioTrack';
  if (spec.characters) {
    const nextChars: Record<string, CharacterRigSpec> = {};
    for (const [k, rig] of Object.entries(spec.characters)) {
      nextChars[k] = migrateCharacterToV7(k, rig, isAudioTrackMode);
    }
    spec.characters = nextChars;
    changes.push(`characters:decoupled(${Object.keys(nextChars).length})`);
  }

  const seenKeys = new Set<string>();
  const idToKey = new Map<string, string>();
  if (Array.isArray(spec.chapters) && spec.chapters.length > 0) {
    let idx = 0;
    for (const ch of spec.chapters) {
      if (Array.isArray(ch.sequences)) {
        for (const seq of ch.sequences) {
          seq.scenes = (seq.scenes || []).map((sc) => migrateSceneToV7(sc, idx++, seenKeys, idToKey));
        }
      } else if (Array.isArray(ch.scenes)) {
        ch.scenes = ch.scenes.map((sc) => migrateSceneToV7(sc, idx++, seenKeys, idToKey));
      }
    }
  } else {
    spec.scenes = (spec.scenes || []).map((sc, idx) => migrateSceneToV7(sc, idx, seenKeys, idToKey));
  }
  changes.push(`scenes:migrated(${idToKey.size || seenKeys.size})`);

  // Rewrite soundbeds references
  if (spec.direction.soundbeds?.length) {
    for (const sb of spec.direction.soundbeds) {
      if (idToKey.has(sb.fromScene)) sb.fromScene = idToKey.get(sb.fromScene)!;
      if (idToKey.has(sb.toScene)) sb.toScene = idToKey.get(sb.toScene)!;
    }
  }

  // Rewrite optional vision.acts[].scenes
  let vision: MdeVisionFile | undefined;
  if (opts.vision) {
    vision = structuredClone(opts.vision);
    (vision as any).schemaVersion = '7.0.0';
    vision.acts = (vision.acts || []).map((act, i) => ({
      ...act,
      key: (act as any).key || (act as any).id || `act.${i + 1}`,
      scenes: (act.scenes || []).map((sid) => idToKey.get(sid) || sid),
    })) as any;
    for (const act of vision.acts) {
      delete (act as any).id;
    }
  }

  return {
    spec,
    vision,
    idToKey: Object.fromEntries(idToKey.entries()),
    changes,
  };
}
