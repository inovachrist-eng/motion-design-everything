/**
 * Reads the chapters, sequences and scenes of a film as one flat list of scenes,
 * and names the root fields that `scene.content` replaced.
 */
import type { ArtistiqueSceneSpec, MdeProjectSpec } from './types.ts';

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
