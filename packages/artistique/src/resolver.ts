import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { autoDirectMdeSpec } from './autopilot.ts';
import { resolveExternalTokensAndVision } from './contracts.ts';
import { hydrateV6ToRuntime } from './mde-v6.ts';
import { flattenProjectScenes } from './migrator.ts';
import { loadScenePage } from './scene-page.ts';
import { pageOfUses, placeUses, usesOf } from './scene-use.ts';
import type { ArtistiqueChartSpec, ArtistiqueVideoSpec, MdeProjectSpec } from './types.ts';

export interface ResolvedMdeContext {
  spec: ArtistiqueVideoSpec;
  resolvedAssets: Record<string, string>;
  resolvedWeb: Record<string, { url: string; path: string; fullPage: boolean }>;
  resolvedData: Record<string, unknown>;
  resolvedAudio: Record<string, string>;
}

function safeResolveLocal(baseDir: string, relOrAbs: string, repoRoot?: string): string {
  const full = path.isAbsolute(relOrAbs) ? path.normalize(relOrAbs) : path.resolve(baseDir, relOrAbs);
  if (relOrAbs.includes('..') && !path.isAbsolute(relOrAbs)) {
    const allowedRoots = [path.resolve(baseDir)];
    if (repoRoot) allowedRoots.push(path.resolve(repoRoot));
    const isInside = allowedRoots.some((root) => {
      const rel = path.relative(root, full);
      return !rel.startsWith('..') && !path.isAbsolute(rel);
    });
    if (!isInside) {
      throw new Error(`Unsafe relative path blocked by DI resolver: ${relOrAbs}`);
    }
  }
  return full;
}

/**
 * Static, sandboxed Dependency Injection resolver for `.mde.json` (zero eval()).
 * Resolves `imports.assets`, `imports.web` (via Playwright capture-web.mjs), `imports.data`, and `imports.audio`,
 * then binds `$ref` / `mediaRef` / `chartRef` into each scene.
 */
export function resolveMdeProject(
  rawSpec: MdeProjectSpec,
  opts: {
    baseDir: string;
    repoRoot?: string;
    skipWebCapture?: boolean;
  },
): ResolvedMdeContext {
  const { spec: hydratedSpec } = resolveExternalTokensAndVision(rawSpec, opts.baseDir);
  if (Array.isArray(hydratedSpec.chapters) && hydratedSpec.chapters.length > 0 && (!hydratedSpec.scenes || hydratedSpec.scenes.length === 0)) {
    hydratedSpec.scenes = flattenProjectScenes(hydratedSpec).map((f) => f.scene);
  }
  let spec: ArtistiqueVideoSpec = hydrateV6ToRuntime(hydratedSpec);
  if (spec.direction?.autoDirector === true) {
    spec = autoDirectMdeSpec(spec).spec;
  }
  const resolvedAssets: Record<string, string> = {};
  const resolvedWeb: Record<string, { url: string; path: string; fullPage: boolean }> = {};
  const resolvedData: Record<string, unknown> = {};
  const resolvedAudio: Record<string, string> = {};

  const imports = spec.imports || {};

  // 1. Resolve local assets
  for (const [key, item] of Object.entries(imports.assets || {})) {
    resolvedAssets[key] = safeResolveLocal(opts.baseDir, item.src, opts.repoRoot);
  }

  // 2. Resolve audio tracks
  for (const [key, src] of Object.entries(imports.audio || {})) {
    resolvedAudio[key] = safeResolveLocal(opts.baseDir, src, opts.repoRoot);
  }

  // 3. Resolve JSON data imports
  for (const [key, src] of Object.entries(imports.data || {})) {
    const filePath = safeResolveLocal(opts.baseDir, src, opts.repoRoot);
    if (fs.existsSync(filePath)) {
      resolvedData[key] = JSON.parse(fs.readFileSync(filePath, 'utf8'));
    }
  }

  // 4. Resolve live web captures via Playwright-Core (capture-web.mjs)
  const captureScript = path.join(opts.repoRoot || process.cwd(), 'scripts', 'capture-web.mjs');
  for (const [key, webCfg] of Object.entries(imports.web || {})) {
    if (opts.skipWebCapture || !fs.existsSync(captureScript)) {
      resolvedWeb[key] = { url: webCfg.url, path: '', fullPage: Boolean(webCfg.fullPage) };
      continue;
    }
    const args = [
      captureScript,
      '--url',
      webCfg.url,
      '--width',
      String(webCfg.width || 1440),
      '--height',
      String(webCfg.height || 900),
      '--color-scheme',
      webCfg.colorScheme || 'light',
    ];
    if (webCfg.fullPage) args.push('--full-page');
    if (webCfg.actions?.length) args.push('--actions', JSON.stringify(webCfg.actions));

    const res = spawnSync(process.execPath, args, { encoding: 'utf8', timeout: 60_000 });
    if (res.status === 0 && res.stdout.trim()) {
      const parsed = JSON.parse(res.stdout.trim().split(/\r?\n/).pop() || '{}');
      resolvedWeb[key] = {
        url: webCfg.url,
        path: parsed.path || '',
        fullPage: Boolean(webCfg.fullPage),
      };
    } else {
      // An empty browser frame in the film would hide the failure.
      const why = (res.stderr || res.error?.message || '').trim().split(/\r?\n/).pop() || 'no answer';
      throw new Error(`Web capture "${key}" failed for ${webCfg.url}: ${why}`);
    }
  }

  // 5. Bind DI references into scenes
  const resolveRef = (ref?: string): string | undefined => {
    if (!ref) return undefined;
    if (ref.startsWith('assets.')) return resolvedAssets[ref.slice(7)];
    if (ref.startsWith('web.')) return resolvedWeb[ref.slice(4)]?.path;
    if (ref.startsWith('audio.')) return resolvedAudio[ref.slice(6)];
    return undefined;
  };

  let startSec = 0;
  placeUses(spec.scenes);
  for (const scene of spec.scenes) {
    if ((scene.customHtmlRef || usesOf(scene)) && !scene.customHtml) {
      scene.customHtml = loadScenePage(scene.customHtmlRef ? safeResolveLocal(opts.baseDir, scene.customHtmlRef, opts.repoRoot) : { page: pageOfUses(scene, imports, opts.baseDir) }, {
        data: resolvedData,
        assets: resolvedAssets,
        startSec,
        durationSec: scene.durationSec,
        bpm: spec.direction?.bpm,
        root: opts.baseDir,
      });
    }
    startSec += Number(scene.durationSec ?? 0);
    if (scene.mediaRef && !scene.imagePath) {
      const p = resolveRef(scene.mediaRef);
      if (p) scene.imagePath = p;
      if (scene.mediaRef.startsWith('web.')) {
        const w = resolvedWeb[scene.mediaRef.slice(4)];
        if (w) {
          if (!scene.browserUrl) scene.browserUrl = w.url;
          if (scene.browserScroll === undefined) scene.browserScroll = w.fullPage;
        }
      }
    }
    if (scene.chartRef && !scene.chart && scene.chartRef.startsWith('data.')) {
      const dataObj = resolvedData[scene.chartRef.slice(5)];
      if (dataObj && typeof dataObj === 'object') {
        scene.chart = dataObj as ArtistiqueChartSpec;
      }
    }
    if (scene.collage?.length) {
      for (const item of scene.collage) {
        if (item.mediaRef && !item.imagePath) {
          const p = resolveRef(item.mediaRef);
          if (p) item.imagePath = p;
        }
      }
    }
    if (scene.background && typeof scene.background === 'object') {
      if (scene.background.type === 'sequence') {
        for (const item of scene.background.items) {
          if (item.mediaRef && !item.src) {
            const p = resolveRef(item.mediaRef);
            if (p) item.src = p;
          }
        }
      } else if (scene.background.mediaRef && !scene.background.src) {
        const p = resolveRef(scene.background.mediaRef);
        if (p) scene.background.src = p;
      }
    }
    if (scene.clipAudio?.mediaRef && !scene.clipAudio.src) {
      const p = resolveRef(scene.clipAudio.mediaRef);
      if (p) scene.clipAudio.src = p;
    } else if (scene.clipAudio?.src && !path.isAbsolute(scene.clipAudio.src)) {
      scene.clipAudio.src = safeResolveLocal(opts.baseDir, scene.clipAudio.src, opts.repoRoot);
    }
    if (
      (scene.narrationMode === 'clip-audio' || scene.clipAudio?.keepAudio) &&
      !scene.clipAudio?.src &&
      scene.background &&
      typeof scene.background === 'object' &&
      scene.background.type === 'video' &&
      scene.background.src
    ) {
      scene.clipAudio = {
        ...(scene.clipAudio || {}),
        src: scene.background.src,
        trimStart: scene.clipAudio?.trimStart ?? scene.background.trimStart ?? 0,
      };
    }
    for (const bag of [scene.archetypeData, scene.content]) {
      if (bag && typeof bag === 'object' && typeof bag.mediaRef === 'string' && !bag.videoSrc) {
        const resolved = resolveRef(bag.mediaRef);
        if (resolved) bag.videoSrc = resolved;
      }
      if (bag && typeof bag === 'object' && Array.isArray(bag.plates)) {
        for (const pl of bag.plates) {
          if (pl && typeof pl === 'object' && typeof pl.mediaRef === 'string' && !pl.src) {
            const resolved = resolveRef(pl.mediaRef);
            if (resolved) pl.src = resolved;
          }
        }
      }
    }
  }

  // Normalize top-level direction fallbacks
  if (spec.direction) {
    if (spec.direction.soundbeds?.length) {
      for (const sb of spec.direction.soundbeds) {
        if (sb.ref && !sb.src) {
          const p = resolveRef(sb.ref);
          if (p) sb.src = p;
        } else if (sb.src && !path.isAbsolute(sb.src)) {
          sb.src = safeResolveLocal(opts.baseDir, sb.src, opts.repoRoot);
        }
      }
    }
    if (spec.direction.soundtrack) {
      if (spec.direction.audioTrack) throw new Error('direction: give either soundtrack (music kept as it is) or audioTrack (the voice), not both');
      spec.direction.audioTrack = spec.direction.soundtrack;
      spec.direction.voiceSource = 'audioTrack';
      spec.direction.syncMode = 'audioTrack';
    }
    if (spec.direction.audioTrack) {
      const refResolved = resolveRef(spec.direction.audioTrack);
      if (refResolved) {
        spec.direction.audioTrack = refResolved;
      } else if (!path.isAbsolute(spec.direction.audioTrack)) {
        spec.direction.audioTrack = safeResolveLocal(opts.baseDir, spec.direction.audioTrack, opts.repoRoot);
      }
    }
    if (spec.audioBlueprintRef && !path.isAbsolute(spec.audioBlueprintRef)) {
      spec.audioBlueprintRef = safeResolveLocal(opts.baseDir, spec.audioBlueprintRef, opts.repoRoot);
    }
    if (!spec.format && spec.direction.format) spec.format = spec.direction.format;
    if (!spec.theme && spec.direction.theme) spec.theme = spec.direction.theme;
    if (!spec.fps && spec.direction.fps) spec.fps = spec.direction.fps;
    if (!spec.voice && spec.direction.voice) spec.voice = spec.direction.voice;
    if (!spec.voiceRate && spec.direction.voiceRate) spec.voiceRate = spec.direction.voiceRate;
    if (!spec.music && spec.direction.music) {
      const musicPath = spec.direction.music.ref
        ? resolveRef(spec.direction.music.ref)
        : spec.direction.music.path;
      spec.music = { path: musicPath, volume: spec.direction.music.volume };
    }
    // Written next to film.json, like every other file of the film.
    if (spec.music?.path && !path.isAbsolute(spec.music.path)) spec.music.path = safeResolveLocal(opts.baseDir, spec.music.path, opts.repoRoot);
  }

  return { spec, resolvedAssets, resolvedWeb, resolvedData, resolvedAudio };
}
