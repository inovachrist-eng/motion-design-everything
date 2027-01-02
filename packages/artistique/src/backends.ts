/**
 * MDE v7 Backend Capability Manifests (Part 3.6 & Part 4).
 * Every renderer backend explicitly declares what it supports so missing capabilities
 * never fail silently during render.
 */
import fs from 'node:fs';
import path from 'node:path';

export type BackendId =
  | 'html-tailwind-gsap'
  | 'editorial-svg'
  | 'canvas-2d-3d'
  | 'webgl-shader'
  | 'rive-wasm'
  | 'ffmpeg-muxer';

export type BackendCapabilityName =
  | 'deterministicSeek'
  | 'svgPaths'
  | 'characterTriggers'
  | 'characterAttitude'
  | 'lipSyncVisemes'
  | 'riveWasm'
  | 'directionalMotionBlur'
  | 'webglShaders'
  | 'videoOverlays'
  | 'transitionsXfade'
  | 'audioRmsStreaming'
  | 'parallax3Layer'
  | 'spatial3d';

export interface BackendCapabilityManifest {
  id: BackendId;
  version: string;
  deterministicFps: number[];
  capabilities: Record<BackendCapabilityName, boolean>;
  fallbackBackend?: BackendId;
  notes: string;
}

export const BACKEND_CAPABILITIES: Record<BackendId, BackendCapabilityManifest> = {
  'html-tailwind-gsap': {
    id: 'html-tailwind-gsap',
    version: '7.0.0',
    deterministicFps: [24, 25, 30, 60],
    capabilities: {
      deterministicSeek: true,
      svgPaths: true,
      characterTriggers: false,
      characterAttitude: false,
      lipSyncVisemes: false,
      riveWasm: false,
      directionalMotionBlur: true,
      webglShaders: true,
      videoOverlays: true,
      transitionsXfade: false,
      audioRmsStreaming: false,
      parallax3Layer: true,
      spatial3d: true,
    },
    notes: 'Primary headless Chromium DOM/CSS/GSAP/SVG scene compiler.',
  },
  'editorial-svg': {
    id: 'editorial-svg',
    version: '7.0.0',
    deterministicFps: [24, 25, 30, 60],
    capabilities: {
      deterministicSeek: true,
      svgPaths: true,
      characterTriggers: true,
      characterAttitude: true,
      lipSyncVisemes: true,
      riveWasm: false,
      directionalMotionBlur: false,
      webglShaders: false,
      videoOverlays: false,
      transitionsXfade: false,
      audioRmsStreaming: false,
      parallax3Layer: true,
      spatial3d: false,
    },
    notes: 'Native 2D IK articulated vector actor renderer with real attitude eyebrows and visemes.',
  },
  'canvas-2d-3d': {
    id: 'canvas-2d-3d',
    version: '7.0.0',
    deterministicFps: [24, 25, 30, 60],
    capabilities: {
      deterministicSeek: true,
      svgPaths: false,
      characterTriggers: false,
      characterAttitude: false,
      lipSyncVisemes: false,
      riveWasm: false,
      directionalMotionBlur: true,
      webglShaders: false,
      videoOverlays: false,
      transitionsXfade: false,
      audioRmsStreaming: false,
      parallax3Layer: false,
      spatial3d: true,
    },
    notes: 'Deterministic 3D orbital projection on HTML5 Canvas 2D with label collision solving.',
  },
  'webgl-shader': {
    id: 'webgl-shader',
    version: '7.0.0',
    deterministicFps: [24, 25, 30, 60],
    capabilities: {
      deterministicSeek: true,
      svgPaths: false,
      characterTriggers: false,
      characterAttitude: false,
      lipSyncVisemes: false,
      riveWasm: false,
      directionalMotionBlur: true,
      webglShaders: true,
      videoOverlays: false,
      transitionsXfade: false,
      audioRmsStreaming: false,
      parallax3Layer: false,
      spatial3d: false,
    },
    notes: 'Deterministic WebGL1 grain-gradient and mesh-gradient shader layer with explicit disposal.',
  },
  'rive-wasm': {
    id: 'rive-wasm',
    version: '0.1.0-experimental',
    deterministicFps: [24, 30],
    capabilities: {
      deterministicSeek: true,
      svgPaths: true,
      characterTriggers: true,
      characterAttitude: false,
      lipSyncVisemes: true,
      riveWasm: true,
      directionalMotionBlur: false,
      webglShaders: false,
      videoOverlays: false,
      transitionsXfade: false,
      audioRmsStreaming: false,
      parallax3Layer: true,
      spatial3d: false,
    },
    fallbackBackend: 'editorial-svg',
    notes: 'Requires @rive-app/canvas-advanced/rive.wasm and an existing .riv asset; falls back to editorial-svg only if explicitly declared.',
  },
  'ffmpeg-muxer': {
    id: 'ffmpeg-muxer',
    version: '7.0.0',
    deterministicFps: [24, 25, 30, 60],
    capabilities: {
      deterministicSeek: true,
      svgPaths: false,
      characterTriggers: false,
      characterAttitude: false,
      lipSyncVisemes: false,
      riveWasm: false,
      directionalMotionBlur: false,
      webglShaders: false,
      videoOverlays: true,
      transitionsXfade: true,
      audioRmsStreaming: true,
      parallax3Layer: false,
      spatial3d: false,
    },
    notes: 'Streaming PCM RMS envelope extractor, segmented xfade/concat assembler, and audio muxer.',
  },
};

export interface BackendCheckResult {
  supported: boolean;
  backendExists: boolean;
  fallbackBackend?: BackendId;
  reason?: string;
}

export function checkBackendCapability(
  backendId: string,
  capability: BackendCapabilityName,
  opts: { baseDir?: string; repoRoot?: string; riveSrc?: string } = {},
): BackendCheckResult {
  const manifest = BACKEND_CAPABILITIES[backendId as BackendId];
  if (!manifest) {
    return {
      supported: false,
      backendExists: false,
      reason: `Backend "${backendId}" is not registered.`,
    };
  }
  if (!manifest.capabilities[capability]) {
    return {
      supported: false,
      backendExists: true,
      fallbackBackend: manifest.fallbackBackend,
      reason: `Backend "${backendId}" does not declare capability "${capability}".`,
    };
  }
  if (backendId === 'rive-wasm' && capability === 'riveWasm') {
    const root = opts.repoRoot || process.cwd();
    const wasmPath = path.join(root, 'node_modules', '@rive-app', 'canvas-advanced', 'rive.wasm');
    if (!fs.existsSync(wasmPath)) {
      return {
        supported: false,
        backendExists: true,
        fallbackBackend: manifest.fallbackBackend,
        reason: `Rive WASM binary not found at ${wasmPath}.`,
      };
    }
    if (!opts.riveSrc) {
      return {
        supported: false,
        backendExists: true,
        fallbackBackend: manifest.fallbackBackend,
        reason: 'Character uses rive-wasm backend without a riveSrc / assetRef pointing to a .riv file.',
      };
    }
    const resolvedRiv = path.isAbsolute(opts.riveSrc)
      ? opts.riveSrc
      : path.resolve(opts.baseDir || root, opts.riveSrc);
    if (!fs.existsSync(resolvedRiv)) {
      return {
        supported: false,
        backendExists: true,
        fallbackBackend: manifest.fallbackBackend,
        reason: `Rive asset file not found: ${resolvedRiv}.`,
      };
    }
  }
  return { supported: true, backendExists: true, fallbackBackend: manifest.fallbackBackend };
}

export function listBackendCapabilities(): BackendCapabilityManifest[] {
  return Object.values(BACKEND_CAPABILITIES);
}
