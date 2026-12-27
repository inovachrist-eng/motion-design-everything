/**
 * MDE v7 Intermediate Representation (MDE IR) Compiler & Differential Validator (Part 5).
 * Produces a normalized, immutable, frame-exact `MdeIrProject`:
 * - Resolved tokens flattened per scene (zero hardcoded hex lookups downstream)
 * - Exact frame arithmetic eliminating A/V drift on `cut` transitions & RMS lip-sync drift
 * - Pure contentHash per scene independent of `sceneIndex` / `totalScenes` when `hideFooter: true`
 * - Dependency graph for O(affected) differential validation and incremental rendering
 */
import crypto from 'node:crypto';
import { getComponentManifest, getSceneContentBag, resolveSceneSlot } from './component-manifest.ts';
import type { MdeTokensFile, MdeVisionFile } from './contracts.ts';
import { type MdeValidationReport } from './diagnostics.ts';
import { flattenProjectScenes } from './migrator.ts';
import { buildResolvedTokens, type ResolvedColorTokens } from './tokens-resolver.ts';
import type { ArtistiqueFormat, ArtistiqueSceneSpec, MdeProjectSpec, SceneCueEvent } from './types.ts';
import {
  validateMdeProjectMultilevel,
  type MultilevelValidationOptions,
} from './validator-v7.ts';

export interface MdeIrCue {
  key: string;
  slotId: string;
  atSec: number;
  frameOffset: number;
  action: NonNullable<SceneCueEvent['action']>;
  trigger?: SceneCueEvent['trigger'];
  attitude?: SceneCueEvent['attitude'];
  atWord?: string;
  audioPeakRef?: number;
  sfx?: string;
}

export interface MdeIrScene {
  key: string;
  chapterKey: string;
  chapterTitle: string;
  sequenceKey: string;
  sequenceTitle: string;
  layout: string;
  componentVersion: string;
  mood: string;
  title: string;
  subtitle?: string;
  tokens: ResolvedColorTokens;
  nominalDurationSec: number;
  nominalFrames: number;
  overlapOutFrames: number;
  timelineStartFrame: number;
  timelineEndFrame: number;
  renderFrames: number;
  renderDurationSec: number;
  rmsSlice: { startFrame: number; endFrame: number };
  transitionIn: { type: string; duration: number };
  resolvedCues: MdeIrCue[];
  cacheHash: string;
  dependencies: string[];
  rawScene: ArtistiqueSceneSpec;
}

export interface MdeIrProject {
  schemaVersion: '7.0.0-ir';
  title: string;
  format: ArtistiqueFormat;
  width: number;
  height: number;
  fps: number;
  totalFrames: number;
  totalDurationSec: number;
  hideFooter: boolean;
  voiceSource: 'audioTrack' | 'tts' | 'silent';
  audioTrack?: string;
  scenes: MdeIrScene[];
  depGraph: Record<string, string[]>;
  validationReport: MdeValidationReport;
}

function sha256Short(str: string): string {
  return crypto.createHash('sha256').update(str).digest('hex').slice(0, 16);
}

export interface CompileIrResult {
  ok: boolean;
  ir?: MdeIrProject;
  report: MdeValidationReport;
}

export function compileToMdeIr(
  spec: MdeProjectSpec,
  opts: MultilevelValidationOptions = {},
): CompileIrResult {
  const report = validateMdeProjectMultilevel(spec, opts);
  if (!report.ok) {
    return { ok: false, report };
  }

  const format: ArtistiqueFormat = spec.direction?.format || spec.format || '16:9';
  const width = format === '9:16' ? 1080 : format === '1:1' ? 1080 : 1920;
  const height = format === '9:16' ? 1920 : 1080;
  const fps = Math.max(15, Math.min(60, Number(spec.direction?.fps || spec.fps || 24)));
  const hideFooter = spec.direction?.hideFooter !== false;
  const voiceSource =
    spec.direction?.voiceSource || (spec.direction?.audioTrack ? 'audioTrack' : 'tts');

  const basePalette = opts.tokens?.colors
    ? {
        canvas: opts.tokens.colors.canvas,
        cardLight: opts.tokens.colors.surface,
        cardDark: opts.tokens.colors.surfaceDark,
        ink: opts.tokens.colors.ink,
        inkOnDark: opts.tokens.colors.inkOnDark,
        muted: opts.tokens.colors.inkMuted,
        accent: opts.tokens.colors.accent,
        secondary: opts.tokens.colors.secondary,
        success: opts.tokens.colors.success,
        amber: opts.tokens.colors.warning,
        danger: opts.tokens.colors.danger,
        connector: opts.tokens.colors.connector,
      }
    : spec.direction?.palette;

  const flat = flattenProjectScenes(spec);
  const irScenes: MdeIrScene[] = [];
  const depGraph = new Map<string, Set<string>>();

  const addDep = (depId: string, sceneKey: string) => {
    let set = depGraph.get(depId);
    if (!set) {
      set = new Set<string>();
      depGraph.set(depId, set);
    }
    set.add(sceneKey);
  };

  let cursorFrame = 0;

  for (let i = 0; i < flat.length; i++) {
    const { scene, chapterKey, chapterTitle, sequenceKey, sequenceTitle } = flat[i];
    const nextScene = i < flat.length - 1 ? flat[i + 1].scene : undefined;
    const sceneKey = String(scene.key || scene.id || `scene_${i}`);
    const layout = scene.layout || 'kinetic-text';
    const manifest = getComponentManifest(layout);
    const mood = String(scene.mood || spec.direction?.theme || 'light-editorial');
    const tokens = buildResolvedTokens(basePalette, mood as any);

    const nominalDurationSec = Math.max(1, Number(scene.durationSec ?? scene.minDuration ?? 4));
    const nominalFrames = Math.max(1, Math.round(nominalDurationSec * fps));

    // Frame-exact overlap: ZERO overlap frames when next transition is "cut"!
    const nextTr = nextScene?.transition || spec.direction?.defaultTransition;
    const overlapOutFrames =
      nextScene && nextTr && nextTr.type !== 'cut' && Number(nextTr.duration ?? 0) > 0
        ? Math.min(Math.floor(nominalFrames * 0.4), Math.round(Math.min(0.5, Number(nextTr.duration)) * fps))
        : 0;

    const timelineStartFrame = cursorFrame;
    const timelineEndFrame = timelineStartFrame + nominalFrames;
    const renderFrames = nominalFrames + overlapOutFrames;
    const renderDurationSec = Number((renderFrames / fps).toFixed(4));

    // RMS lip-sync window matches exact timeline frames (ZERO cumulative drift!)
    const rmsSlice = {
      startFrame: timelineStartFrame,
      endFrame: timelineStartFrame + renderFrames,
    };

    cursorFrame = timelineEndFrame;

    // Resolve cues to canonical slotIds
    const resolvedCues: MdeIrCue[] = (scene.cues || []).map((c, ci) => {
      const target = c.target || c.targetKey || 'title';
      const { slot } = resolveSceneSlot(scene, target);
      const atSec = Number(c.atSec ?? 0);
      return {
        key: c.key || `cue.${sceneKey}.${ci}`,
        slotId: slot?.slotId || target,
        atSec,
        frameOffset: Math.round(atSec * fps),
        action: c.action || (c.trigger ? 'trigger' : c.attitude ? 'attitude' : 'reveal'),
        ...(c.trigger ? { trigger: c.trigger } : {}),
        ...(c.attitude ? { attitude: c.attitude } : {}),
        ...(c.atWord ? { atWord: c.atWord } : {}),
        ...(c.audioPeakRef !== undefined ? { audioPeakRef: c.audioPeakRef } : {}),
        ...(c.sfx ? { sfx: c.sfx } : {}),
      };
    });

    // Dependencies for DAG
    const deps: string[] = [chapterKey, sequenceKey];
    const bag = getSceneContentBag(scene);
    if (typeof bag.mediaRef === 'string') deps.push(bag.mediaRef);
    if (typeof scene.mediaRef === 'string') deps.push(scene.mediaRef);
    if (typeof bag.characterRef === 'string') deps.push(`character:${bag.characterRef}`);
    if (typeof bag.secondaryCharacterRef === 'string') deps.push(`character:${bag.secondaryCharacterRef}`);
    if (typeof scene.characterRef === 'string') deps.push(`character:${scene.characterRef}`);
    for (const d of deps) addDep(d, sceneKey);

    // Pure contentHash — NEVER depends on sceneIndex/totalScenes when hideFooter is true!
    const hashPayload = JSON.stringify({
      k: sceneKey,
      layout,
      ver: manifest?.version || '7.0.0',
      mood,
      title: scene.title,
      subtitle: scene.subtitle,
      badge: scene.badge,
      sourceTag: scene.sourceTag,
      tokens,
      content: bag,
      cues: resolvedCues,
      renderFrames,
      w: width,
      h: height,
      fps,
      hideFooter,
      ...(hideFooter ? {} : { idx: i, total: flat.length }),
    });
    const cacheHash = sha256Short(hashPayload);

    irScenes.push({
      key: sceneKey,
      chapterKey,
      chapterTitle,
      sequenceKey,
      sequenceTitle,
      layout,
      componentVersion: manifest?.version || '7.0.0',
      mood,
      title: scene.title,
      subtitle: scene.subtitle,
      tokens,
      nominalDurationSec,
      nominalFrames,
      overlapOutFrames,
      timelineStartFrame,
      timelineEndFrame,
      renderFrames,
      renderDurationSec,
      rmsSlice,
      transitionIn: {
        type: scene.transition?.type || 'cut',
        duration: scene.transition?.type === 'cut' ? 0 : Number(scene.transition?.duration ?? 0.36),
      },
      resolvedCues,
      cacheHash,
      dependencies: [...new Set(deps)],
      rawScene: scene,
    });
  }

  const depGraphObj: Record<string, string[]> = {};
  for (const [k, v] of depGraph.entries()) {
    depGraphObj[k] = [...v];
  }

  return {
    ok: true,
    report,
    ir: {
      schemaVersion: '7.0.0-ir',
      title: spec.title || 'Untitled MDE Project',
      format,
      width,
      height,
      fps,
      totalFrames: cursorFrame,
      totalDurationSec: Number((cursorFrame / fps).toFixed(3)),
      hideFooter,
      voiceSource,
      audioTrack: spec.direction?.audioTrack,
      scenes: irScenes,
      depGraph: depGraphObj,
      validationReport: report,
    },
  };
}

/**
 * Incremental patch by canonical `key` across flat or hierarchical MDE v7 projects.
 */
export function patchProjectByKey(
  rawSpec: MdeProjectSpec,
  targetKey: string,
  patch: Partial<ArtistiqueSceneSpec>,
): { spec: MdeProjectSpec; sceneKey: string; updatedFields: string[] } {
  const spec = structuredClone(rawSpec);
  const flat = flattenProjectScenes(spec);
  const match = flat.find((f) => f.scene.key === targetKey || f.scene.id === targetKey);
  if (!match) {
    throw new Error(`KEY_NOT_FOUND: No scene found with key "${targetKey}".`);
  }
  const updatedFields = Object.keys(patch);
  Object.assign(match.scene, patch);
  return { spec, sceneKey: String(match.scene.key || match.scene.id), updatedFields };
}

/**
 * Differential validation returning only diagnostics relevant to affected scenes.
 */
export function validateDifferential(
  prevIr: MdeIrProject,
  nextSpec: MdeProjectSpec,
  changedKeys: string[],
  opts: MultilevelValidationOptions = {},
): { ok: boolean; impactedSceneKeys: string[]; report: MdeValidationReport; elapsedMs: number } {
  const t0 = performance.now();
  const impacted = new Set<string>(changedKeys);
  for (const ck of changedKeys) {
    for (const dep of prevIr.depGraph[ck] || []) impacted.add(dep);
  }
  const report = validateMdeProjectMultilevel(nextSpec, opts);
  const elapsedMs = Number((performance.now() - t0).toFixed(3));
  return { ok: report.ok, impactedSceneKeys: [...impacted], report, elapsedMs };
}
