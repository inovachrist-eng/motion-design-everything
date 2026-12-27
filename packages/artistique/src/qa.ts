import fs from 'node:fs';
import path from 'node:path';
import type { MdeProjectSpec } from './types.ts';

export interface QaIssue {
  severity: 'error' | 'warn';
  sceneId?: string;
  code: string;
  message: string;
  suggestion: string;
}

export interface QaReport {
  ok: boolean;
  score: number;
  sceneCount: number;
  issues: QaIssue[];
}

function estimateSpeechSec(text: string): number {
  const words = text.trim().split(/\s+/).filter(Boolean).length;
  return words / 2.6; // ~156 wpm French narration
}

export function runStaticQa(spec: MdeProjectSpec, baseDir?: string): QaReport {
  const issues: QaIssue[] = [];
  const seenIds = new Set<string | undefined>();
  const webKeys = new Set(Object.keys(spec.imports?.web || {}));
  const assetKeys = new Set(Object.keys(spec.imports?.assets || {}));
  const dataKeys = new Set(Object.keys(spec.imports?.data || {}));

  for (const scene of spec.scenes) {
    if (seenIds.has(scene.id)) {
      issues.push({
        severity: 'error',
        sceneId: scene.id,
        code: 'DUPLICATE_SCENE_ID',
        message: `Duplicate scene id "${scene.id}".`,
        suggestion: 'Assign a unique id to each scene.',
      });
    }
    seenIds.add(scene.id);

    if (!scene.voiceover?.trim()) {
      issues.push({
        severity: 'error',
        sceneId: scene.id,
        code: 'EMPTY_VOICEOVER',
        message: 'Scene voiceover is empty.',
        suggestion: 'Provide narration text in scene.voiceover.',
      });
    } else if (scene.minDuration && spec.direction?.syncMode !== 'voice') {
      const est = estimateSpeechSec(scene.voiceover);
      if (scene.minDuration > est + 4.5) {
        issues.push({
          severity: 'warn',
          sceneId: scene.id,
          code: 'DEAD_SILENCE_RISK',
          message: `minDuration (${scene.minDuration}s) exceeds estimated voiceover (~${est.toFixed(1)}s) by >4.5s.`,
          suggestion: 'Set direction.syncMode = "voice" or omit minDuration to avoid dead silence.',
        });
      }
    }

    if (scene.mediaRef) {
      if (scene.mediaRef.startsWith('web.') && !webKeys.has(scene.mediaRef.slice(4))) {
        issues.push({
          severity: 'error',
          sceneId: scene.id,
          code: 'UNRESOLVED_WEB_REF',
          message: `mediaRef "${scene.mediaRef}" not found in imports.web.`,
          suggestion: 'Declare the key under imports.web or fix the mediaRef.',
        });
      }
      if (scene.mediaRef.startsWith('assets.') && !assetKeys.has(scene.mediaRef.slice(7))) {
        issues.push({
          severity: 'error',
          sceneId: scene.id,
          code: 'UNRESOLVED_ASSET_REF',
          message: `mediaRef "${scene.mediaRef}" not found in imports.assets.`,
          suggestion: 'Declare the key under imports.assets or fix the mediaRef.',
        });
      }
    }

    if (scene.chartRef && scene.chartRef.startsWith('data.') && !dataKeys.has(scene.chartRef.slice(5))) {
      issues.push({
        severity: 'error',
        sceneId: scene.id,
        code: 'UNRESOLVED_DATA_REF',
        message: `chartRef "${scene.chartRef}" not found in imports.data.`,
        suggestion: 'Declare the key under imports.data.',
      });
    }

    if (scene.background && typeof scene.background === 'object') {
      const layers = scene.background.type === 'sequence' ? scene.background.items : [scene.background];
      for (const layer of layers) {
        if ((layer.type === 'image-kenburns' || layer.type === 'video') && layer.scrim !== undefined && layer.scrim < 0.55) {
          issues.push({
            severity: 'warn',
            sceneId: scene.id,
            code: 'LOW_CONTRAST_SCRIM',
            message: `Background ${layer.type} has scrim=${layer.scrim} (< 0.55), risking low WCAG text contrast.`,
            suggestion: 'Increase background scrim to >= 0.60 for crisp foreground legibility.',
          });
        }
      }
    }

    if (scene.layout === 'browser-tour' && !scene.mediaRef && !scene.imagePath) {
      issues.push({
        severity: 'warn',
        sceneId: scene.id,
        code: 'MISSING_BROWSER_MEDIA',
        message: 'browser-tour layout has no mediaRef or imagePath.',
        suggestion: 'Bind a web capture via mediaRef: "web.<key>".',
      });
    }

    if ((scene.minDuration ?? 0) > 10 && (!scene.beats || scene.beats.length === 0) && scene.layout !== 'browser-tour') {
      issues.push({
        severity: 'warn',
        sceneId: scene.id,
        code: 'SCENE_TOO_LONG_WITHOUT_BEATS',
        message: `Scene "${scene.id}" lasts ${scene.minDuration}s (>10s) with no intra-scene beats[].`,
        suggestion: 'Split into 3-8s scenes or add intra-scene beats[] so a visual event occurs every 3-5s.',
      });
    }

    const codeLines = [
      ...(scene.code?.lines || []),
      ...(scene.codeDiff?.beforeLines || []),
      ...(scene.codeDiff?.afterLines || []),
    ];
    const longestLine = codeLines.reduce((m, l) => Math.max(m, l.length), 0);
    if (longestLine > 78) {
      issues.push({
        severity: 'warn',
        sceneId: scene.id,
        code: 'CODE_LINE_TOO_LONG',
        message: `Code line reaches ${longestLine} chars (>78) in scene "${scene.id}".`,
        suggestion: 'Keep code lines <= 78 chars or rely on CodeSurface auto-wrap/auto-fit.',
      });
    }

    // Level B — Temporal validation (Timeline & Audio segments)
    const canvasW = scene.composition?.width ?? (spec.format === '9:16' ? 1080 : 1920);
    const canvasH = scene.composition?.height ?? (spec.format === '9:16' ? 1920 : 1080);

    const collectIds = (nodes: Array<{ id: string; children?: unknown[] }> = []): Set<string> => {
      const set = new Set<string>();
      for (const n of nodes) {
        set.add(n.id);
        if (Array.isArray(n.children)) {
          for (const cid of collectIds(n.children as Array<{ id: string; children?: unknown[] }>)) {
            set.add(cid);
          }
        }
      }
      return set;
    };
    const elementIds = collectIds(scene.composition?.elements);

    if (scene.timeline) {
      for (const track of scene.timeline.tracks) {
        if (scene.composition?.elements?.length && !elementIds.has(track.target)) {
          issues.push({
            severity: 'error',
            sceneId: scene.id,
            code: 'TIMELINE_UNKNOWN_TARGET',
            message: `Timeline track target "${track.target}" does not match any element in composition.elements.`,
            suggestion: 'Match track.target to an existing element id.',
          });
        }
        for (const anim of track.animations) {
          const tlDur = scene.timeline.duration ?? 8;
          for (const kf of anim.keyframes) {
            const kfTime = kf.time ?? 0;
            if (kfTime < 0 || kfTime > tlDur) {
              issues.push({
                severity: 'warn',
                sceneId: scene.id,
                code: 'KEYFRAME_OUT_OF_BOUNDS',
                message: `Keyframe at t=${kfTime}s for "${track.target}.${anim.property}" is outside [0, ${tlDur}s].`,
                suggestion: 'Clamp keyframe.time inside timeline.duration.',
              });
            }
          }
        }
      }
    }

    if (scene.audio?.segments?.length) {
      for (const seg of scene.audio.segments) {
        if (seg.end <= seg.start) {
          issues.push({
            severity: 'error',
            sceneId: scene.id,
            code: 'INVALID_AUDIO_SEGMENT',
            message: `Audio segment "${seg.id}" has end (${seg.end}s) <= start (${seg.start}s).`,
            suggestion: 'Ensure segment.end > segment.start.',
          });
        }
      }
    }

    // Level C — Static Visual Bounds validation (off-screen / overflow elements)
    if (scene.composition?.elements?.length) {
      for (const el of scene.composition.elements) {
        const x = el.transform?.x ?? 0;
        const y = el.transform?.y ?? 0;
        const w = typeof el.transform?.width === 'number' ? el.transform.width : 0;
        const h = typeof el.transform?.height === 'number' ? el.transform.height : 0;
        if (x < 0 || y < 0 || x >= canvasW || y >= canvasH || (w > 0 && x + w > canvasW + 4) || (h > 0 && y + h > canvasH + 4)) {
          issues.push({
            severity: 'warn',
            sceneId: scene.id,
            code: 'ELEMENT_OUT_OF_FRAME',
            message: `Element "${el.id}" (${x},${y} ${w}x${h}) exceeds canvas bounds ${canvasW}x${canvasH}.`,
            suggestion: `Adjust transform.x/y/width/height of "${el.id}" via patch_mde_element to fit within ${canvasW}x${canvasH}.`,
          });
        }
      }
    }
  }

  if (baseDir) {
    for (const [key, rel] of Object.entries(spec.imports?.data || {})) {
      const full = path.isAbsolute(rel) ? rel : path.resolve(baseDir, rel);
      if (!fs.existsSync(full)) {
        issues.push({
          severity: 'error',
          code: 'MISSING_DATA_FILE',
          message: `imports.data.${key} file not found: ${rel}`,
          suggestion: 'Check relative path from the .mde.json directory.',
        });
      }
    }
  }

  if (spec.scenes.length >= 4) {
    const kpiCount = spec.scenes.filter((s) => s.layout === 'stats' || s.layout === 'features').length;
    if (kpiCount / spec.scenes.length > 0.4) {
      issues.push({
        severity: 'warn',
        code: 'TOO_MANY_STATIC_KPI_SCENES',
        message: `${kpiCount}/${spec.scenes.length} scenes use static stats/features cards (> 40%).`,
        suggestion: 'Replace repetitive KPI cards with living diagrams: flow-diagram, cycle-loop, timeline-rail, comparison-arena, or code-evolution.',
      });
    }
  }

  const errorCount = issues.filter((i) => i.severity === 'error').length;
  const warnCount = issues.filter((i) => i.severity === 'warn').length;
  const score = Math.max(0, 100 - errorCount * 20 - warnCount * 5);

  return {
    ok: errorCount === 0,
    score,
    sceneCount: spec.scenes.length,
    issues,
  };
}
