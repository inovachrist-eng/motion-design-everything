import { AQUI_OVERLAY_TYPES, getAquiStylePreset } from './aqui-styles.ts';
import { importsReadByPages } from './scene-page.ts';
import { filmLengthSec } from './son.ts';
import { checkUses, placeUses, usesOf } from './scene-use.ts';
import { contrastRatio, isDarkSurface } from './contrast-guard.ts';
import { hydrateV6ToRuntime } from './mde-v6.ts';
import { buildResolvedTokens } from './tokens-resolver.ts';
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
  /rythme\s+éditorial|3[–-]6s\s+par\s+beat|placeholder|\bTODO\b|MDE\s*v\d+(?:\.\d+)?|Motion\s+Studio|Living\s+Cinema|Editorial\s+Tech|schéma\s+2d|diagramme\s+2d|rendu\s+3d|flat\s+vector|b-roll/i;

const STAGE_DIRECTION_RE =
  /^(ouverture\s+sur|comparaison\s+visuelle|visualisation\s+spatiale|plan\s+large|plan\s+serré|zoom\s+sur|transition\s+vers|vue\s+aérienne|schéma\s+animé|gros\s+plan\s+sur|fondu\s+vers|caméra\s+sur)\b/i;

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

/** True when a scene renders a custom/layered/3D/HDR world rather than a static slide layout. */
function isRichWorldScene(scene: ArtistiqueSceneSpec): boolean {
  const s = scene as unknown as Record<string, unknown>;
  return Boolean(
    usesOf(scene) ||
    s['scene-3d'] ||
    s['scene-hdr'] ||
    scene.customHtml ||
    s.customHtmlRef ||
    (Array.isArray(scene.layers) && scene.layers.some((l) => {
      const u = typeof l?.use === 'string' ? l.use : '';
      return u === 'scene-3d' || u === 'scene-hdr';
    })),
  );
}

/** Signature of a scene's visual world so distinct layered/3D/HDR scenes are never flagged as monotonous. */
function visualWorldKey(scene: ArtistiqueSceneSpec): string {
  const s = scene as unknown as Record<string, unknown>;
  const bgKey = typeof scene.background === 'string' ? `solid:${scene.background}` : scene.background?.type || 'default';
  const parts: string[] = [bgKey];
  if (typeof s.use === 'string' && s.use) parts.push(`use:${s.use}`);
  if (scene.customHtml) parts.push('html');
  if (typeof s.customHtmlRef === 'string' && s.customHtmlRef) parts.push(`ref:${s.customHtmlRef}`);
  const layerList = Array.isArray(scene.layers) ? scene.layers : [];
  for (const l of layerList) {
    const rec = (l && typeof l === 'object' ? l : {}) as Record<string, unknown>;
    const u = typeof rec.use === 'string' ? rec.use : '';
    const props = (rec.props && typeof rec.props === 'object' ? rec.props : {}) as Record<string, unknown>;
    if (u) parts.push(`layer:${u}`);
    for (const k of ['location', 'time', 'background', 'color', 'lieu', 'moment', 'fond', 'couleur']) {
      if (props[k] !== undefined) parts.push(`${k}:${String(props[k])}`);
    }
  }
  for (const wk of ['scene-3d', 'scene-hdr'] as const) {
    const w = s[wk];
    if (w && typeof w === 'object') {
      parts.push(wk);
      const rec = w as Record<string, unknown>;
      for (const k of ['location', 'time', 'background', 'color', 'lieu', 'moment', 'fond', 'couleur']) {
        if (rec[k] !== undefined) parts.push(`${k}:${String(rec[k])}`);
      }
    }
  }
  return parts.join('|');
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
    case 'donut-breakdown':
      return (scene.content as any)?.segments?.length || (scene.archetypeData as any)?.segments?.length
        ? null
        : 'content.segments';
    case 'video-overlay-card': {
      const vo = (scene.content || scene.archetypeData || {}) as Record<string, unknown>;
      return vo.videoSrc || vo.src || vo.mediaRef ? null : 'content.mediaRef/videoSrc';
    }
    case 'metaphor-diagram': {
      const md = (scene.content || scene.archetypeData || {}) as Record<string, unknown>;
      return md.kind ? null : 'content.kind';
    }
    default:
      return null;
  }
}

/**
 * Strict blocking pre-render validator for MDE v5 specs.
 * Prevents duplicate scenes, meta-prompt leaks, off-token electric blues,
 * incomplete payloads, and static long scenes missing progressive cues.
 */
/** `baseDir`: folder of the project, needed to see what the pages of its scenes read. */
export function validateMdeStrict(rawSpec: MdeProjectSpec, opts: { baseDir?: string } = {}): StrictValidationReport {
  const needsV6Hydration =
    rawSpec.$schema === 'mde/v6' ||
    Boolean(rawSpec.macros) ||
    (rawSpec.scenes || []).some((s) => s.content !== undefined || Boolean(s.triggers?.length));
  const spec = needsV6Hydration ? hydrateV6ToRuntime(rawSpec) : rawSpec;
  placeUses(spec.scenes);
  const issues: StrictValidationIssue[] = [];
  const seenIds = new Set<string | undefined>();
  const seenTitles = new Map<string, string | undefined>();
  const seenVoiceovers = new Map<string, string | undefined>();
  const lengths: { durationSec: number; transition?: { type?: string; duration?: number } }[] = [];
  const short: string[] = [];

  const theme = spec.direction?.theme || spec.theme || 'light-editorial';
  const isEditorial = theme === 'light-editorial';
  const declaredPaletteHexes = new Set(
    Object.values(spec.direction?.palette || {})
      .filter((v): v is string => typeof v === 'string' && v.startsWith('#'))
      .map((v) => v.toUpperCase()),
  );

  for (const scene of spec.scenes || []) {
    const dur = Number(scene.durationSec ?? scene.minDuration ?? 4);
    lengths.push({ durationSec: dur, transition: (scene as { transition?: { type?: string; duration?: number } }).transition });

    // 0. Settings of the components it is made of
    if (opts.baseDir && usesOf(scene)) {
      for (const p of checkUses(scene, spec.imports, opts.baseDir)) {
        issues.push({ severity: 'error', code: 'COMPONENT_SETTING', sceneId: scene.id, message: `${p.path}: ${p.message}`, suggestion: p.fix });
      }
    }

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

    // 3. Zero duplicate voiceover (silent / clip-audio / master audioTrack scenes may omit voiceover; dialogue[] counts as spoken)
    const narrationMode = scene.narrationMode || 'voiceover';
    const hasMasterAudioTrack = Boolean(spec.direction?.audioTrack);
    const isSpoken = narrationMode === 'voiceover' && !hasMasterAudioTrack;
    const spokenText = String(scene.narration || scene.voiceover || '');
    const dialogueText = scene.dialogue?.length
      ? scene.dialogue.map((d) => d.text).join(' ')
      : '';
    const normVo = normalizeText(spokenText || dialogueText);
    if (isSpoken && !normVo) {
      issues.push({
        severity: 'error',
        code: 'EMPTY_VOICEOVER',
        sceneId: scene.id,
        message: `Scene "${scene.id}" has an empty voiceover.`,
        suggestion: 'Provide the real spoken line for this scene or set narrationMode to "silent" or "clip-audio".',
        fixSnippet: '{"narrationMode": "silent", "durationSec": 4}',
      });
    } else if (normVo && !hasMasterAudioTrack) {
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

    // 3b. Block storyboard stage directions inside spoken narration
    if (spokenText.trim() && STAGE_DIRECTION_RE.test(spokenText.trim())) {
      issues.push({
        severity: 'error',
        code: 'NARRATION_STAGE_DIRECTION',
        sceneId: scene.id,
        message: `Scene "${scene.id}" voiceover reads like a stage direction: "${spokenText.slice(0, 72)}".`,
        suggestion: 'Move visual staging notes to scene.visualDirection and keep voiceover/narration strictly spoken prose.',
        fixSnippet: '{"visualDirection": "Ouverture sur le chiffre clé", "voiceover": ""}',
      });
    }

    // 3c. WCAG Contrast check against resolved canvas & ink tokens
    const resolvedTok = buildResolvedTokens(spec.direction?.palette, scene.mood || theme);
    const effectiveInk = isDarkSurface(resolvedTok.canvas) ? resolvedTok.inkOnDark : resolvedTok.ink;
    const fgRatio = contrastRatio(effectiveInk, resolvedTok.canvas);
    if (fgRatio < 4.5) {
      issues.push({
        severity: 'error',
        code: 'CONTRAST_FAIL',
        sceneId: scene.id,
        message: `WCAG contrast failure (${fgRatio}:1 < 4.5:1) between ink ${effectiveInk} and canvas ${resolvedTok.canvas} in scene "${scene.id}".`,
        suggestion: 'Adjust tokens.mde.json ink/canvas colors to reach >= 4.5:1 contrast ratio.',
      });
    }

    // 3d. SIGN_CONTRADICTION: positive numeric value contradicted by "-XX" in note/label
    const chartPoints = scene.chart?.points || ((scene.content as any)?.points as Array<any> | undefined) || [];
    if (Array.isArray(chartPoints)) {
      for (const pt of chartPoints) {
        const val = Number(pt?.value);
        const note = String(pt?.note || '').trim();
        if (Number.isFinite(val) && val > 0 && /^-\d/.test(note)) {
          issues.push({
            severity: 'error',
            code: 'SIGN_CONTRADICTION',
            sceneId: scene.id,
            message: `Chart point "${pt.label}" has positive value (${val}) contradicting negative note "${note}".`,
            suggestion: `Set value to ${-Math.abs(val)} so the diverging bar chart renders the true negative sign.`,
            fixSnippet: `{"label": "${pt.label}", "value": ${-Math.abs(val)}}`,
          });
        }
      }
    }

    // 3e. Strict sync checks (enabled via direction.strictSync: true)
    if (spec.direction?.strictSync) {
      const cues = scene.cues || [];
      for (const c of cues) {
        if (!c.target && !c.targetKey && c.reveal === undefined && !c.trigger && !c.attitude) {
          issues.push({
            severity: 'error',
            code: 'CUES_WITHOUT_TARGET',
            sceneId: scene.id,
            message: `Cue at ${c.atSec}s in scene "${scene.id}" has no target/targetKey/trigger/attitude.`,
            suggestion: 'Bind every cue to a real element (e.g. target: "bars[0]", "segments[1]", "events[2]", or trigger: "point").',
          });
          break;
        }
      }
      if (dur > 9.5) {
        const times = [0, ...cues.map((c) => Number(c.atSec || 0)).sort((a, b) => a - b), dur];
        let maxGap = 0;
        for (let k = 1; k < times.length; k++) {
          maxGap = Math.max(maxGap, times[k] - times[k - 1]);
        }
        if (maxGap > 7.5) {
          issues.push({
            severity: 'error',
            code: 'DEAD_RHYTHM_GAP',
            sceneId: scene.id,
            message: `Scene "${scene.id}" (${dur}s) has a dead visual gap of ${maxGap.toFixed(1)}s (> 7.5s) between cues.`,
            suggestion: 'Split scenes >18s or add targeted cues spaced <= 6.5s apart.',
          });
        }
      }
      if (scene.layout === 'character-stage' && dur > 8.5) {
        const turnCount = scene.dialogue?.length || 0;
        const poseCueCount = cues.filter((c) => c.trigger || c.attitude).length;
        if (turnCount <= 1 && poseCueCount === 0) {
          issues.push({
            severity: 'error',
            code: 'STATIC_CHARACTER_POSE',
            sceneId: scene.id,
            message: `Character scene "${scene.id}" lasts ${dur}s with a single static pose.`,
            suggestion: 'Split dialogue[] into 3–6s segments or add attitude/trigger cues.',
          });
        }
      }
    }

    if (!(dur > 0)) {
      issues.push({
        severity: 'error',
        code: 'SCENE_WITHOUT_DURATION',
        sceneId: scene.id,
        message: `Scene "${scene.id}" lasts ${dur}s: it would never be seen.`,
        suggestion: 'Set durationSec above 0.',
        fixSnippet: '{"durationSec": 4}',
      });
    } else if (!isSpoken && dur < 1.5) short.push(`"${scene.id}" ${dur}s`);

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

    // 4. Zero meta-prompt leaks (includes content, dialogue & callouts)
    const visibleStrings = [
      scene.title,
      scene.subtitle || '',
      scene.voiceover || '',
      scene.sourceTag || '',
      ...collectStrings(scene.archetypeData),
      ...collectStrings(scene.content),
      ...collectStrings(scene.dialogue),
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
    if (dur > 6 && !EXEMPT_LONG_LAYOUTS.has(scene.layout || '') && !isRichWorldScene(scene) && cues.length < 2) {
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

    // 7. Required layout payload + anti-hallucination checks
    if (scene.layout === 'flow-diagram' && (scene.flowDiagram?.target as Record<string, unknown> | undefined)?.subtitle !== undefined) {
      issues.push({
        severity: 'error',
        code: 'HALLUCINATED_FIELD',
        sceneId: scene.id,
        message: `Scene "${scene.id}" uses hallucinated field "flowDiagram.target.subtitle" (not read by diagrams.ts).`,
        suggestion: 'Replace "subtitle" with "sublabel" or "codeLines".',
        fixSnippet: '{"flowDiagram": {"target": {"sublabel": "..."}}}',
      });
    }
    if (scene.layout === 'metaphor-diagram') {
      const mk = String((scene.content || scene.archetypeData || {})['kind' as keyof object] || '');
      if (!['closed-circuit', 'balance-scale', 'age-pyramid', 'pressure-gauge', 'horizon-timeline'].includes(mk)) {
        issues.push({
          severity: 'error',
          code: 'UNKNOWN_METAPHOR_KIND',
          sceneId: scene.id,
          message: `Scene "${scene.id}" uses unknown metaphor-diagram kind "${mk}".`,
          suggestion: 'Use one of: closed-circuit, balance-scale, age-pyramid, pressure-gauge, horizon-timeline.',
        });
      }
    }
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

    // 7b. Optional aqui-studio stylePreset / textOverlays validation (100% opt-in)
    const rawAny = scene as unknown as Record<string, unknown>;
    if (typeof rawAny.stylePreset === 'string' && rawAny.stylePreset && !getAquiStylePreset(rawAny.stylePreset)) {
      issues.push({
        severity: 'warn',
        code: 'UNKNOWN_STYLE_PRESET',
        sceneId: scene.id,
        message: `Unknown stylePreset "${rawAny.stylePreset}" in scene "${scene.id}".`,
        suggestion: 'Use one of: mots_cles, editorial, podcast, annonce, cinetique, karaoke.',
      });
    }
    if (Array.isArray(rawAny.textOverlays)) {
      for (const ov of rawAny.textOverlays) {
        const t = ov && typeof ov === 'object' ? (ov as Record<string, unknown>).type : undefined;
        if (typeof t !== 'string' || !AQUI_OVERLAY_TYPES.has(t)) {
          issues.push({
            severity: 'error',
            code: 'INVALID_TEXT_OVERLAY_TYPE',
            sceneId: scene.id,
            message: `Invalid textOverlays entry type "${String(t)}" in scene "${scene.id}".`,
            suggestion: 'Use one of: keyword_card, title_card, editorial_block, karaoke_line, step_list, counter, watermark, cut_flash.',
          });
        }
      }
    }
  }

  // 8. Check for orphan imports (declared in imports.{assets,web,data} but never referenced in any scene)
  const scenesBlob = JSON.stringify(spec.scenes || []);
  const readByPages = opts.baseDir ? importsReadByPages(spec as never, opts.baseDir) : new Set<string>();
  for (const grp of ['assets', 'web', 'data'] as const) {
    const obj = spec.imports?.[grp];
    if (!obj) continue;
    for (const key of Object.keys(obj)) {
      const ref = `${grp}.${key}`;
      if (!scenesBlob.includes(ref) && !readByPages.has(ref)) {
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

  // 9. Hardcoded hex warning when external tokensRef is declared (enforces zero-hex storyboards)
  if (rawSpec.tokensRef) {
    const rawCheck = JSON.stringify({ scenes: rawSpec.scenes, characters: rawSpec.characters });
    const foundHex = rawCheck.match(HEX_RE);
    if (foundHex?.length) {
      issues.push({
        severity: 'warn',
        code: 'HARDCODED_HEX_IN_STORYBOARD',
        message: `Found ${foundHex.length} hardcoded hex color(s) while tokensRef is set (e.g. "${foundHex[0]}").`,
        suggestion: 'Replace hex strings with semantic token roles ("accent", "secondary", "ink", "warning", "success").',
        fixSnippet: '{"tone": "accent"}',
      });
    }
  }

  // 10. Visual monotony & voiceSource checks
  const scenes = spec.scenes || [];
  if (spec.direction?.strictSync) {
    if (spec.direction.audioTrack && spec.characters && !spec.direction.voiceSource) {
      issues.push({
        severity: 'error',
        code: 'VOICE_SOURCE_CONFLICT',
        message: 'direction.audioTrack and characters are both declared without explicit direction.voiceSource ("audioTrack" | "tts").',
        suggestion: 'Set direction.voiceSource: "audioTrack" so dialogue.text drives lip-sync only without generating overlapping TTS.',
      });
    }
    if (scenes.length >= 10) {
      const moods = new Set(scenes.map((s) => s.mood || theme));
      if (moods.size < 2) {
        issues.push({
          severity: 'error',
          code: 'MOOD_MONOTONY',
          message: `All ${scenes.length} scenes share a single mood ("${[...moods][0]}").`,
          suggestion: 'Alternate light-editorial, dark-editorial (crises/risks), and warm-editorial (interviews/quotes).',
        });
      }
      const trCounts = new Map<string, number>();
      for (const s of scenes) {
        const t = s.transition?.type || 'default';
        trCounts.set(t, (trCounts.get(t) || 0) + 1);
      }
      const topEntry = [...trCounts.entries()].sort((a, b) => b[1] - a[1])[0];
      if (topEntry && topEntry[1] / scenes.length > 0.75) {
        issues.push({
          severity: 'error',
          code: 'TRANSITION_MONOTONY',
          message: `${Math.round((topEntry[1] / scenes.length) * 100)}% of scenes use the same transition ("${topEntry[0]}").`,
          suggestion: 'Use hard "cut" for energetic archive/data switches, "fadeblack" for act breaks, and "smoothleft" for chronology.',
        });
      }
    }
  }
  if (scenes.length >= 6) {
    const moods = new Set(scenes.map((s) => s.mood || theme));
    const bgs = new Set(scenes.map((s) => visualWorldKey(s)));
    if (moods.size === 1 && bgs.size === 1) {
      issues.push({
        severity: 'warn',
        code: 'VISUAL_MONOTONY',
        message: `All ${scenes.length} scenes share the same mood ("${[...moods][0]}") and background ("${[...bgs][0]}").`,
        suggestion: 'Vary visual worlds across acts (e.g. photo Ken Burns, WebGL shaders, dark spatial-3d, live browser-tour, background.sequence).',
      });
    }
  }

  // A fast montage is a choice, not a mistake: said once for the whole film.
  if (short.length) {
    issues.push({
      severity: 'warn',
      code: 'NON_SPOKEN_SHORT',
      message: `Scenes without voice under 1.5s: ${short.slice(0, 8).join(', ')}${short.length > 8 ? ` and ${short.length - 8} more` : ''}.`,
      suggestion: 'Right for a fast montage (no more than 3 flashes per second). Otherwise give them 1.5s or more, so the picture can be read.',
    });
  }

  const errorCount = issues.filter((i) => i.severity === 'error').length;
  const warnCount = issues.filter((i) => i.severity === 'warn').length;
  return {
    ok: errorCount === 0,
    sceneCount: (spec.scenes || []).length,
    errorCount,
    warnCount,
    // The length of the video, as the render joins the scenes: each dissolve overlaps two of them.
    totalDurationSec: Number(filmLengthSec(lengths, spec.direction?.defaultTransition as { type?: string; duration?: number } | undefined).toFixed(2)),
    issues,
  };
}
