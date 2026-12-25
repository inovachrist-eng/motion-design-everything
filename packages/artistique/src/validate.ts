import { hydrateV6ToRuntime } from './mde-v6.ts';
import { FORBIDDEN_ELECTRIC_BLUES } from './tokens.ts';
import type { ArtistiqueSceneSpec, MdeProjectSpec } from './types.ts';

export interface StrictValidationIssue {
  severity: 'error' | 'warn';
  code: string;
  sceneId?: string;
  message: string;
  suggestion: string;
  fixSnippet?: string;
}

export interface StrictValidationReport {
  ok: boolean;
  sceneCount: number;
  errorCount: number;
  warnCount: number;
  totalDurationSec: number;
  issues: StrictValidationIssue[];
}

const META_PROMPT_RE =
  /rythme\s+éditorial|3[–-]6s\s+par\s+beat|placeholder|\bTODO\b|MDE\s*v5|Living\s+Cinema|Editorial\s+Tech/i;

const HEX_RE = /#[0-9a-fA-F]{6}\b/g;

const EXEMPT_LONG_LAYOUTS = new Set([
  'browser-tour',
  'chapter-card',
  'cinema-title',
  'quote-cinema',
  'punchline',
]);

function normalizeText(s: string | undefined): string {
  return String(s ?? '')
    .trim()
    .toLowerCase()
    .replace(/\s+/g, ' ');
}

function collectStrings(val: unknown, out: string[] = []): string[] {
  if (typeof val === 'string') {
    out.push(val);
  } else if (Array.isArray(val)) {
    for (const item of val) collectStrings(item, out);
  } else if (val && typeof val === 'object') {
    for (const [k, v] of Object.entries(val as Record<string, unknown>)) {
      if (k === 'icon' || k === 'accentHex' || k === 'color') continue;
      collectStrings(v, out);
    }
  }
  return out;
}

function checkLayoutPayload(scene: ArtistiqueSceneSpec): string | null {
  switch (scene.layout) {
    case 'flow-diagram':
      return scene.flowDiagram?.sources?.length ? null : 'flowDiagram.sources';
    case 'cycle-loop':
      return scene.cycleLoop?.steps?.length ? null : 'cycleLoop.steps';
    case 'timeline-rail':
      return scene.timelineRail?.milestones?.length ? null : 'timelineRail.milestones';
    case 'comparison-arena':
      return scene.comparisonArena?.items?.length ? null : 'comparisonArena.items';
    case 'code-evolution':
      return scene.codeDiff?.beforeLines?.length && scene.codeDiff?.afterLines?.length
        ? null
        : 'codeDiff.beforeLines/afterLines';
    case 'code':
      return scene.code?.lines?.length ? null : 'code.lines';
    case 'decomposition-tree':
      return (scene.archetypeData as any)?.branches?.length ? null : 'archetypeData.branches';
    case 'before-after':
      return (scene.archetypeData as any)?.before && (scene.archetypeData as any)?.after
        ? null
        : 'archetypeData.before/after';
    case 'comparison-matrix':
      return (scene.archetypeData as any)?.rows?.length ? null : 'archetypeData.rows';
    case 'migration-grid':
      return (scene.archetypeData as any)?.items?.length ? null : 'archetypeData.items';
    case 'hybrid-tool-cards':
      return (scene.archetypeData as any)?.tools?.length ? null : 'archetypeData.tools';
    default:
      return null;
  }
}

/**
 * Strict blocking pre-render validator for MDE v5 specs.
 * Prevents duplicate scenes, meta-prompt leaks, off-token electric blues,
 * incomplete payloads, and static long scenes missing progressive cues.
 */
export function validateMdeStrict(rawSpec: MdeProjectSpec): StrictValidationReport {
  const needsV6Hydration =
    rawSpec.$schema === 'mde/v6' ||
    Boolean(rawSpec.macros) ||
    (rawSpec.scenes || []).some((s) => s.content !== undefined || Boolean(s.triggers?.length));
  const spec = needsV6Hydration ? hydrateV6ToRuntime(rawSpec) : rawSpec;
  const issues: StrictValidationIssue[] = [];
  const seenIds = new Set<string>();
  const seenTitles = new Map<string, string>();
  const seenVoiceovers = new Map<string, string>();
  let totalDurationSec = 0;

  const theme = spec.direction?.theme || spec.theme || 'light-editorial';
  const isEditorial = theme === 'light-editorial';
  const declaredPaletteHexes = new Set(
    Object.values(spec.direction?.palette || {})
      .filter((v): v is string => typeof v === 'string' && v.startsWith('#'))
      .map((v) => v.toUpperCase()),
  );

  for (const scene of spec.scenes || []) {
    const dur = Number(scene.durationSec ?? scene.minDuration ?? 4);
    totalDurationSec += dur;

    // 1. Unique ID
    if (seenIds.has(scene.id)) {
      issues.push({
        severity: 'error',
        code: 'DUPLICATE_SCENE_ID',
        sceneId: scene.id,
        message: `Duplicate scene id "${scene.id}".`,
        suggestion: 'Assign a unique id to every scene.',
      });
    }
    seenIds.add(scene.id);

    // 2. Zero duplicate title
    const normTitle = normalizeText(scene.title);
    if (normTitle) {
      const prev = seenTitles.get(normTitle);
      if (prev) {
        issues.push({
          severity: 'error',
          code: 'DUPLICATE_SCENE_TITLE',
          sceneId: scene.id,
          message: `Scene "${scene.id}" duplicates title "${scene.title}" already used by "${prev}".`,
          suggestion: 'Write a unique narrative title per scene — never recycle template slides.',
        });
      } else {
        seenTitles.set(normTitle, scene.id);
      }
    }

    // 3. Zero duplicate voiceover (silent / clip-audio scenes may omit voiceover)
    const narrationMode = scene.narrationMode || 'voiceover';
    const isSpoken = narrationMode === 'voiceover';
    const normVo = normalizeText(scene.voiceover);
    if (isSpoken && !normVo) {
      issues.push({
        severity: 'error',
        code: 'EMPTY_VOICEOVER',
        sceneId: scene.id,
        message: `Scene "${scene.id}" has an empty voiceover.`,
        suggestion: 'Provide the real spoken line for this scene or set narrationMode to "silent" or "clip-audio".',
        fixSnippet: '{"narrationMode": "silent", "durationSec": 4}',
      });
    } else if (normVo) {
      const prevVo = seenVoiceovers.get(normVo);
      if (prevVo) {
        issues.push({
          severity: 'error',
          code: 'DUPLICATE_VOICEOVER',
          sceneId: scene.id,
          message: `Scene "${scene.id}" duplicates voiceover already used by "${prevVo}".`,
          suggestion: 'Use distinct narration matching the actual script timeline.',
        });
      } else {
        seenVoiceovers.set(normVo, scene.id);
      }
    }

    if (!isSpoken && dur < 1.5) {
      issues.push({
        severity: 'error',
        code: 'NON_SPOKEN_TOO_SHORT',
        sceneId: scene.id,
        message: `Non-spoken scene "${scene.id}" lasts ${dur}s (< 1.5s).`,
        suggestion: 'Set durationSec >= 1.5 so the clip or silence can breathe.',
        fixSnippet: '{"durationSec": 4}',
      });
    }

    if (narrationMode === 'clip-audio') {
      const hasVideoBg =
        Boolean(scene.background && typeof scene.background === 'object' && scene.background.type === 'video');
      if (!scene.clipAudio?.src && !scene.clipAudio?.mediaRef && !hasVideoBg) {
        issues.push({
          severity: 'warn',
          code: 'CLIP_AUDIO_SOURCE_MISSING',
          sceneId: scene.id,
          message: `Scene "${scene.id}" uses narrationMode="clip-audio" without clipAudio.src/mediaRef or video background.`,
          suggestion: 'Attach clipAudio.src/mediaRef or a background of type "video".',
          fixSnippet: '{"clipAudio": {"src": "./clip.mp4", "trimStart": 0, "volume": 1}}',
        });
      }
    }

    // 4. Zero meta-prompt leaks
    const visibleStrings = [
      scene.title,
      scene.subtitle || '',
      scene.voiceover || '',
      scene.sourceTag || '',
      ...collectStrings(scene.archetypeData),
    ];
    for (const str of visibleStrings) {
      const match = META_PROMPT_RE.exec(str);
      if (match) {
        issues.push({
          severity: 'error',
          code: 'META_PROMPT_LEAK',
          sceneId: scene.id,
          message: `Meta-prompt leak "${match[0]}" found in scene "${scene.id}": "${str.slice(0, 80)}"`,
          suggestion: 'Remove skill/prompt instructions from on-screen text and voiceover.',
        });
        break;
      }
    }

    // 5. Strict palette check (block electric blues in editorial scenes)
    if (isEditorial) {
      const serialized = JSON.stringify({
        bg: scene.background,
        arch: scene.archetypeData,
        flow: scene.flowDiagram,
        cycle: scene.cycleLoop,
        rail: scene.timelineRail,
        arena: scene.comparisonArena,
      });
      const hexes = serialized.match(HEX_RE) || [];
      for (const h of hexes) {
        const up = h.toUpperCase();
        if (FORBIDDEN_ELECTRIC_BLUES.has(up) && !declaredPaletteHexes.has(up)) {
          issues.push({
            severity: 'error',
            code: 'OFF_TOKEN_COLOR',
            sceneId: scene.id,
            message: `Forbidden off-token electric blue "${up}" in editorial scene "${scene.id}".`,
            suggestion: 'Use TOKENS.accent (#E85D22), TOKENS.amber (#D99B26), TOKENS.success (#229A52), or TOKENS.danger (#DC2626).',
            fixSnippet: '{"accentHex": "#E85D22"}',
          });
          break;
        }
      }
    }

    // 6. Sub-beat density gate for scenes > 6s
    const cues = scene.cues || scene.beats || [];
    if (dur > 6 && !EXEMPT_LONG_LAYOUTS.has(scene.layout || '') && cues.length < 2) {
      issues.push({
        severity: 'error',
        code: 'LONG_SCENE_MISSING_CUES',
        sceneId: scene.id,
        message: `Scene "${scene.id}" lasts ${dur}s (>6s) with only ${cues.length} progressive cue(s).`,
        suggestion: 'Add at least 2 timed cues[] (e.g. atSec: 0.2, 2.5, 5.0) so the canvas evolves with the narration.',
        fixSnippet: '{"cues": [{"atSec": 0.3, "action": "reveal"}, {"atSec": 2.8, "action": "focus"}]}',
      });
    }

    // 6b. Non-blocking text density warning (> 4.5 words/sec)
    if (normVo && dur > 0) {
      const wordCount = normVo.split(' ').filter(Boolean).length;
      const wps = wordCount / dur;
      if (wps > 4.5) {
        issues.push({
          severity: 'warn',
          code: 'TEXT_DENSITY_HIGH',
          sceneId: scene.id,
          message: `Scene "${scene.id}" narration density is ${wps.toFixed(1)} words/s (${wordCount} words in ${dur}s, > 4.5).`,
          suggestion: 'Tighten the spoken line or extend durationSec so viewers can read and absorb visuals comfortably.',
          fixSnippet: `{"durationSec": ${Math.ceil((wordCount / 3.2) * 10) / 10}}`,
        });
      }
    }

    // 7. Required layout payload
    const missing = checkLayoutPayload(scene);
    if (missing) {
      issues.push({
        severity: 'error',
        code: 'MISSING_LAYOUT_PAYLOAD',
        sceneId: scene.id,
        message: `Layout "${scene.layout}" in scene "${scene.id}" is missing required field "${missing}".`,
        suggestion: `Populate "${missing}" or pick a matching layout.`,
        fixSnippet: missing.includes('code.lines')
          ? '{"code": {"filename": "demo.ts", "lines": ["export const ok = true;"]}}'
          : missing.includes('flowDiagram')
            ? '{"flowDiagram": {"sources": [{"id": "s1", "label": "Input"}], "target": {"id": "t1", "label": "Output"}}}'
            : `{"${missing}": []}`,
      });
    }
  }

  // 8. Check for orphan imports (declared in imports.{assets,web,data} but never referenced in any scene)
  const scenesBlob = JSON.stringify(spec.scenes || []);
  for (const grp of ['assets', 'web', 'data'] as const) {
    const obj = spec.imports?.[grp];
    if (!obj) continue;
    for (const key of Object.keys(obj)) {
      const ref = `${grp}.${key}`;
      if (!scenesBlob.includes(ref)) {
        issues.push({
          severity: 'error',
          code: 'ORPHAN_IMPORT',
          message: `Declared import "${ref}" is never used in any scene (mediaRef, chartRef, or background).`,
          suggestion: `Consume "${ref}" in a relevant scene or remove it from imports.${grp}.`,
          fixSnippet: grp === 'data' ? `{"chartRef": "${ref}"}` : `{"mediaRef": "${ref}"}`,
        });
      }
    }
  }

  // 9. Visual monotony warning (100% identical mood + single background type across >= 6 scenes)
  const scenes = spec.scenes || [];
  if (scenes.length >= 6) {
    const moods = new Set(scenes.map((s) => s.mood || theme));
    const bgs = new Set(
      scenes.map((s) => (typeof s.background === 'string' ? 'solid' : s.background?.type || 'default')),
    );
    if (moods.size === 1 && bgs.size === 1) {
      issues.push({
        severity: 'warn',
        code: 'VISUAL_MONOTONY',
        message: `All ${scenes.length} scenes share the same mood ("${[...moods][0]}") and background ("${[...bgs][0]}").`,
        suggestion: 'Vary visual worlds across acts (e.g. photo Ken Burns, WebGL shaders, dark spatial-3d, live browser-tour, background.sequence).',
      });
    }
  }

  const errorCount = issues.filter((i) => i.severity === 'error').length;
  const warnCount = issues.filter((i) => i.severity === 'warn').length;
  return {
    ok: errorCount === 0,
    sceneCount: (spec.scenes || []).length,
    errorCount,
    warnCount,
    totalDurationSec: Number(totalDurationSec.toFixed(2)),
    issues,
  };
}
