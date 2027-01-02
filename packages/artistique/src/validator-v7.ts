/**
 * MDE v7 Multilevel Static Validator (Part 3 — 100% pure, ZERO side effects).
 * Runs all 6 static validation levels BEFORE any Playwright/Chrome/WASM/FFmpeg call:
 *   3.1 Syntax & unified `content` payload (eradicates Schema Drift)
 *   3.2 Semantic & referential (cue targets, Target<->Action matrix, refs, cycles)
 *   3.3 Temporal & Audio-driven (voiceSource, empty dialogue, bounds, reveal FSM, rhythm)
 *   3.4 Static geometry & WCAG contrast
 *   3.5 Resources (files on disk, clip durations vs trimStart/loop, audioTrack duration)
 *   3.6 Backend capabilities & declarative contracts
 */
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { AQUI_OVERLAY_TYPES, getAquiStylePreset } from './aqui-styles.ts';
import { checkBackendCapability, type BackendCapabilityName } from './backends.ts';
import {
  getComponentManifest,
  getSceneContentBag,
  resolveSceneSlot,
  SUPPORTED_ACTIONS_BY_SLOT_KIND,
  type CueActionName,
} from './component-manifest.ts';
import { evaluateContracts, type ContractRuleSpec } from './contract-engine.ts';
import type { MdeTokensFile, MdeVisionAct, MdeVisionFile } from './contracts.ts';
import { contrastRatio, isDarkSurface } from './contrast-guard.ts';
import {
  buildValidationReport,
  createDiagnostic,
  type MdeDiagnostic,
  type MdeValidationReport,
} from './diagnostics.ts';
import { flattenProjectScenes, LEGACY_PAYLOAD_KEYS } from './flatten.ts';
import { buildResolvedTokens } from './tokens-resolver.ts';
import { importsReadByPages } from './scene-page.ts';
import { checkUses, placeUses } from './scene-use.ts';
import type { ArtistiqueSceneSpec, MdeProjectSpec } from './types.ts';

export interface AudioBlueprintData {
  durationSec?: number;
  energyPeaks?: Array<{ atSec: number; rmsDb?: number }>;
  pauses?: Array<{ startSec: number; endSec: number; cutCandidate?: boolean }>;
}

export interface MultilevelValidationOptions {
  file?: string;
  baseDir?: string;
  repoRoot?: string;
  vision?: MdeVisionFile;
  tokens?: MdeTokensFile;
  audioBlueprint?: AudioBlueprintData;
  strictV7?: boolean;
  checkFilesOnDisk?: boolean;
  probeMediaDurations?: boolean;
}

const META_PROMPT_RE =
  /rythme\s+éditorial|3[–-]6s\s+par\s+beat|placeholder|\bTODO\b|MDE\s*v\d+(?:\.\d+)?|Motion\s+Studio|Living\s+Cinema|Editorial\s+Tech|schéma\s+2d|diagramme\s+2d|rendu\s+3d|flat\s+vector|b-roll/i;

const STAGE_DIRECTION_RE =
  /^(ouverture\s+sur|comparaison\s+visuelle|visualisation\s+spatiale|plan\s+large|plan\s+serré|zoom\s+sur|transition\s+vers|vue\s+aérienne|schéma\s+animé|gros\s+plan\s+sur|fondu\s+vers|caméra\s+sur)\b/i;

const HEX_RE = /#[0-9a-fA-F]{6}\b/g;

const mediaDurationCache = new Map<string, number>();

function probeMediaDurationCached(filePath: string): number | null {
  if (!fs.existsSync(filePath)) return null;
  let mtimeMs = 0;
  try {
    mtimeMs = fs.statSync(filePath).mtimeMs;
  } catch {
    return null;
  }
  const cacheKey = `${filePath}|${mtimeMs}`;
  if (mediaDurationCache.has(cacheKey)) return mediaDurationCache.get(cacheKey)!;
  const res = spawnSync(
    'ffprobe',
    ['-v', 'error', '-show_entries', 'format=duration', '-of', 'default=noprint_wrappers=1:nokey=1', filePath],
    { encoding: 'utf8', timeout: 5000 },
  );
  if (res.status !== 0) return null;
  const val = parseFloat((res.stdout || '').trim());
  if (!Number.isFinite(val) || val <= 0) return null;
  mediaDurationCache.set(cacheKey, val);
  return val;
}

function collectStrings(val: unknown, out: string[] = []): string[] {
  if (typeof val === 'string') out.push(val);
  else if (Array.isArray(val)) for (const x of val) collectStrings(x, out);
  else if (val && typeof val === 'object') {
    for (const [k, v] of Object.entries(val as Record<string, unknown>)) {
      if (k === 'icon' || k === 'accentHex' || k === 'color' || k === 'mediaRef' || k === 'src' || k === 'key') continue;
      collectStrings(v, out);
    }
  }
  return out;
}

function resolveLocalPath(baseDir: string | undefined, p: string): string {
  if (path.isAbsolute(p)) return path.normalize(p);
  return path.resolve(baseDir || process.cwd(), p);
}

function detectAnchorCycles(scene: ArtistiqueSceneSpec): string[] {
  const elements = scene.composition?.elements;
  if (!Array.isArray(elements) || !elements.length) return [];
  const deps = new Map<string, string>();
  for (const el of elements) {
    const id = (el as any).key || el.id;
    const target = el.anchor?.target;
    if (id && target) deps.set(String(id), String(target));
  }
  const cycles: string[] = [];
  for (const start of deps.keys()) {
    const visited = new Set<string>();
    let cur: string | undefined = start;
    while (cur && deps.has(cur)) {
      if (visited.has(cur)) {
        cycles.push(start);
        break;
      }
      visited.add(cur);
      cur = deps.get(cur);
    }
  }
  return cycles;
}

function calcStdDev(values: number[]): number {
  if (values.length < 2) return 0;
  const mean = values.reduce((a, b) => a + b, 0) / values.length;
  const variance = values.reduce((a, v) => a + (v - mean) ** 2, 0) / values.length;
  return Math.sqrt(variance);
}

export function validateMdeProjectMultilevel(
  spec: MdeProjectSpec,
  opts: MultilevelValidationOptions = {},
): MdeValidationReport {
  const file = opts.file || 'film.mdsl';
  const strictV7 = Boolean(opts.strictV7 || spec.$schema === 'mde/v7' || spec.schemaVersion === '7.0.0');
  const checkDisk = opts.checkFilesOnDisk !== false && Boolean(opts.baseDir);
  const probeDurs = opts.probeMediaDurations ?? checkDisk;
  const diagnostics: MdeDiagnostic[] = [];

  const flat = flattenProjectScenes(spec);
  placeUses(flat.map((f) => f.scene));
  const totalDurationSec = flat.reduce((acc, f) => acc + Number(f.scene.durationSec ?? f.scene.minDuration ?? 4), 0);

  // Build vision act lookup map (supports both scene.key and scene.id)
  const actByScene = new Map<string, MdeVisionAct>();
  if (opts.vision?.acts?.length) {
    for (const act of opts.vision.acts) {
      for (const sRef of act.scenes || []) {
        actByScene.set(sRef, act);
      }
    }
  }

  // Merge palette from external tokens if provided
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

  const format = spec.direction?.format || spec.format || '16:9';
  const canvasW = format === '9:16' ? 1080 : format === '1:1' ? 1080 : 1920;
  const canvasH = format === '9:16' ? 1920 : 1080;

  // 3.1 Root schema checks
  if (!strictV7 && spec.$schema && spec.$schema !== 'mde/v7') {
    diagnostics.push(
      createDiagnostic({
        code: 'MDE_DEPRECATED_SCHEMA_VERSION',
        severity: 'warn',
        layer: 'syntax',
        checkKind: 'heuristic_quality',
        file,
        jsonPath: '$.$schema',
        message: `Schema "${spec.$schema}" is older than "mde/v7".`,
        actual: spec.$schema,
        expected: 'mde/v7',
        suggestedFix: 'Write `mde 7` at the top of film.mdsl.',
        affectedDependencies: [],
      }),
    );
  }

  // 3.3 Audio source coherence at project level
  const voiceSource = spec.direction?.voiceSource;
  const hasAudioTrack = Boolean(spec.direction?.audioTrack);
  const declaredChars = spec.characters || {};
  if (hasAudioTrack && Object.keys(declaredChars).length > 0 && !voiceSource) {
    diagnostics.push(
      createDiagnostic({
        code: 'MDE_AUDIO_SOURCE_CONFLICT',
        severity: 'error',
        layer: 'temporal',
        checkKind: 'deterministic_blocking',
        file,
        jsonPath: '$.direction.voiceSource',
        message: 'direction.audioTrack and characters are both declared without explicit direction.voiceSource.',
        expected: ['audioTrack', 'tts', 'silent'],
        suggestedFix: 'Set "voiceSource": "audioTrack" when using a master audio file.',
        affectedDependencies: Object.keys(declaredChars),
      }),
    );
  }
  if (voiceSource === 'audioTrack') {
    for (const [ck, rig] of Object.entries(declaredChars)) {
      if (rig.voice) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_AUDIO_UNUSED_TTS_VOICE',
            severity: 'warn',
            layer: 'temporal',
            checkKind: 'heuristic_quality',
            file,
            jsonPath: `$.characters.${ck}.voice`,
            elementKey: rig.key || `character.${ck}`,
            message: `Character "${ck}" declares TTS voice "${rig.voice}" while direction.voiceSource is "audioTrack".`,
            actual: rig.voice,
            suggestedFix: `Remove "voice" from characters.${ck} in audioTrack mode so voiceSource remains unambiguous.`,
            affectedDependencies: [ck],
          }),
        );
      }
    }
  }

  // 3.5 Verify external refs & assets on disk
  if (checkDisk) {
    for (const refKey of ['visionRef', 'tokensRef', 'audioBlueprintRef'] as const) {
      const refVal = spec[refKey];
      if (!refVal) continue;
      const full = resolveLocalPath(opts.baseDir, refVal);
      if (!fs.existsSync(full)) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_RESOURCE_FILE_NOT_FOUND',
            severity: 'error',
            layer: 'resource',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: `$.${refKey}`,
            message: `Referenced file "${refVal}" does not exist on disk.`,
            actual: full,
            suggestedFix: `Verify path "${refVal}" relative to ${opts.baseDir}.`,
            affectedDependencies: [],
          }),
        );
      }
    }
    if (spec.direction?.audioTrack && !spec.direction.audioTrack.startsWith('audio.')) {
      const full = resolveLocalPath(opts.baseDir, spec.direction.audioTrack);
      if (!fs.existsSync(full)) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_RESOURCE_FILE_NOT_FOUND',
            severity: 'error',
            layer: 'resource',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: '$.direction.audioTrack',
            message: `Master audioTrack "${spec.direction.audioTrack}" not found on disk.`,
            actual: full,
            suggestedFix: 'Fix direction.audioTrack path to point to an existing WAV/MP3 file.',
            affectedDependencies: [],
          }),
        );
      } else if (probeDurs) {
        const audioDur = probeMediaDurationCached(full);
        if (audioDur !== null && Math.abs(totalDurationSec - audioDur) > 3.5) {
          diagnostics.push(
            createDiagnostic({
              code: 'MDE_RESOURCE_AUDIO_DURATION_MISMATCH',
              severity: 'warn',
              layer: 'resource',
              checkKind: 'formal_invariant',
              file,
              jsonPath: '$.direction.audioTrack',
              message: `Total scene duration (${totalDurationSec.toFixed(2)}s) differs from master audioTrack (${audioDur.toFixed(2)}s) by > 3.5s.`,
              actual: Number(totalDurationSec.toFixed(2)),
              expected: Number(audioDur.toFixed(2)),
              suggestedFix: 'Adjust scene durations to match the master audioTrack duration.',
              affectedDependencies: [],
            }),
          );
        }
      }
    }
    for (const [assetKey, asset] of Object.entries(spec.imports?.assets || {})) {
      const full = resolveLocalPath(opts.baseDir, asset.src);
      if (!fs.existsSync(full)) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_RESOURCE_FILE_NOT_FOUND',
            severity: 'error',
            layer: 'resource',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: `$.imports.assets.${assetKey}.src`,
            elementKey: `assets.${assetKey}`,
            message: `Asset "assets.${assetKey}" file not found: ${asset.src}`,
            actual: full,
            suggestedFix: `Ensure "${asset.src}" exists on disk or remove assets.${assetKey}.`,
            affectedDependencies: [],
          }),
        );
      }
    }
  }

  // Track uniqueness & per-scene validation
  const seenKeys = new Set<string>();
  const usedImports = new Set<string>();
  const rawBlob = JSON.stringify(flat.map((f) => f.scene));
  for (const grp of ['assets', 'web', 'data', 'audio'] as const) {
    for (const k of Object.keys(spec.imports?.[grp] || {})) {
      if (rawBlob.includes(`${grp}.${k}`)) usedImports.add(`${grp}.${k}`);
    }
  }
  // Scenes made of ready components: each setting is checked against what the component accepts.
  for (const { scene } of opts.baseDir ? flat : []) {
    for (const p of checkUses(scene, spec.imports, opts.baseDir!)) {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_COMPONENT_SETTING',
          severity: 'error',
          layer: 'contract',
          checkKind: 'deterministic_blocking',
          file,
          jsonPath: `$.scenes[${scene.key ?? scene.id}].${p.path}`,
          message: `${p.path}: ${p.message}`,
          suggestedFix: p.fix,
          affectedDependencies: [],
        }),
      );
    }
  }
  // Scenes whose page is kept in its own file: the imports it reads count as used.
  for (const { scene } of opts.baseDir ? flat : []) {
    if (!scene.customHtmlRef) continue;
    const full = path.resolve(opts.baseDir!, scene.customHtmlRef);
    if (!fs.existsSync(full)) {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_RESOURCE_FILE_NOT_FOUND',
          severity: 'error',
          layer: 'resource',
          checkKind: 'deterministic_blocking',
          file,
          jsonPath: '$.scenes[].customHtmlRef',
          message: `Scene page "${scene.customHtmlRef}" does not exist on disk.`,
          actual: full,
          suggestedFix: `Verify path "${scene.customHtmlRef}" relative to ${opts.baseDir}.`,
          affectedDependencies: [],
        }),
      );
    }
  }
  if (opts.baseDir) for (const ref of importsReadByPages({ scenes: flat.map((f) => f.scene), imports: spec.imports } as never, opts.baseDir)) usedImports.add(ref);

  // 3.6 Character backend capabilities
  for (const [ck, rig] of Object.entries(declaredChars)) {
    const backend =
      rig.backends?.default ||
      (rig.renderer === 'rive' || rig.renderer === 'rive-wasm' ? 'rive-wasm' : 'editorial-svg');
    const rivSrc = rig.backends?.rive?.riveSrc || rig.riveSrc;
    const cap = checkBackendCapability(backend, backend === 'rive-wasm' ? 'riveWasm' : 'characterTriggers', {
      baseDir: opts.baseDir,
      repoRoot: opts.repoRoot,
      riveSrc: rivSrc,
    });
    if (!cap.supported) {
      const hasExplicitFallback = rig.backends?.fallback === 'editorial-svg';
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_BACKEND_UNSUPPORTED_CAPABILITY',
          severity: hasExplicitFallback ? 'warn' : 'error',
          layer: 'capability',
          checkKind: 'deterministic_blocking',
          file,
          jsonPath: `$.characters.${ck}.backends.default`,
          elementKey: rig.key || `character.${ck}`,
          message: `Character "${ck}" backend "${backend}" unavailable: ${cap.reason}`,
          actual: backend,
          expected: hasExplicitFallback ? 'editorial-svg (fallback)' : 'editorial-svg',
          suggestedFix: 'Switch character backend to "editorial-svg" or provide a valid .riv asset and WASM runtime.',
          affectedDependencies: [ck],
        }),
      );
    }
  }

  // Per-scene 6-level validation
  for (const item of flat) {
    const { scene, jsonPath } = item;
    const rawScene = scene as Record<string, any>;
    const sceneKey = String(scene.key || scene.id || `scene_${item.flatIndex}`);
    const dur = Number(scene.durationSec ?? scene.minDuration ?? 4);
    const manifest = getComponentManifest(scene.layout);

    // 3.1 Key uniqueness & deprecation
    if (strictV7 && !scene.key) {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_SYNTAX_MISSING_KEY',
          severity: 'error',
          layer: 'syntax',
          checkKind: 'deterministic_blocking',
          file,
          jsonPath: `${jsonPath}.key`,
          message: `Scene at ${jsonPath} is missing mandatory canonical "key" in MDE v7.`,
          suggestedFix: `Add "key": "scene.${scene.id || item.flatIndex}" and remove "id".`,
          affectedDependencies: [sceneKey],
        }),
      );
    }
    if (strictV7 && rawScene.id !== undefined) {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_SYNTAX_DEPRECATED_SCENE_ID',
          severity: 'error',
          layer: 'syntax',
          checkKind: 'deterministic_blocking',
          file,
          jsonPath: `${jsonPath}.id`,
          elementKey: sceneKey,
          message: `Dual identifier "id" is forbidden in strict MDE v7; use canonical "key" only.`,
          actual: rawScene.id,
          expected: 'key only',
          suggestedFix: `Remove "id": "${rawScene.id}" and reference "${sceneKey}" everywhere.`,
          affectedDependencies: [sceneKey],
        }),
      );
    }
    if (seenKeys.has(sceneKey)) {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_SYNTAX_DUPLICATE_KEY',
          severity: 'error',
          layer: 'syntax',
          checkKind: 'deterministic_blocking',
          file,
          jsonPath: `${jsonPath}.key`,
          elementKey: sceneKey,
          message: `Duplicate canonical scene key "${sceneKey}".`,
          actual: sceneKey,
          suggestedFix: 'Assign a globally unique canonical "key" to every scene.',
          affectedDependencies: [sceneKey],
        }),
      );
    }
    seenKeys.add(sceneKey);

    // 3.1 Unified `content` payload check (blocks Schema Drift)
    for (const legacyKey of LEGACY_PAYLOAD_KEYS) {
      if (rawScene[legacyKey] !== undefined) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_SYNTAX_LEGACY_PAYLOAD_KEY',
            severity: strictV7 ? 'error' : 'warn',
            layer: 'syntax',
            checkKind: strictV7 ? 'deterministic_blocking' : 'heuristic_quality',
            file,
            jsonPath: `${jsonPath}.${legacyKey}`,
            elementKey: sceneKey,
            message: `Legacy root payload key "${legacyKey}" in scene "${sceneKey}" causes Schema Drift.`,
            actual: legacyKey,
            expected: 'content',
            suggestedFix: `Move "${legacyKey}" payload under "content" and delete "${legacyKey}" from the scene root.`,
            affectedDependencies: [sceneKey],
          }),
        );
      }
    }

    // 3.1 Component layout existence & required content fields
    if (scene.layout && !manifest) {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_SYNTAX_UNKNOWN_LAYOUT',
          severity: 'error',
          layer: 'syntax',
          checkKind: 'deterministic_blocking',
          file,
          jsonPath: `${jsonPath}.layout`,
          elementKey: sceneKey,
          message: `Layout "${scene.layout}" is not registered in MDE ComponentManifests.`,
          actual: scene.layout,
          suggestedFix: 'Use a registered layout or author a declarative "composition" Scene Graph.',
          affectedDependencies: [sceneKey],
        }),
      );
    }

    const bag = getSceneContentBag(scene);
    if (scene.layout === 'video-overlay-card') {
      if (bag.mode !== undefined && strictV7) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_SYNTAX_UNKNOWN_CONTENT_FIELD',
            severity: 'error',
            layer: 'syntax',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: `${jsonPath}.content.mode`,
            elementKey: sceneKey,
            message: `video-overlay-card expects "frameMode", not legacy "mode".`,
            actual: bag.mode,
            expected: 'frameMode',
            suggestedFix: `Rename content.mode to content.frameMode ("fullscreen" | "archive-frame").`,
            affectedDependencies: [sceneKey],
          }),
        );
      }
      if (bag.callout !== undefined && strictV7) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_SYNTAX_UNKNOWN_CONTENT_FIELD',
            severity: 'error',
            layer: 'syntax',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: `${jsonPath}.content.callout`,
            elementKey: sceneKey,
            message: `video-overlay-card expects "callouts": [{ text, tone }], not legacy "callout".`,
            actual: bag.callout,
            expected: 'callouts[]',
            suggestedFix: `Convert content.callout into "callouts": [{ "text": "${String(bag.callout)}", "tone": "accent" }].`,
            affectedDependencies: [sceneKey],
          }),
        );
      }
      // 3.5 Clip duration check against scene durationSec when loop !== true
      if (probeDurs && typeof bag.mediaRef === 'string' && bag.mediaRef.startsWith('assets.')) {
        const assetDef = spec.imports?.assets?.[bag.mediaRef.slice(7)];
        if (assetDef && bag.loop !== true) {
          const full = resolveLocalPath(opts.baseDir, assetDef.src);
          const clipDur = probeMediaDurationCached(full);
          const trimStart = Number(bag.trimStart ?? 0);
          if (clipDur !== null && trimStart + dur > clipDur + 0.15) {
            diagnostics.push(
              createDiagnostic({
                code: 'MDE_RESOURCE_CLIP_DURATION_EXCEEDED',
                severity: 'error',
                layer: 'resource',
                checkKind: 'deterministic_blocking',
                file,
                jsonPath: `${jsonPath}.content.loop`,
                elementKey: sceneKey,
                message: `Video clip "${bag.mediaRef}" (${clipDur.toFixed(2)}s) is shorter than scene duration (${dur}s + trimStart ${trimStart}s) with loop !== true.`,
                actual: Number((trimStart + dur).toFixed(2)),
                expected: Number(clipDur.toFixed(2)),
                suggestedFix: 'Set "loop": true or reduce scene.durationSec to fit the clip.',
                affectedDependencies: [sceneKey, bag.mediaRef],
              }),
            );
          }
        }
      }
    }

    if (manifest && manifest.requiredContentFields.length > 0 && !scene.composition?.elements?.length) {
      for (const reqField of manifest.requiredContentFields) {
        const present =
          bag[reqField] !== undefined ||
          (reqField === 'characterRef' && scene.characterRef !== undefined) ||
          (reqField === 'mediaRef' && (bag.videoSrc !== undefined || bag.src !== undefined)) ||
          (reqField === 'points' && scene.chart?.points !== undefined) ||
          (reqField === 'type' && scene.chart?.type !== undefined) ||
          (reqField === 'sources' && scene.flowDiagram?.sources !== undefined) ||
          (reqField === 'target' && scene.flowDiagram?.target !== undefined) ||
          (reqField === 'milestones' && scene.timelineRail?.milestones !== undefined) ||
          (reqField === 'steps' && scene.cycleLoop?.steps !== undefined) ||
          (reqField === 'text' && scene.quote?.text !== undefined) ||
          (reqField === 'author' && scene.quote?.author !== undefined) ||
          (reqField === 'lines' && scene.code?.lines !== undefined) ||
          (reqField === 'beforeLines' && scene.codeDiff?.beforeLines !== undefined) ||
          (reqField === 'afterLines' && scene.codeDiff?.afterLines !== undefined) ||
          (reqField === 'items' && (scene.stats || scene.features || scene.collage || scene.comparisonArena?.items)) ||
          (reqField === 'command' && scene.cta?.command !== undefined);
        if (!present) {
          diagnostics.push(
            createDiagnostic({
              code: 'MDE_SYNTAX_MISSING_REQUIRED_CONTENT',
              severity: 'error',
              layer: 'syntax',
              checkKind: 'deterministic_blocking',
              file,
              jsonPath: `${jsonPath}.content.${reqField}`,
              elementKey: sceneKey,
              message: `Layout "${scene.layout}" requires content.${reqField} in scene "${sceneKey}".`,
              expected: manifest.requiredContentFields,
              suggestedFix: `Populate "content.${reqField}" according to the "${scene.layout}" component manifest.`,
              affectedDependencies: [sceneKey],
            }),
          );
        }
      }
    }

    // 3.2 Semantic checks: meta-prompt leaks, sign contradictions, hardcoded hex, anchor cycles
    const textVals = [
      scene.title,
      scene.subtitle || '',
      scene.voiceover || '',
      scene.sourceTag || '',
      ...collectStrings(bag),
      ...collectStrings(scene.dialogue),
    ];
    for (const s of textVals) {
      const m = META_PROMPT_RE.exec(s);
      if (m) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_SEMANTIC_META_PROMPT_LEAK',
            severity: 'error',
            layer: 'semantic',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: jsonPath,
            elementKey: sceneKey,
            message: `Meta-prompt leak "${m[0]}" detected in visible text of "${sceneKey}".`,
            actual: s.slice(0, 80),
            suggestedFix: 'Remove internal prompt/skill terms from on-screen text.',
            affectedDependencies: [sceneKey],
          }),
        );
        break;
      }
    }
    const spoken = String(scene.narration || scene.voiceover || '').trim();
    if (spoken && STAGE_DIRECTION_RE.test(spoken)) {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_SEMANTIC_STAGE_DIRECTION_IN_NARRATION',
          severity: 'error',
          layer: 'semantic',
          checkKind: 'deterministic_blocking',
          file,
          jsonPath: `${jsonPath}.voiceover`,
          elementKey: sceneKey,
          message: `Stage direction found inside spoken narration of "${sceneKey}".`,
          actual: spoken.slice(0, 72),
          suggestedFix: 'Move staging instructions to scene.visualDirection.',
          affectedDependencies: [sceneKey],
        }),
      );
    }

    // SIGN_CONTRADICTION on charts
    const chartPts = scene.chart?.points || (Array.isArray(bag.points) ? bag.points : []);
    for (const pt of chartPts) {
      const val = Number(pt?.value);
      const note = String(pt?.note || '').trim();
      if (Number.isFinite(val) && val > 0 && /^-\d/.test(note)) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_SEMANTIC_SIGN_CONTRADICTION',
            severity: 'error',
            layer: 'semantic',
            checkKind: 'formal_invariant',
            file,
            jsonPath: `${jsonPath}.content.points`,
            elementKey: sceneKey,
            message: `Chart point "${pt.label}" has positive value ${val} contradicting negative note "${note}".`,
            actual: val,
            expected: -Math.abs(val),
            suggestedFix: `Set value to ${-Math.abs(val)}.`,
            affectedDependencies: [sceneKey],
          }),
        );
      }
    }

    // Anchor cycles in composition
    for (const cycleId of detectAnchorCycles(scene)) {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_SEMANTIC_ANCHOR_CYCLE',
          severity: 'error',
          layer: 'semantic',
          checkKind: 'formal_invariant',
          file,
          jsonPath: `${jsonPath}.composition.elements`,
          elementKey: cycleId,
          message: `Circular anchor dependency involving element "${cycleId}" in scene "${sceneKey}".`,
          suggestedFix: 'Break the anchor.target cycle so layout resolution forms a DAG.',
          affectedDependencies: [sceneKey, cycleId],
        }),
      );
    }

    // Hardcoded hex warning when tokensRef is active
    if (spec.tokensRef || opts.tokens) {
      const hexMatches = JSON.stringify({ content: scene.content }).match(HEX_RE);
      if (hexMatches?.length) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_SEMANTIC_HARDCODED_HEX',
            severity: 'warn',
            layer: 'semantic',
            checkKind: 'heuristic_quality',
            file,
            jsonPath: `${jsonPath}.content`,
            elementKey: sceneKey,
            message: `Hardcoded hex color "${hexMatches[0]}" found while tokensRef is active.`,
            actual: hexMatches[0],
            expected: 'semantic token role (accent | secondary | ink | inkMuted | warning | success | danger)',
            suggestedFix: 'Replace hex color with a semantic "tone" role from tokens.mde.json.',
            affectedDependencies: [sceneKey],
          }),
        );
      }
    }

    // 3.3 Empty dialogue turn check in audioTrack mode
    const dialogueTurns = Array.isArray(bag.dialogue) ? bag.dialogue : scene.dialogue || [];
    dialogueTurns.forEach((turn: any, ti: number) => {
      if (typeof turn?.text === 'string' && turn.text.trim() === '') {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_AUDIO_EMPTY_DIALOGUE_TURN',
            severity: 'error',
            layer: 'temporal',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: `${jsonPath}.content.dialogue[${ti}].text`,
            elementKey: `${sceneKey}.dialogue.${ti}`,
            message: `Empty dialogue turn text in scene "${sceneKey}" (cannot drive lip-sync or speech).`,
            actual: '',
            suggestedFix: `Remove the empty dialogue turn and trigger pose "${turn.pose || 'point'}" via a cue targeting "character:${turn.speaker}".`,
            affectedDependencies: [sceneKey],
          }),
        );
      }
      if (turn?.speaker && Object.keys(declaredChars).length > 0 && !declaredChars[turn.speaker]) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_SEMANTIC_UNKNOWN_CHARACTER_REF',
            severity: 'error',
            layer: 'semantic',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: `${jsonPath}.content.dialogue[${ti}].speaker`,
            elementKey: sceneKey,
            message: `Unknown speaker "${turn.speaker}" in scene "${sceneKey}".`,
            actual: turn.speaker,
            expected: Object.keys(declaredChars),
            suggestedFix: `Declare "${turn.speaker}" under root "characters" or use an existing key.`,
            affectedDependencies: [sceneKey],
          }),
        );
      }
    });

    // 3.2 & 3.3 Cue target existence, Target<->Action compatibility, bounds, and reveal FSM
    const cues = scene.cues || [];
    const slotState = new Map<string, 'hidden' | 'visible'>();
    const cueTimes: number[] = [];

    cues.forEach((cue, ci) => {
      const cueKey = cue.key || `cue.${sceneKey}.${ci}`;
      const cuePath = `${jsonPath}.cues[${ci}]`;
      const atSec = Number(cue.atSec ?? 0);
      cueTimes.push(atSec);

      // Bounds check
      if (!Number.isFinite(atSec) || atSec < 0 || atSec > dur) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_TEMPORAL_CUE_OUT_OF_BOUNDS',
            severity: 'error',
            layer: 'temporal',
            checkKind: 'formal_invariant',
            file,
            jsonPath: `${cuePath}.atSec`,
            elementKey: cueKey,
            message: `Cue "${cueKey}" atSec=${atSec}s is outside scene bounds [0, ${dur}s].`,
            actual: atSec,
            expected: [0, dur],
            suggestedFix: `Clamp atSec within [0, ${Math.max(0, dur - 0.5).toFixed(2)}].`,
            affectedDependencies: [sceneKey],
          }),
        );
      }

      const target = cue.target || cue.targetKey;
      if (!target) {
        if (strictV7 || spec.direction?.strictSync) {
          diagnostics.push(
            createDiagnostic({
              code: 'MDE_SEMANTIC_MISSING_CUE_TARGET',
              severity: 'error',
              layer: 'semantic',
              checkKind: 'deterministic_blocking',
              file,
              jsonPath: `${cuePath}.target`,
              elementKey: cueKey,
              message: `Cue "${cueKey}" in scene "${sceneKey}" has no target slot.`,
              expected: resolveSceneSlot(scene, '').validSlotIds,
              suggestedFix: 'Bind every cue to a real targetable slot in the scene.',
              affectedDependencies: [sceneKey],
            }),
          );
        }
        return;
      }

      const { slot, validSlotIds } = resolveSceneSlot(scene, target);
      if (!slot) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_SEMANTIC_UNKNOWN_CUE_TARGET',
            severity: 'error',
            layer: 'semantic',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: `${cuePath}.target`,
            elementKey: cueKey,
            message: `Cue target "${target}" does not exist in scene "${sceneKey}" (layout: "${scene.layout || 'default'}").`,
            actual: target,
            expected: validSlotIds,
            suggestedFix: `Target one of the valid slots for this scene: ${validSlotIds.join(', ')}.`,
            affectedDependencies: [sceneKey],
          }),
        );
        return;
      }

      // TargetKind <-> Action compatibility
      const effAction = (cue.action || (cue.trigger ? 'trigger' : cue.attitude ? 'attitude' : 'reveal')) as CueActionName;
      const allowedActions = SUPPORTED_ACTIONS_BY_SLOT_KIND[slot.kind];
      if (
        !allowedActions.has(effAction) ||
        ((cue.trigger || cue.attitude) && slot.kind !== 'character')
      ) {
        const charSlots = validSlotIds.filter((s) => s.startsWith('character:'));
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_SEMANTIC_INCOMPATIBLE_CUE_ACTION',
            severity: 'error',
            layer: 'semantic',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: `${cuePath}.action`,
            elementKey: cueKey,
            message: `Action "${effAction}" is incompatible with target "${target}" (slot kind: "${slot.kind}").`,
            actual: { target, slotKind: slot.kind, action: effAction },
            expected: charSlots.length > 0 ? charSlots : [...allowedActions],
            suggestedFix:
              effAction === 'trigger' || effAction === 'attitude'
                ? `Target a character slot (${charSlots.join(', ') || 'character:<ref>'}) for "${effAction}".`
                : `Use one of the supported actions for "${slot.kind}": ${[...allowedActions].join(', ')}.`,
            affectedDependencies: [sceneKey],
          }),
        );
      }

      // Reveal FSM check (blocks redundant reveal on an already visible slot)
      if (effAction === 'reveal') {
        if (slotState.get(slot.slotId) === 'visible') {
          diagnostics.push(
            createDiagnostic({
              code: 'MDE_TEMPORAL_REDUNDANT_REVEAL',
              severity: 'error',
              layer: 'temporal',
              checkKind: 'formal_invariant',
              file,
              jsonPath: `${cuePath}.action`,
              elementKey: cueKey,
              message: `Redundant "reveal" on slot "${slot.slotId}" at ${atSec}s — slot is already visible.`,
              actual: 'reveal',
              expected: ['focus', 'highlight', 'zoom', 'hide'],
              suggestedFix: `Replace with "focus" or "highlight", or emit a "hide" cue before revealing again.`,
              affectedDependencies: [sceneKey],
            }),
          );
        }
        slotState.set(slot.slotId, 'visible');
      } else if (effAction === 'hide') {
        slotState.set(slot.slotId, 'hidden');
      }
    });

    // 3.3 Scene max duration & mechanical arithmetic cue spacing
    if (manifest && dur > manifest.durationBounds.max) {
      const hardOver = dur > manifest.durationBounds.max * 1.35;
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_TEMPORAL_SCENE_EXCEEDS_MAX_DURATION',
          severity: hardOver ? 'error' : 'warn',
          layer: 'temporal',
          checkKind: hardOver ? 'deterministic_blocking' : 'heuristic_quality',
          file,
          jsonPath: `${jsonPath}.durationSec`,
          elementKey: sceneKey,
          message: `Scene "${sceneKey}" (${scene.layout}) lasts ${dur}s, exceeding max bound ${manifest.durationBounds.max}s.`,
          actual: dur,
          expected: [manifest.durationBounds.min, manifest.durationBounds.max],
          suggestedFix: `Split "${sceneKey}" into shorter visual beats (ideal ~${manifest.durationBounds.ideal}s).`,
          affectedDependencies: [sceneKey],
        }),
      );
    }

    // Mechanical arithmetic spacing detector
    if (cueTimes.length >= 4) {
      const sorted = [...cueTimes].sort((a, b) => a - b);
      const gaps: number[] = [];
      for (let i = 1; i < sorted.length; i++) gaps.push(sorted[i] - sorted[i - 1]);
      const std = calcStdDev(gaps);
      const hasWordAnchor = cues.some((c) => Boolean(c.atWord));
      const hasPeakRef = cues.some((c) => c.audioPeakRef !== undefined);
      if (std < 0.04 && !hasWordAnchor && !hasPeakRef) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_TEMPORAL_MECHANICAL_CUE_SPACING',
            severity: 'warn',
            layer: 'temporal',
            checkKind: 'heuristic_quality',
            file,
            jsonPath: `${jsonPath}.cues`,
            elementKey: sceneKey,
            message: `Cues in "${sceneKey}" are spaced by a uniform arithmetic step (stddev=${std.toFixed(3)}s) with no audio anchor.`,
            actual: gaps.map((g) => Number(g.toFixed(2))),
            suggestedFix: 'Anchor cue atSec timestamps to real audio-blueprint.json energyPeaks or atWord boundaries.',
            affectedDependencies: [sceneKey],
          }),
        );
      }
    }

    // Vision paceSec compliance
    const visionAct = actByScene.get(sceneKey) || (scene.id ? actByScene.get(scene.id) : undefined);
    if (visionAct?.paceSec?.length === 2) {
      const [pMin, pMax] = visionAct.paceSec;
      if (dur > pMax * 1.15) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_TEMPORAL_VISION_PACE_DRIFT',
            severity: 'warn',
            layer: 'temporal',
            checkKind: 'heuristic_quality',
            file,
            jsonPath: `${jsonPath}.durationSec`,
            elementKey: sceneKey,
            message: `Scene "${sceneKey}" (${dur}s) exceeds vision act "${visionAct.title}" paceSec max (${pMax}s).`,
            actual: dur,
            expected: [pMin, pMax],
            suggestedFix: `Split or trim scene within [${pMin}, ${pMax}]s.`,
            affectedDependencies: [sceneKey],
          }),
        );
      }
    }

    // Transition duration compatibility
    if (scene.transition && scene.transition.type !== 'cut') {
      const trDur = Number(scene.transition.duration ?? 0.36);
      if (trDur >= dur * 0.48) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_TEMPORAL_INVALID_TRANSITION_DURATION',
            severity: 'error',
            layer: 'temporal',
            checkKind: 'formal_invariant',
            file,
            jsonPath: `${jsonPath}.transition.duration`,
            elementKey: sceneKey,
            message: `Transition duration (${trDur}s) is too long for scene "${sceneKey}" (${dur}s).`,
            actual: trDur,
            expected: `< ${(dur * 0.48).toFixed(2)}s`,
            suggestedFix: 'Reduce transition.duration below 0.5s or lengthen the scene.',
            affectedDependencies: [sceneKey],
          }),
        );
      }
    }

    // 3.4 Geometry & WCAG contrast
    const resolvedTok = buildResolvedTokens(basePalette, scene.mood || spec.direction?.theme);
    const effInk = isDarkSurface(resolvedTok.canvas) ? resolvedTok.inkOnDark : resolvedTok.ink;
    const ratio = contrastRatio(effInk, resolvedTok.canvas);
    if (ratio < 4.5) {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_GEOMETRY_CONTRAST_FAIL',
          severity: 'error',
          layer: 'geometry',
          checkKind: 'deterministic_blocking',
          file,
          jsonPath: jsonPath,
          elementKey: sceneKey,
          message: `WCAG contrast failure (${ratio}:1 < 4.5:1) between ${effInk} and ${resolvedTok.canvas}.`,
          actual: ratio,
          expected: '>= 4.5',
          suggestedFix: 'Adjust tokens.mde.json colors to reach >= 4.5:1 contrast ratio.',
          affectedDependencies: [sceneKey],
        }),
      );
    }

    if (scene.composition?.elements?.length) {
      const compW = scene.composition.width ?? canvasW;
      const compH = scene.composition.height ?? canvasH;
      for (let ei = 0; ei < scene.composition.elements.length; ei++) {
        const el = scene.composition.elements[ei];
        const x = el.transform?.x ?? 0;
        const y = el.transform?.y ?? 0;
        const w = typeof el.transform?.width === 'number' ? el.transform.width : 0;
        const h = typeof el.transform?.height === 'number' ? el.transform.height : 0;
        if (w < 0 || h < 0 || (el.transform?.scale !== undefined && el.transform.scale <= 0)) {
          diagnostics.push(
            createDiagnostic({
              code: 'MDE_GEOMETRY_INVALID_DIMENSION',
              severity: 'error',
              layer: 'geometry',
              checkKind: 'deterministic_blocking',
              file,
              jsonPath: `${jsonPath}.composition.elements[${ei}].transform`,
              elementKey: (el as any).key || el.id,
              message: `Element "${el.id}" has negative dimension or non-positive scale.`,
              suggestedFix: 'Set positive width, height, and scale.',
              affectedDependencies: [sceneKey, el.id],
            }),
          );
        } else if (x < 0 || y < 0 || x > compW || y > compH || (w > 0 && x + w > compW + 4) || (h > 0 && y + h > compH + 4)) {
          diagnostics.push(
            createDiagnostic({
              code: 'MDE_GEOMETRY_OUT_OF_BOUNDS',
              severity: 'warn',
              layer: 'geometry',
              checkKind: 'cost_estimate',
              file,
              jsonPath: `${jsonPath}.composition.elements[${ei}].transform`,
              elementKey: (el as any).key || el.id,
              message: `Element "${el.id}" (${x},${y} ${w}x${h}) exceeds canvas bounds ${compW}x${compH}.`,
              suggestedFix: `Fit "${el.id}" within [0..${compW}] x [0..${compH}].`,
              affectedDependencies: [sceneKey, el.id],
            }),
          );
        }
      }
    }

    // 3.6 Scene-level explicit backend check
    if (scene.backend) {
      const capToCheck: BackendCapabilityName =
        scene.layout === 'character-stage'
          ? 'characterTriggers'
          : scene.layout === 'spatial-3d'
            ? 'spatial3d'
            : 'deterministicSeek';
      const capRes = checkBackendCapability(scene.backend, capToCheck, {
        baseDir: opts.baseDir,
        repoRoot: opts.repoRoot,
      });
      if (!capRes.supported) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_BACKEND_UNSUPPORTED_CAPABILITY',
            severity: 'error',
            layer: 'capability',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: `${jsonPath}.backend`,
            elementKey: sceneKey,
            message: `Requested backend "${scene.backend}" cannot execute scene "${sceneKey}": ${capRes.reason}`,
            actual: scene.backend,
            expected: manifest?.compatibleBackends || ['html-tailwind-gsap'],
            suggestedFix: `Use a compatible backend (${(manifest?.compatibleBackends || ['html-tailwind-gsap']).join(', ')}).`,
            affectedDependencies: [sceneKey],
          }),
        );
      }
    }

    // Declarative Contracts (scene + project + vision)
    const rules: ContractRuleSpec[] = [
      ...((spec.contracts || []) as unknown as ContractRuleSpec[]),
      ...(((opts.vision as any)?.contracts || []) as ContractRuleSpec[]),
      ...((scene.contracts || []) as unknown as ContractRuleSpec[]),
    ];
    if (rules.length > 0) {
      diagnostics.push(
        ...evaluateContracts(rules, scene, {
          file,
          jsonPath,
          elementKey: sceneKey,
          affectedDependencies: [sceneKey],
        }),
      );
    }
  }

  // Orphan imports
  for (const grp of ['assets', 'web', 'data'] as const) {
    for (const k of Object.keys(spec.imports?.[grp] || {})) {
      const ref = `${grp}.${k}`;
      if (!usedImports.has(ref)) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_SEMANTIC_ORPHAN_IMPORT',
            severity: 'error',
            layer: 'semantic',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: `$.imports.${grp}.${k}`,
            elementKey: ref,
            message: `Declared import "${ref}" is never referenced by any scene.`,
            actual: ref,
            suggestedFix: `Use "${ref}" in a scene or remove it from imports.${grp}.`,
            affectedDependencies: [],
          }),
        );
      }
    }
  }

  // MDE v7.1 Strict Motion Rules (opt-in via direction.strictMotionRules)
  const smr = (spec.direction as any)?.strictMotionRules as
    | {
        maxStaticHoldSec?: number;
        forbidLinearEasing?: boolean;
        maxLayoutReuse?: number;
        forbidUnmotivatedCuts?: boolean;
        forbidStiffSvgCharacters?: boolean;
      }
    | undefined;
  if (smr) {
    const maxHold = Number(smr.maxStaticHoldSec ?? 3.0);
    const maxReuse = Number(smr.maxLayoutReuse ?? 2);
    const layoutCounts = new Map<string, number>();

    for (const f of flat) {
      const sc = f.scene as any;
      const scKey = sc.key || sc.id || `scene_${f.flatIndex}`;
      const dur = Number(sc.durationSec ?? sc.minDuration ?? 4);
      const layoutId = String(sc.layout || 'hero');

      // Template recycling check (for spatial-world, count zone kinds)
      if (layoutId === 'spatial-world' && Array.isArray(sc.content?.zones)) {
        for (const z of sc.content.zones) {
          const zk = `spatial-zone:${z.kind || 'generic'}`;
          layoutCounts.set(zk, (layoutCounts.get(zk) || 0) + 1);
        }
      } else {
        layoutCounts.set(layoutId, (layoutCounts.get(layoutId) || 0) + 1);
      }

      // Dead hold > maxStaticHoldSec
      const evTimes: number[] = [0, dur];
      for (const c of sc.cues || sc.beats || []) {
        if (typeof c?.atSec === 'number') evTimes.push(c.atSec);
      }
      for (const bag of [sc.content, sc.archetypeData]) {
        if (!bag || typeof bag !== 'object') continue;
        for (const w of bag.cameraWaypoints || []) if (typeof w?.atSec === 'number') evTimes.push(w.atSec);
        for (const co of bag.callouts || []) if (typeof co?.enterSec === 'number') evTimes.push(co.enterSec);
        for (const pl of bag.plates || []) if (typeof pl?.enterSec === 'number') evTimes.push(pl.enterSec);
        for (const m of bag.meshes || []) if (typeof m?.enterSec === 'number') evTimes.push(m.enterSec);
        for (const sw of bag.shockwaves || []) if (typeof sw?.atSec === 'number') evTimes.push(sw.atSec);
      }
      evTimes.sort((a, b) => a - b);
      for (let i = 0; i < evTimes.length - 1; i++) {
        const gap = evTimes[i + 1] - evTimes[i];
        if (gap > maxHold + 0.05) {
          diagnostics.push(
            createDiagnostic({
              code: 'MDE_MOTION_DEAD_HOLD_EXCEEDED',
              severity: 'error',
              layer: 'temporal',
              checkKind: 'deterministic_blocking',
              file,
              jsonPath: `${f.jsonPath}.cues`,
              elementKey: scKey,
              message: `Static hold of ${gap.toFixed(2)}s between ${evTimes[i].toFixed(2)}s and ${evTimes[i + 1].toFixed(2)}s exceeds strictMotionRules.maxStaticHoldSec (${maxHold.toFixed(2)}s).`,
              actual: Number(gap.toFixed(2)),
              expected: `<= ${maxHold.toFixed(2)}`,
              suggestedFix: 'Add synchronized micro-beats, camera waypoints, callouts, or shockwaves so visual motion updates at least every 3 seconds.',
              affectedDependencies: [scKey],
            }),
          );
          break;
        }
      }

      // Linear easing prohibition
      if (smr.forbidLinearEasing) {
        const checkEase = (easeVal: unknown, pathSuffix: string) => {
          const e = String(easeVal || '').toLowerCase();
          if (e === 'linear' || e === 'none') {
            diagnostics.push(
              createDiagnostic({
                code: 'MDE_MOTION_LINEAR_FORBIDDEN',
                severity: 'error',
                layer: 'temporal',
                checkKind: 'deterministic_blocking',
                file,
                jsonPath: `${f.jsonPath}.${pathSuffix}`,
                elementKey: scKey,
                message: `Linear easing "${easeVal}" is forbidden by strictMotionRules.forbidLinearEasing.`,
                actual: String(easeVal),
                expected: ['quintSnap', 'springCrisp', 'springHeavy', 'anticipateLaunch', 'glide'],
                suggestedFix: 'Replace linear easing with an asymmetric physics curve (quintSnap, springCrisp, springHeavy, or anticipateLaunch).',
                affectedDependencies: [scKey],
              }),
            );
          }
        };
        for (const c of sc.cues || []) if (c?.easing) checkEase(c.easing, 'cues');
        for (const w of sc.content?.cameraWaypoints || []) if (w?.easing) checkEase(w.easing, 'content.cameraWaypoints');
        for (const m of sc.content?.meshes || []) if (m?.easing) checkEase(m.easing, 'content.meshes');
      }

      // Stiff editorial-svg character ban
      if (smr.forbidStiffSvgCharacters && layoutId === 'character-stage') {
        const charRef = String(sc.content?.characterRef || sc.characterRef || '');
        const charSpec = spec.characters?.[charRef];
        const hasRealRive =
          (charSpec?.renderer === 'rive' || charSpec?.renderer === 'rive-wasm') && Boolean(charSpec?.riveSrc);
        if (!hasRealRive) {
          diagnostics.push(
            createDiagnostic({
              code: 'MDE_MOTION_STIFF_SVG_CHARACTER_BANNED',
              severity: 'error',
              layer: 'capability',
              checkKind: 'deterministic_blocking',
              file,
              jsonPath: f.jsonPath,
              elementKey: scKey,
              message: `Stiff editorial-svg character-stage ("${charRef || 'default'}") is banned by strictMotionRules.forbidStiffSvgCharacters.`,
              actual: charSpec?.renderer || 'editorial-svg',
              expected: 'spatial-world OR verified .riv actor',
              suggestedFix: 'Replace character-stage with kinetic dataviz, 3D archive plates, or a real verified .riv Rive actor.',
              affectedDependencies: [scKey],
            }),
          );
        }
      }
    }

    for (const [k, cnt] of layoutCounts.entries()) {
      if (cnt > maxReuse) {
        diagnostics.push(
          createDiagnostic({
            code: 'MDE_MOTION_TEMPLATE_RECYCLED',
            severity: 'error',
            layer: 'semantic',
            checkKind: 'deterministic_blocking',
            file,
            jsonPath: '$.chapters',
            elementKey: k,
            message: `Layout/zone "${k}" is used ${cnt} times (exceeds strictMotionRules.maxLayoutReuse = ${maxReuse}).`,
            actual: cnt,
            expected: `<= ${maxReuse}`,
            suggestedFix: 'Vary visual staging and spatial zone kinds so no template repeats more than twice.',
            affectedDependencies: [],
          }),
        );
      }
    }
  }

  // Dirty legacy broadcast clip check (always active when assets point to purged clips/ or clips-v2/)
  for (const [k, asset] of Object.entries(spec.imports?.assets || {})) {
    const srcNorm = String(asset.src || '').replace(/\\/g, '/').toLowerCase();
    if (/assets\/clips(-v2)?\//.test(srcNorm) || (asset as any).has_watermark === true || (asset as any).shot_type === 'talking_head') {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_RESOURCE_DIRTY_BROADCAST_CLIP',
          severity: 'error',
          layer: 'resource',
          checkKind: 'deterministic_blocking',
          file,
          jsonPath: `$.imports.assets.${k}`,
          elementKey: `assets.${k}`,
          message: `Asset "assets.${k}" references a purged/unverified broadcast clip ("${asset.src}").`,
          actual: asset.src,
          suggestedFix: 'Resolve clean, watermark-free high-resolution media with search_stock_media, then download_media.',
          affectedDependencies: [],
        }),
      );
    }
  }

  // Optional aqui-studio stylePreset / textOverlays validation (100% opt-in)
  for (const f of flat) {
    const sc = f.scene as unknown as Record<string, unknown>;
    const scKey = String(f.scene.key || f.scene.id || `scene_${f.flatIndex}`);
    if (typeof sc.stylePreset === 'string' && sc.stylePreset && !getAquiStylePreset(sc.stylePreset)) {
      diagnostics.push(
        createDiagnostic({
          code: 'MDE_SYNTAX_UNKNOWN_STYLE_PRESET',
          severity: 'warn',
          layer: 'syntax',
          checkKind: 'heuristic_quality',
          file,
          jsonPath: `${f.jsonPath}.stylePreset`,
          elementKey: scKey,
          message: `Unknown stylePreset "${sc.stylePreset}" in scene "${scKey}".`,
          actual: sc.stylePreset,
          expected: ['mots_cles', 'editorial', 'podcast', 'annonce', 'cinetique', 'karaoke'],
          suggestedFix: 'Choose a valid built-in style preset ID.',
          affectedDependencies: [scKey],
        }),
      );
    }
    if (Array.isArray(sc.textOverlays)) {
      sc.textOverlays.forEach((ov, oi) => {
        const t = ov && typeof ov === 'object' ? (ov as Record<string, unknown>).type : undefined;
        if (typeof t !== 'string' || !AQUI_OVERLAY_TYPES.has(t)) {
          diagnostics.push(
            createDiagnostic({
              code: 'MDE_SYNTAX_INVALID_TEXT_OVERLAY',
              severity: 'error',
              layer: 'syntax',
              checkKind: 'deterministic_blocking',
              file,
              jsonPath: `${f.jsonPath}.textOverlays[${oi}].type`,
              elementKey: scKey,
              message: `Invalid textOverlay type "${String(t)}" in scene "${scKey}".`,
              actual: String(t),
              expected: [...AQUI_OVERLAY_TYPES],
              suggestedFix: 'Use a supported TextOverlaySpec type.',
              affectedDependencies: [scKey],
            }),
          );
        }
      });
    }
  }

  return buildValidationReport(diagnostics, {
    schemaVersion: spec.schemaVersion || (strictV7 ? '7.0.0' : '6.0.0'),
    sceneCount: flat.length,
    totalDurationSec,
  });
}
