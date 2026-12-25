import { patchSceneElement, type SceneNode } from './scene-graph.ts';
import type { ArtistiqueSceneSpec, MdeProjectSpec } from './types.ts';

export interface PatchOperation {
  op: 'add' | 'update' | 'remove';
  sceneId: string;
  elementId?: string;
  element?: SceneNode;
  patch?: Record<string, unknown>;
}

export interface TransactionalPatchResult {
  spec: MdeProjectSpec;
  revisionBefore: number;
  revisionAfter: number;
  appliedCount: number;
  snapshotBefore: MdeProjectSpec;
}

/**
 * Transactional differential patch with optimistic concurrency (`expectedRevision`) and rollback snapshot.
 */
export function applyTransactionalPatch(
  rawSpec: MdeProjectSpec,
  input: { expectedRevision: number; operations: PatchOperation[] },
): TransactionalPatchResult {
  const currentRev = rawSpec.revision ?? 0;
  if (currentRev !== input.expectedRevision) {
    throw new Error(
      `REVISION_CONFLICT: expected revision ${input.expectedRevision}, but current revision is ${currentRev}.`,
    );
  }
  const snapshotBefore = structuredClone(rawSpec);
  let working = structuredClone(rawSpec);

  for (const op of input.operations) {
    const scene = working.scenes.find((s) => s.id === op.sceneId);
    if (!scene) throw new Error(`Scene "${op.sceneId}" not found.`);

    if (op.op === 'add' && op.element) {
      if (!scene.composition) scene.composition = { width: 1920, height: 1080, elements: [] };
      scene.composition.elements.push(op.element);
    } else if (op.op === 'update' && op.elementId && op.patch) {
      working = patchSceneElement(working, op.sceneId, op.elementId, op.patch as Partial<SceneNode>).spec;
    } else if (op.op === 'update' && !op.elementId && op.patch) {
      working = patchMdeScene(working, op.sceneId, op.patch as Partial<ArtistiqueSceneSpec>).spec;
    } else if (op.op === 'remove' && op.elementId && scene.composition?.elements) {
      scene.composition.elements = scene.composition.elements.filter((e) => e.id !== op.elementId);
    } else if (op.op === 'remove' && !op.elementId) {
      working = removeMdeScene(working, op.sceneId);
    }
  }

  const revisionAfter = currentRev + 1;
  working.revision = revisionAfter;
  return {
    spec: working,
    revisionBefore: currentRev,
    revisionAfter,
    appliedCount: input.operations.length,
    snapshotBefore,
  };
}

export interface PatchResult {
  spec: MdeProjectSpec;
  sceneId: string;
  changedFields: string[];
}

export function patchMdeScene(
  rawSpec: MdeProjectSpec,
  sceneId: string,
  patch: Partial<ArtistiqueSceneSpec>,
): PatchResult {
  const spec = structuredClone(rawSpec);
  const idx = spec.scenes.findIndex((s) => s.id === sceneId);
  if (idx < 0) {
    throw new Error(`Scene "${sceneId}" not found in MDE project.`);
  }
  const prev = spec.scenes[idx];
  const changedFields = Object.keys(patch).filter((k) => {
    const key = k as keyof ArtistiqueSceneSpec;
    return JSON.stringify(prev[key]) !== JSON.stringify(patch[key]);
  });
  spec.scenes[idx] = { ...prev, ...patch, id: prev.id };
  return { spec, sceneId, changedFields };
}

export function addMdeScene(
  rawSpec: MdeProjectSpec,
  scene: ArtistiqueSceneSpec,
  index?: number,
): MdeProjectSpec {
  const spec = structuredClone(rawSpec);
  if (spec.scenes.some((s) => s.id === scene.id)) {
    throw new Error(`Duplicate scene id "${scene.id}".`);
  }
  if (index === undefined || index >= spec.scenes.length) {
    spec.scenes.push(scene);
  } else {
    spec.scenes.splice(Math.max(0, index), 0, scene);
  }
  return spec;
}

export function removeMdeScene(rawSpec: MdeProjectSpec, sceneId: string): MdeProjectSpec {
  const spec = structuredClone(rawSpec);
  const next = spec.scenes.filter((s) => s.id !== sceneId);
  if (next.length === spec.scenes.length) {
    throw new Error(`Scene "${sceneId}" not found.`);
  }
  if (next.length === 0) {
    throw new Error('Cannot remove the last remaining scene.');
  }
  spec.scenes = next;
  return spec;
}

export function reorderMdeScenes(rawSpec: MdeProjectSpec, orderedIds: string[]): MdeProjectSpec {
  const spec = structuredClone(rawSpec);
  const byId = new Map(spec.scenes.map((s) => [s.id, s]));
  if (orderedIds.length !== spec.scenes.length || orderedIds.some((id) => !byId.has(id))) {
    throw new Error('orderedIds must contain every existing scene id exactly once.');
  }
  spec.scenes = orderedIds.map((id) => byId.get(id)!);
  return spec;
}
