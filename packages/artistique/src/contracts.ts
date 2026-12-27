import fs from 'node:fs';
import path from 'node:path';
import type { MdeProjectSpec, PaletteOverrideSpec } from './types.ts';

export interface MdeTokensFile {
  name: string;
  colors: {
    canvas: string;
    surface: string;
    surfaceDark: string;
    ink: string;
    inkMuted: string;
    inkOnDark: string;
    accent: string;
    secondary?: string;
    success: string;
    warning: string;
    danger: string;
    connector: string;
  };
  typography: {
    display: string;
    body: string;
    mono: string;
    source: 'google' | 'system';
  };
  motion: {
    enterEase: string;
    panEase: string;
    defaultTransition?: { type: string; duration: number };
  };
  safeZone: {
    top: number;
    right: number;
    bottom: number;
    left: number;
  };
}

export interface MdeVisionAct {
  id: string;
  title: string;
  mood?: string;
  visualWorld?: 'editorial-light' | 'cinema-dark' | 'photo-kenburns' | 'webgl-3d' | 'live-browser';
  paceSec?: [number, number];
  scenes?: string[];
}

export interface MdeVisionFile {
  mode: 'documentary' | 'keynote' | 'product-demo' | 'kinetic-editorial';
  acts: MdeVisionAct[];
  tokensRef?: string;
}

/**
 * Loads optional external `tokens.mde.json` and `vision.mde.json` into a project spec
 * without breaking backward compatibility with monolithic `.mde.json` files.
 */
export function resolveExternalTokensAndVision(
  rawSpec: MdeProjectSpec,
  baseDir: string,
): { spec: MdeProjectSpec; tokens?: MdeTokensFile; vision?: MdeVisionFile } {
  const spec: MdeProjectSpec = structuredClone(rawSpec);
  let vision: MdeVisionFile | undefined;
  let tokens: MdeTokensFile | undefined;

  if (spec.visionRef) {
    const vp = path.isAbsolute(spec.visionRef) ? spec.visionRef : path.resolve(baseDir, spec.visionRef);
    if (fs.existsSync(vp)) {
      vision = JSON.parse(fs.readFileSync(vp, 'utf8')) as MdeVisionFile;
    }
  }

  const tokensRef = spec.tokensRef || vision?.tokensRef;
  if (tokensRef) {
    const tp = path.isAbsolute(tokensRef) ? tokensRef : path.resolve(baseDir, tokensRef);
    if (fs.existsSync(tp)) {
      tokens = JSON.parse(fs.readFileSync(tp, 'utf8')) as MdeTokensFile;
    }
  }

  if (tokens) {
    const palette: PaletteOverrideSpec = {
      canvas: tokens.colors.canvas,
      cardLight: tokens.colors.surface,
      cardDark: tokens.colors.surfaceDark,
      ink: tokens.colors.ink,
      inkOnDark: tokens.colors.inkOnDark,
      muted: tokens.colors.inkMuted,
      accent: tokens.colors.accent,
      secondary: tokens.colors.secondary,
      success: tokens.colors.success,
      amber: tokens.colors.warning,
      danger: tokens.colors.danger,
      connector: tokens.colors.connector,
      ...(spec.direction?.palette || {}),
    };
    spec.direction = {
      ...(spec.direction || {}),
      palette,
      fonts: spec.direction?.fonts || {
        display: tokens.typography.display,
        body: tokens.typography.body,
        mono: tokens.typography.mono,
        source: tokens.typography.source,
      },
      motion: spec.direction?.motion || {
        enterEase: tokens.motion.enterEase,
        panEase: tokens.motion.panEase,
      },
      safeZone: spec.direction?.safeZone || tokens.safeZone,
      defaultTransition: spec.direction?.defaultTransition || (tokens.motion.defaultTransition as any),
    };
  }

  // Propagate vision.acts[] metadata (act title & mood) into matching scenes without overriding explicit scene values
  if (vision?.acts?.length && Array.isArray(spec.scenes)) {
    const actByScene = new Map<string, MdeVisionAct>();
    for (const act of vision.acts) {
      for (const sid of act.scenes || []) {
        actByScene.set(sid, act);
      }
    }
    for (const scene of spec.scenes) {
      const act = scene.id ? actByScene.get(scene.id) : undefined;
      if (!act) continue;
      if (!scene.act) scene.act = act.title;
      if (!scene.mood && act.mood) scene.mood = act.mood as any;
    }
  }

  return { spec, tokens, vision };
}
