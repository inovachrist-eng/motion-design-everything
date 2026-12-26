/**
 * MDE v6.4 Vector Storytelling & Documentary Layouts:
 * - Deterministic viseme lip-sync cues derived from TTS word boundaries (`generateMouthCues`).
 * - Kinetic vector typography layout (`kinetic-text`: word-pop | char-spring | mask-rise | outline-draw).
 * - Hybrid `character-stage` v3: Editorial Flat Vector v3 (`character-editorial-svg.ts`) OR
 *   deterministic Rive WASM actor (`rive-actor.ts`), layered over 3-layer parallax (`parallax-stage.ts`),
 *   with real per-speaker `turnWindows` lip-sync and active-speaker spotlight.
 * - Real B-roll / Archive coexistence layout (`video-overlay-card`: fullscreen | archive-frame).
 * - Animated editorial donut breakdown (`donut-breakdown`) using semantic token roles (zero hardcoded hex).
 */
import { pathToFileURL } from 'node:url';
import {
  buildDialogueTurnWindows,
  renderEditorialCharacterSvg,
} from './character-editorial-svg.ts';
import { buildKinematics2DRuntimeJs } from './kinematics-2d.ts';
import { registerLayout, type LayoutRenderContext } from './layout-registry.ts';
import { buildParallaxRuntimeJs, renderParallaxBackdropHtml } from './parallax-stage.ts';
import { buildRiveActorRuntimeJs, renderRiveActorCanvasHtml } from './rive-actor.ts';
import {
  buildResolvedTokens,
  resolveTokenColor,
  type ResolvedColorTokens,
} from './tokens-resolver.ts';
import type {
  ArtistiqueSceneSpec,
  CharacterExpression,
  CharacterPose,
  CharacterRigSpec,
  KineticTextMode,
  MouthCue,
  MouthViseme,
  TimedCue,
} from './types.ts';

import { formatFrenchTypography } from './typography.ts';

function esc(s: unknown): string {
  return formatFrenchTypography(s);
}

function toMediaSrc(p?: string): string {
  if (!p) return '';
  if (p.startsWith('http://') || p.startsWith('https://') || p.startsWith('file://') || p.startsWith('data:')) {
    return p;
  }
  return pathToFileURL(p).href;
}

function getTokens(ctx: LayoutRenderContext): ResolvedColorTokens {
  return (
    ctx.tokens ||
    buildResolvedTokens({
      canvas: ctx.canvasBg,
      cardDark: ctx.darkBg,
      ink: ctx.inkColor,
      muted: ctx.mutedColor,
      accent: ctx.accentHex,
    })
  );
}

function charToViseme(token: string): MouthViseme {
  const ch = token.toLowerCase();
  if (/[mbp]/.test(ch)) return 'M';
  if (/[ouôö]/.test(ch)) return 'O';
  if (/[aàâä]/.test(ch)) return 'A';
  if (/[eéèêëiyîï]/.test(ch)) return 'E';
  return 'A';
}

export function generateMouthCues(words: TimedCue[], speaker?: string): MouthCue[] {
  const cues: MouthCue[] = [];
  for (const w of words || []) {
    const start = Math.max(0, Number(w.startSec ?? 0));
    const end = Math.max(start + 0.06, Number(w.endSec ?? start + 0.16));
    const text = String(w.text || '').trim();
    if (!text) continue;
    const parts = Math.min(3, Math.max(1, Math.ceil(text.length / 4)));
    const slice = (end - start) / parts;
    for (let i = 0; i < parts; i++) {
      const segStart = Math.floor((i * text.length) / parts);
      const segEnd = Math.max(segStart + 1, Math.floor(((i + 1) * text.length) / parts));
      cues.push({
        startSec: Number((start + i * slice).toFixed(3)),
        endSec: Number((start + (i + 1) * slice).toFixed(3)),
        viseme: charToViseme(text.slice(segStart, segEnd)),
        speaker,
      });
    }
  }
  cues.sort((a, b) => a.startSec - b.startSec);
  return cues;
}

export function renderKineticTextHtml(scene: ArtistiqueSceneSpec, ctx: LayoutRenderContext): string {
  const tokens = getTokens(ctx);
  const mode: KineticTextMode = scene.kineticMode || 'word-pop';
  const title = scene.title || '';
  const sub = scene.subtitle || '';

  if (mode === 'outline-draw') {
    const fontSize = title.length > 26 ? 68 : title.length > 16 ? 88 : 112;
    return `<div class="relative z-10 w-full max-w-[1620px] mx-auto flex flex-col items-center justify-center text-center" data-kinetic-mode="outline-draw">
      ${scene.badge ? `<div data-cue-target="badge" class="art-item mb-6 inline-flex items-center px-5 py-2 rounded-full font-mono text-sm font-bold tracking-widest uppercase border" style="border-color:${tokens.accent};color:${tokens.accent};">${esc(scene.badge.text)}</div>` : ''}
      <svg data-cue-target="title" viewBox="0 0 1600 280" class="w-full h-[280px] overflow-visible">
        <text class="art-kt-outline" x="800" y="175" text-anchor="middle" font-size="${fontSize}" font-weight="900" font-family="var(--font-display), serif" stroke="${tokens.accent}" stroke-width="3.5" fill="transparent" stroke-dasharray="1800" stroke-dashoffset="1800">${esc(title)}</text>
      </svg>
      ${sub ? `<p data-cue-target="subtitle" class="art-item mt-4 text-3xl max-w-4xl leading-relaxed" style="color:${tokens.inkMuted};">${esc(sub)}</p>` : ''}
    </div>`;
  }

  const safeTitle = title.replace(/\s+([?!:;»])/g, '\u00A0$1');
  const units =
    mode === 'char-spring'
      ? [...safeTitle].map((ch) =>
          ch === ' '
            ? `<span class="inline-block w-5">&nbsp;</span>`
            : `<span class="inline-block overflow-hidden align-bottom"><span class="art-kt-unit inline-block will-change-transform">${esc(ch)}</span></span>`,
        )
      : safeTitle
          .split(' ')
          .filter(Boolean)
          .map(
            (w) =>
              `<span class="inline-block overflow-hidden align-bottom mr-5"><span class="art-kt-unit inline-block will-change-transform">${esc(w)}</span></span>`,
          );

  return `<div class="relative z-10 w-full max-w-[1440px] mx-auto flex flex-col items-center justify-center text-center" data-kinetic-mode="${mode}">
    ${scene.badge ? `<div data-cue-target="badge" class="art-item mb-8 inline-flex items-center px-5 py-2 rounded-full font-mono text-sm font-bold tracking-widest uppercase border" style="border-color:${tokens.accent};color:${tokens.accent};">${esc(scene.badge.text)}</div>` : ''}
    <h1 data-cue-target="title" class="text-8xl font-black tracking-tight leading-[1.08]" style="font-family:var(--font-display), serif;color:${tokens.ink};text-wrap:balance;">${units.join('')}</h1>
    ${sub ? `<p data-cue-target="subtitle" class="art-item mt-8 text-3xl max-w-4xl leading-relaxed" style="color:${tokens.inkMuted};">${esc(sub)}</p>` : ''}
  </div>`;
}

export function buildKineticTextRuntimeJs(scene: ArtistiqueSceneSpec, ctx?: LayoutRenderContext): string {
  const mode = JSON.stringify(scene.kineticMode || 'word-pop');
  const accent = JSON.stringify(ctx ? getTokens(ctx).accent : '#C83E2B');
  return `
const mdeKtMode = ${mode};
const mdeKtAccent = ${accent};
function updateKineticText(t) {
  if (mdeKtMode === 'outline-draw') {
    const el = document.querySelector('.art-kt-outline');
    if (!el) return;
    const p = Math.max(0, Math.min(1, (t - 0.1) / 1.4));
    el.setAttribute('stroke-dashoffset', String((1800 * (1 - p)).toFixed(1)));
    const fillAlpha = Math.max(0, Math.min(1, (t - 1.15) / 0.5));
    const fillColor = el.getAttribute('stroke') || mdeKtAccent;
    el.style.fill = fillAlpha > 0.01 ? fillColor : 'transparent';
    el.style.fillOpacity = fillAlpha.toFixed(3);
    return;
  }
  const units = document.querySelectorAll('.art-kt-unit');
  if (!units.length) return;
  const stagger = mdeKtMode === 'char-spring' ? 0.035 : 0.09;
  units.forEach((u, i) => {
    const dt = t - 0.08 - i * stagger;
    if (dt <= 0) {
      u.style.opacity = '0';
      u.style.transform = mdeKtMode === 'mask-rise' ? 'translate3d(0,115%,0)' : 'translate3d(0,42px,0) scale(0.86)';
      return;
    }
    const s = typeof mdeSolveSpring === 'function'
      ? mdeSolveSpring(dt, mdeKtMode === 'char-spring' ? { stiffness: 260, damping: 16, mass: 1 } : { stiffness: 200, damping: 20, mass: 1 })
      : Math.min(1, dt / 0.45);
    u.style.opacity = String(Math.min(1, dt / 0.18).toFixed(3));
    if (mdeKtMode === 'mask-rise') {
      u.style.transform = 'translate3d(0,' + ((1 - s) * 115).toFixed(2) + '%,0)';
    } else {
      u.style.transform = 'translate3d(0,' + ((1 - s) * 38).toFixed(2) + 'px,0) scale(' + (0.86 + s * 0.14).toFixed(4) + ')';
    }
  });
}`;
}

function resolveCharacter(
  key: string,
  ctx: LayoutRenderContext,
  fallbackName = 'Narrateur',
): CharacterRigSpec {
  const found = key ? ctx.characters?.[key] : undefined;
  if (found) {
    return { ...found, id: found.id || key };
  }
  return {
    id: key || 'host',
    name: key || fallbackName,
    renderer: 'editorial-svg',
    skinColor: '#F2C09E',
    paletteRole: 'secondary',
    secondaryRole: 'surfaceDark',
    accentRole: 'accent',
    hairColor: '#1C1917',
    scale: 1,
    hairStyle: 'short',
    glasses: 'none',
    outfit: 'blazer-checked',
    backdrop: 'washi-editorial',
  };
}

function renderActorNode(
  rig: CharacterRigSpec,
  domId: string,
  w: number,
  h: number,
  tokens: ResolvedColorTokens,
  opts?: { propOverride?: CharacterRigSpec['prop']; flipped?: boolean },
): string {
  const isRive =
    (rig.renderer === 'rive' || rig.renderer === 'rive-wasm' || rig.backends?.default === 'rive-wasm') &&
    Boolean(rig.riveSrc || rig.backends?.rive?.riveSrc);
  if (isRive) {
    return renderRiveActorCanvasHtml(
      { ...rig, riveSrc: rig.riveSrc || rig.backends?.rive?.riveSrc, stateMachine: rig.stateMachine || rig.backends?.rive?.stateMachine, artboard: rig.artboard || rig.backends?.rive?.artboard },
      domId,
      w,
      h,
    );
  }
  return renderEditorialCharacterSvg(rig, domId, w, h, tokens, opts);
}

export function renderCharacterStageHtml(scene: ArtistiqueSceneSpec, ctx: LayoutRenderContext): string {
  const tokens = getTokens(ctx);
  const contentBag = (scene.content && typeof scene.content === 'object' ? scene.content : {}) as Record<string, any>;
  const dialogue = Array.isArray(contentBag.dialogue) ? contentBag.dialogue : scene.dialogue || [];
  const speakers = [...new Set(dialogue.map((d: any) => String(d.speaker || '')).filter(Boolean))];
  const key1 = String(contentBag.characterRef || scene.characterRef || speakers[0] || '');
  const key2 = String(contentBag.secondaryCharacterRef || scene.secondaryCharacterRef || (speakers.length >= 2 ? speakers[1] : ''));
  const rig1 = resolveCharacter(key1, ctx, 'Narrateur');
  const rig2 = key2 ? resolveCharacter(key2, ctx, 'Invité') : null;

  const pose: CharacterPose = dialogue?.[0]?.pose || contentBag.pose || scene.pose || 'idle';
  const expression: CharacterExpression = dialogue?.[0]?.expression || contentBag.expression || scene.expression || 'happy';
  const spokenText =
    dialogue?.length
      ? dialogue.map((d: any) => String(d.text || '').trim()).filter(Boolean).join(' ')
      : scene.voiceover || scene.subtitle || '';
  const backdrop = contentBag.backdrop || scene.backdrop || rig1.appearance?.backdrop || rig1.backdrop || 'washi-editorial';
  const backdropHtml = renderParallaxBackdropHtml(backdrop, tokens);
  const isDarkStage = backdrop === 'studio-warm' || backdrop === 'tokyo-skyline';
  const borderCol = isDarkStage ? 'rgba(255,255,255,0.14)' : tokens.connector;

  if (rig2) {
    return `<div class="relative z-10 w-full max-w-[1640px] mx-auto grid grid-cols-12 items-center gap-10" data-character-id="${esc(rig1.id)}" data-character-2-id="${esc(rig2.id)}" data-pose="${pose}" data-expression="${expression}">
      <div class="col-span-7 relative h-[560px] rounded-3xl overflow-hidden border shadow-2xl flex items-end justify-around px-6 pb-2" style="border-color:${borderCol};">
        ${backdropHtml}
        <div class="relative z-10 art-actor-wrap" data-cue-target="character:${esc(rig1.id)}" data-speaker-wrap="${esc(rig1.id)}">${renderActorNode(rig1, 'art-character-rig', 310, 396, tokens, { propOverride: dialogue?.[0]?.prop })}</div>
        <div class="relative z-10 art-actor-wrap" data-cue-target="character:${esc(rig2.id)}" data-speaker-wrap="${esc(rig2.id)}">${renderActorNode(rig2, 'art-character-rig-2', 310, 396, tokens, { propOverride: dialogue?.[1]?.prop, flipped: true })}</div>
      </div>
      <div class="col-span-5">
        <div data-cue-target="badge" class="art-item inline-flex items-center gap-2 px-4 py-1.5 rounded-full font-mono text-xs font-bold uppercase tracking-wider mb-5" style="background:color-mix(in srgb, ${tokens.accent} 14%, transparent);color:${tokens.accent};">${esc(rig1.name)} × ${esc(rig2.name)}</div>
        <h1 data-cue-target="title" class="art-item text-5xl font-black tracking-tight leading-[1.1]" style="font-family:var(--font-display), serif;color:${tokens.ink};">${esc(scene.title)}</h1>
        ${spokenText ? `<div data-cue-target="dialogue[0]" class="art-card mt-6 p-7 rounded-3xl border shadow-lg text-xl leading-relaxed" style="background:${tokens.surface};color:${tokens.ink};border-color:${tokens.connector};">“${esc(spokenText)}”</div>` : ''}
      </div>
    </div>`;
  }

  return `<div class="relative z-10 w-full max-w-[1640px] mx-auto grid grid-cols-12 items-center gap-12" data-character-id="${esc(rig1.id)}" data-pose="${pose}" data-expression="${expression}">
    <div class="col-span-6 relative h-[560px] rounded-3xl overflow-hidden border shadow-2xl flex items-end justify-center pb-1" style="border-color:${borderCol};">
      ${backdropHtml}
      <div class="relative z-10 art-actor-wrap" data-cue-target="character:${esc(rig1.id)}" data-speaker-wrap="${esc(rig1.id)}">${renderActorNode(rig1, 'art-character-rig', Math.round(375 * (rig1.scale ?? 1)), Math.round(480 * (rig1.scale ?? 1)), tokens)}</div>
    </div>
    <div class="col-span-6">
      <div data-cue-target="badge" class="art-item inline-flex items-center gap-2 px-4 py-1.5 rounded-full font-mono text-sm font-bold uppercase tracking-wider mb-5" style="background:color-mix(in srgb, ${tokens.accent} 14%, transparent);color:${tokens.accent};">${esc(rig1.name)}</div>
      <h1 data-cue-target="title" class="art-item text-6xl font-black tracking-tight leading-[1.08]" style="font-family:var(--font-display), serif;color:${tokens.ink};">${esc(scene.title)}</h1>
      ${spokenText ? `<div data-cue-target="dialogue[0]" class="art-card mt-8 p-8 rounded-3xl border shadow-lg text-2xl leading-relaxed" style="background:${tokens.surface};color:${tokens.ink};border-color:${tokens.connector};">“${esc(spokenText)}”</div>` : ''}
    </div>
  </div>`;
}

export function buildCharacterStageRuntimeJs(scene: ArtistiqueSceneSpec, ctx: LayoutRenderContext): string {
  const contentBag = (scene.content && typeof scene.content === 'object' ? scene.content : {}) as Record<string, any>;
  const dialogue = Array.isArray(contentBag.dialogue) ? contentBag.dialogue : scene.dialogue || [];
  const pose = JSON.stringify(contentBag.pose || scene.pose || dialogue?.[0]?.pose || 'wave');
  const mouthCues = generateMouthCues(ctx.timing?.words || [], contentBag.characterRef || scene.characterRef);
  const turns = buildDialogueTurnWindows(dialogue, ctx.durationSec, scene.leadInSec ?? 0.35);
  const parallaxJs = buildParallaxRuntimeJs(ctx.durationSec, scene.cameraMove);
  const riveJs = buildRiveActorRuntimeJs(24);
  const ikJs = buildKinematics2DRuntimeJs();
  return `
${parallaxJs}
${riveJs}
${ikJs}
const mdeCharPose = ${pose};
const mdeMouthCues = ${JSON.stringify(mouthCues)};
const mdeTurnWindows = ${JSON.stringify(turns)};
function cueMatchesSpeaker(c, speakerId) {
  if (!c) return false;
  if (!c.target) return true;
  const t = String(c.target);
  return t === 'character:' + speakerId || t === speakerId;
}
function animateRigEl(rig, t, phaseOffset, pose, isSpeaking) {
  if (!rig) return;
  const speakerId = rig.getAttribute('data-speaker') || '';
  const body = rig.querySelector('.char-body');
  const head = rig.querySelector('.char-head');
  const armL = rig.querySelector('.char-arm-l');
  const armR = rig.querySelector('.char-arm-r');
  const legL = rig.querySelector('.char-leg-l');
  const legR = rig.querySelector('.char-leg-r');
  const eyes = rig.querySelector('.char-eyes');
  const browL = rig.querySelector('.char-brow-l');
  const browR = rig.querySelector('.char-brow-r');

  const entryA = mdeAnticipation(Math.min(1, t / 0.55));
  const breatheTarget = function (ts) {
    return (isSpeaking ? 1.8 : 2.6) * Math.sin(ts * (isSpeaking ? 2.6 : 1.7) + phaseOffset);
  };
  const breathe = breatheTarget(t) * Math.min(1, Math.max(0.25, entryA));
  if (body) body.setAttribute('transform', 'translate(0,' + breathe.toFixed(2) + ')');

  // Filter cues strictly for THIS character (prevents duo simultaneous triggering)
  const sceneCues = (typeof window !== 'undefined' && Array.isArray(window.mdeSceneCues)) ? window.mdeSceneCues : [];
  const activeGestureCue = sceneCues.find((c) => c.trigger && cueMatchesSpeaker(c, speakerId) && t >= Number(c.atSec || 0) && t <= Number(c.atSec || 0) + 1.5);
  let activeAttitude = 'neutral';
  for (let ai = 0; ai < sceneCues.length; ai++) {
    const ac = sceneCues[ai];
    if (ac.attitude && cueMatchesSpeaker(ac, speakerId) && t >= Number(ac.atSec || 0)) {
      activeAttitude = ac.attitude;
    }
  }
  // Real eyebrow & posture response for character attitude (neutral | explain | serious | skeptical)
  if (browL && browR) {
    if (activeAttitude === 'serious') {
      browL.setAttribute('transform', 'translate(0,2) rotate(9,171,89)');
      browR.setAttribute('transform', 'translate(0,2) rotate(-9,199,89)');
    } else if (activeAttitude === 'skeptical') {
      browL.setAttribute('transform', 'translate(0,-3) rotate(-6,171,89)');
      browR.setAttribute('transform', 'translate(0,2) rotate(-6,199,89)');
    } else if (activeAttitude === 'explain') {
      browL.setAttribute('transform', 'translate(0,-2.5)');
      browR.setAttribute('transform', 'translate(0,-2.5)');
    } else {
      browL.setAttribute('transform', '');
      browR.setAttribute('transform', '');
    }
  }

  // Spring-lagged head tilt reacts to speech cadence + active attitude
  const attitudeTilt = activeAttitude === 'skeptical' ? 3.5 : activeAttitude === 'explain' ? -1.8 : 0;
  const headTarget = function (ts) {
    const speakPulse = isSpeaking ? (Math.sin(ts * 3.4 + phaseOffset) * 2.4 + Math.sin(ts * 7.1 + phaseOffset) * 1.1) : Math.sin(ts * 1.2 + phaseOffset) * 1.1;
    return speakPulse + attitudeTilt;
  };
  const headDeg = mdeSpringLag(t, headTarget, 0.16);
  if (head) head.setAttribute('transform', 'rotate(' + headDeg.toFixed(2) + ',184,162)');

  const blinkPhase = (t + phaseOffset) % 3.6;
  if (eyes) eyes.style.transform = blinkPhase > 3.44 ? 'scaleY(0.10)' : 'scaleY(1)';

  const effPose = activeGestureCue ? activeGestureCue.trigger : (t > 1.8 && pose === 'wave' ? 'idle' : pose);
  const gestureEnv = activeGestureCue ? Math.sin(Math.min(1, Math.max(0, (t - Number(activeGestureCue.atSec || 0)) / 1.5)) * Math.PI) : 1;

  // Layer 2: real audio RMS lip-sync when master audio envelope is injected (window.mdeAudioRms)
  const rmsArr = (typeof window !== 'undefined' && Array.isArray(window.mdeAudioRms)) ? window.mdeAudioRms : [];
  const fpsVal = (typeof window !== 'undefined' && Number(window.mdeFps)) ? Number(window.mdeFps) : 24;
  const frameIdx = Math.max(0, Math.min(rmsArr.length - 1, Math.floor(t * fpsVal)));
  const rms = rmsArr.length ? Number(rmsArr[frameIdx] || 0) : -1;

  // 2-Bone IK hand targets for organic shoulder/elbow orientation
  if (effPose === 'wave') {
    const handX = 258 + Math.sin(t * 4.2) * 16;
    const handY = 122 + Math.cos(t * 4.2) * 10 - entryA * 8;
    const ikR = mdeSolve2BoneIK(214, 180, handX, handY, 36, 36, -1);
    const ikL = mdeSolve2BoneIK(152, 180, 134, 240 + mdeSpringLag(t, breatheTarget, 0.18), 36, 36, 1);
    if (armR) armR.setAttribute('transform', 'rotate(' + (ikR.a1Deg * 0.25 * gestureEnv).toFixed(1) + ',214,180)');
    if (armL) armL.setAttribute('transform', 'rotate(' + ((ikL.a1Deg - 108) * 0.22).toFixed(1) + ',152,180)');
  } else if (effPose === 'point') {
    const reach = mdeAnticipation(Math.min(1, t / 0.72));
    const handX = 238 + reach * 34;
    const handY = 172 - reach * 12 + (isSpeaking ? Math.sin(t * 4.8) * 4 : 0);
    const ikR = mdeSolve2BoneIK(214, 180, handX, handY, 36, 36, -1);
    if (armR) armR.setAttribute('transform', 'rotate(' + ((ikR.a1Deg - 10) * 0.35).toFixed(1) + ',214,180)');
    if (armL) armL.setAttribute('transform', 'rotate(' + (4 + mdeSpringLag(t, headTarget, 0.2) * 0.7).toFixed(1) + ',152,180)');
  } else if (effPose === 'nod') {
    if (head) head.setAttribute('transform', 'rotate(' + (headDeg + Math.sin(t * 8.0) * 5.2 * gestureEnv).toFixed(2) + ',184,162)');
  } else if (effPose === 'walk') {
    const sw = Math.sin(t * 5.2) * 14;
    if (legL) legL.setAttribute('transform', 'rotate(' + sw.toFixed(1) + ',168,282)');
    if (legR) legR.setAttribute('transform', 'rotate(' + (-sw).toFixed(1) + ',200,282)');
    if (armL) armL.setAttribute('transform', 'rotate(' + (-sw * 0.65).toFixed(1) + ',152,180)');
    if (armR) armR.setAttribute('transform', 'rotate(' + (sw * 0.65).toFixed(1) + ',214,180)');
  } else if (effPose === 'celebrate') {
    const lift = mdeAnticipation(Math.min(1, t / 0.6));
    const ikL = mdeSolve2BoneIK(152, 180, 114, 128 - lift * 10, 36, 36, 1);
    const ikR = mdeSolve2BoneIK(214, 180, 254, 126 - lift * 10, 36, 36, -1);
    if (armL) armL.setAttribute('transform', 'rotate(' + (16 + (ikL.a1Deg * 0.12)).toFixed(1) + ',152,180)');
    if (armR) armR.setAttribute('transform', 'rotate(' + (-16 + (ikR.a1Deg * 0.12)).toFixed(1) + ',214,180)');
  } else {
    const talkLift = isSpeaking ? Math.max(0, Math.sin(t * 3.1 + phaseOffset)) * 12 : 0;
    const ikR = mdeSolve2BoneIK(214, 180, 238, 228 - talkLift, 36, 36, -1);
    const ikL = mdeSolve2BoneIK(152, 180, 134, 234 + mdeSpringLag(t, breatheTarget, 0.2), 36, 36, 1);
    if (armR) armR.setAttribute('transform', 'rotate(' + ((ikR.a1Deg - 65) * 0.25).toFixed(1) + ',214,180)');
    if (armL) armL.setAttribute('transform', 'rotate(' + ((ikL.a1Deg - 110) * 0.18).toFixed(1) + ',152,180)');
  }

  let active = 'rest';
  if (isSpeaking) {
    if (rms >= 0) {
      if (rms < 0.08) active = 'rest';
      else if (rms < 0.22) active = 'M';
      else if (rms < 0.42) active = 'E';
      else if (rms < 0.65) active = 'A';
      else active = 'O';
    } else if (mdeMouthCues.length) {
      const hit = mdeMouthCues.find((c) => t >= c.startSec && t <= c.endSec);
      if (hit) active = hit.viseme;
    } else if (t > 0.2) {
      const cycle = ['rest', 'A', 'E', 'O', 'M'];
      active = cycle[Math.floor((t + phaseOffset) * 5.2) % cycle.length];
    }
  }
  rig.querySelectorAll('.char-mouth').forEach((m) => {
    m.style.opacity = m.getAttribute('data-viseme') === active ? '1' : '0';
  });
}
function updateCharacterStage(t) {
  const rig1 = document.getElementById('art-character-rig');
  const rig2 = document.getElementById('art-character-rig-2');
  const sp1 = rig1 ? rig1.getAttribute('data-speaker') : '';
  const sp2 = rig2 ? rig2.getAttribute('data-speaker') : '';
  const activeTurn = mdeTurnWindows.length
    ? mdeTurnWindows.find((w) => t >= w.startSec && t < w.endSec) || mdeTurnWindows[0]
    : null;
  const talk1 = !activeTurn || !rig2 || activeTurn.speaker === sp1;
  const talk2 = Boolean(rig2 && activeTurn && activeTurn.speaker === sp2);
  const pose1 = (talk1 && activeTurn && activeTurn.pose) || mdeCharPose;
  const pose2 = (talk2 && activeTurn && activeTurn.pose) || 'idle';

  animateRigEl(rig1, t, 0, pose1, talk1);
  animateRigEl(rig2, t, 1.4, pose2, talk2);

  if (rig1 && rig2) {
    rig1.style.opacity = talk1 ? '1' : '0.78';
    rig2.style.opacity = talk2 ? '1' : '0.78';
  }
}`;
}

export function renderVideoOverlayCardHtml(scene: ArtistiqueSceneSpec, ctx: LayoutRenderContext): string {
  const tokens = getTokens(ctx);
  const data = (scene.content || scene.archetypeData || {}) as Record<string, any>;
  const frameMode = (data.frameMode || data.mode) === 'archive-frame' ? 'archive-frame' : 'fullscreen';
  const videoSrc = toMediaSrc(data.videoSrc || data.src || '');
  const trimStart = Number(data.trimStart ?? 0);
  const playbackRate = Number(data.playbackRate ?? 1);
  const callouts: Array<{ text: string; tone?: string }> = Array.isArray(data.callouts)
    ? data.callouts
    : data.callout
      ? [{ text: String(data.callout), tone: 'accent' }]
      : [];
  const trendLine = data.trendLine === 'down' || data.trendLine === 'up' ? data.trendLine : '';

  const calloutsHtml = callouts
    .map((c, i) => {
      const bg =
        c.tone === 'accent'
          ? tokens.accent
          : c.tone === 'dark'
            ? tokens.surfaceDark
            : c.tone === 'secondary'
              ? tokens.secondary
              : c.tone === 'warning'
                ? tokens.warning
                : tokens.surface;
      const fg = c.tone === 'light' || !c.tone ? tokens.ink : tokens.inkOnDark;
      return `<div class="art-card px-6 py-3 rounded-xl font-bold text-2xl shadow-xl border" data-cue-target="callouts[${i}]" data-callout="${i}" style="background:${bg};color:${fg};border-color:rgba(255,255,255,0.16);">${esc(c.text)}</div>`;
    })
    .join('');

  const trendSvg = trendLine
    ? `<svg data-cue-target="content.trendLine" viewBox="0 0 600 180" class="w-[520px] h-[160px] mt-6 overflow-visible">
        <polyline class="art-vo-trend" points="${trendLine === 'down' ? '20,30 190,85 350,60 560,155' : '20,155 190,115 350,95 560,28'}" fill="none" stroke="${tokens.accent}" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" stroke-dasharray="900" stroke-dashoffset="900" />
      </svg>`
    : '';

  if (frameMode === 'archive-frame') {
    return `<div class="relative z-10 w-full h-full flex flex-col items-center justify-center" data-vo-mode="archive-frame">
      <div class="absolute inset-0 -mx-24 -mt-12 -mb-24" style="background:${tokens.surfaceDark};"></div>
      <div class="relative z-10 w-full max-w-[1360px]">
        <div class="flex items-center justify-between mb-6">
          <div class="art-item flex items-center gap-4">
            ${data.yearBadge ? `<span data-cue-target="badge" class="px-4 py-1.5 rounded-lg font-mono text-xl font-black" style="background:${tokens.accent};color:${tokens.inkOnDark};">${esc(data.yearBadge)}</span>` : ''}
            <h1 data-cue-target="title" class="text-5xl font-black" style="font-family:var(--font-display), serif;color:${tokens.inkOnDark};">${esc(scene.title)}</h1>
          </div>
          ${scene.sourceTag ? `<span data-cue-target="sourceTag" class="font-mono text-sm" style="color:${tokens.connector};">${esc(scene.sourceTag)}</span>` : ''}
        </div>
        <div data-cue-target="content.video" class="relative rounded-2xl p-4" style="background:rgba(0,0,0,0.45);">
          <div class="pointer-events-none absolute -top-2 -left-2 w-12 h-12 border-t-4 border-l-4 rounded-tl-xl" style="border-color:${tokens.accent};"></div>
          <div class="pointer-events-none absolute -bottom-2 -right-2 w-12 h-12 border-b-4 border-r-4 rounded-br-xl" style="border-color:${tokens.accent};"></div>
          ${videoSrc ? `<video class="art-vo-vid w-full h-[540px] object-cover rounded-xl" src="${videoSrc}" preload="auto" muted playsinline data-trim-start="${trimStart}" data-playback-rate="${playbackRate}" data-loop="${data.loop === false ? '0' : '1'}"></video>` : `<div class="w-full h-[540px] rounded-xl flex items-center justify-center font-mono" style="background:rgba(255,255,255,0.06);color:${tokens.connector};">ARCHIVE VIDEO</div>`}
        </div>
        ${calloutsHtml ? `<div class="mt-6 flex flex-wrap gap-4">${calloutsHtml}</div>` : ''}
      </div>
    </div>`;
  }

  return `<div class="relative z-10 w-full h-full flex flex-col justify-end pb-8" data-vo-mode="fullscreen">
    <div data-cue-target="content.video" class="absolute inset-0 -mx-24 -mt-12 -mb-24 overflow-hidden">
      ${videoSrc ? `<video class="art-vo-vid w-full h-full object-cover" src="${videoSrc}" preload="auto" muted playsinline data-trim-start="${trimStart}" data-playback-rate="${playbackRate}" data-loop="${data.loop === false ? '0' : '1'}"></video>` : `<div class="w-full h-full" style="background:${tokens.surfaceDark};"></div>`}
      <div class="absolute inset-0" style="background:linear-gradient(180deg, rgba(17,21,30,0.18) 0%, rgba(17,21,30,0.74) 100%);"></div>
    </div>
    <div class="relative z-10 max-w-[1460px]">
      ${scene.badge ? `<div data-cue-target="badge" class="art-item mb-4 inline-flex items-center px-4 py-1.5 rounded-full font-mono text-sm font-bold" style="background:${tokens.accent};color:${tokens.inkOnDark};">${esc(scene.badge.text)}</div>` : ''}
      <h1 data-cue-target="title" class="art-item text-7xl font-black leading-[1.06]" style="font-family:var(--font-display), serif;color:${tokens.inkOnDark};text-shadow:0 6px 24px rgba(0,0,0,0.5);">${esc(scene.title)}</h1>
      ${scene.subtitle ? `<p data-cue-target="subtitle" class="art-item mt-4 text-3xl max-w-4xl" style="color:${tokens.inkOnDark};opacity:0.92;">${esc(scene.subtitle)}</p>` : ''}
      ${calloutsHtml ? `<div class="mt-6 flex flex-wrap gap-4">${calloutsHtml}</div>` : ''}
      ${trendSvg}
    </div>
  </div>`;
}

export function buildVideoOverlayRuntimeJs(): string {
  return `
function updateVideoOverlay(t) {
  const vid = document.querySelector('.art-vo-vid');
  if (vid && Number.isFinite(vid.duration) && vid.duration > 0) {
    const ts = Number(vid.dataset.trimStart || 0);
    const rate = Number(vid.dataset.playbackRate || 1);
    const doLoop = vid.dataset.loop === '1';
    const rawT = ts + t * rate;
    vid.currentTime = doLoop && rawT > vid.duration + 4.0
      ? (rawT % vid.duration)
      : Math.min(Math.max(0, vid.duration - 0.05), rawT);
  }
  const line = document.querySelector('.art-vo-trend');
  if (line) {
    const p = Math.max(0, Math.min(1, (t - 0.35) / 1.4));
    line.setAttribute('stroke-dashoffset', String((900 * (1 - p)).toFixed(1)));
  }
}`;
}

export function renderDonutBreakdownHtml(scene: ArtistiqueSceneSpec, ctx: LayoutRenderContext): string {
  const tokens = getTokens(ctx);
  const data = (scene.content || scene.archetypeData || {}) as Record<string, any>;
  const segments: Array<{ id?: string; label: string; value: number; color?: string; tone?: string; unit?: string }> =
    Array.isArray(data.segments) && data.segments.length
      ? data.segments
      : [
          { label: 'Banque centrale', value: 41.2, tone: 'ink', unit: '%' },
          { label: 'Banques', value: 17.8, tone: 'accent', unit: '%' },
          { label: 'Assurances', value: 13.5, tone: 'warning', unit: '%' },
          { label: 'Autres détenteurs', value: 27.5, tone: 'secondary', unit: '%' },
        ];
  const fallbackRoles = ['ink', 'accent', 'warning', 'secondary', 'success'] as const;
  const total = Math.max(0.001, segments.reduce((a, s) => a + Number(s.value || 0), 0));
  const r = 148;
  const C = 2 * Math.PI * r;
  let offset = 0;
  const arcsHtml = segments
    .map((seg, i) => {
      const frac = Number(seg.value || 0) / total;
      const len = frac * C;
      const color = resolveTokenColor(seg.tone || seg.color, tokens, fallbackRoles[i % fallbackRoles.length]);
      const html = `<circle class="art-donut-seg" cx="200" cy="200" r="${r}" fill="none" stroke="${color}" stroke-width="58" data-len="${len.toFixed(2)}" data-offset="${(-offset).toFixed(2)}" stroke-dasharray="0 ${C.toFixed(2)}" stroke-dashoffset="${(-offset).toFixed(2)}" transform="rotate(-90 200 200)" />`;
      offset += len;
      return html;
    })
    .join('');

  const legendHtml = segments
    .map((seg, i) => {
      const color = resolveTokenColor(seg.tone || seg.color, tokens, fallbackRoles[i % fallbackRoles.length]);
      return `<div class="art-card flex items-center justify-between px-6 py-4 rounded-2xl border shadow-sm" data-cue-target="segments[${i}]" ${seg.id ? `data-cue-id="${esc(seg.id)}"` : ''} style="background:${tokens.surface};border-color:${tokens.connector};">
        <div class="flex items-center gap-4">
          <span class="w-4 h-4 rounded-full shrink-0" style="background:${color};"></span>
          <span class="text-xl font-bold" style="color:${tokens.ink};">${esc(seg.label)}</span>
        </div>
        <span class="font-mono text-2xl font-black" style="color:${color};">${esc(String(seg.value))}${esc(seg.unit ?? '%')}</span>
      </div>`;
    })
    .join('');

  return `<div class="relative z-10 w-full max-w-[1580px] mx-auto">
    <div class="flex items-end justify-between mb-10">
      <div>
        ${scene.badge ? `<div data-cue-target="badge" class="art-item mb-3 inline-flex px-4 py-1 rounded-full font-mono text-xs font-bold uppercase tracking-widest" style="background:${tokens.accent};color:${tokens.inkOnDark};">${esc(scene.badge.text)}</div>` : ''}
        <h1 data-cue-target="title" class="art-item text-6xl font-black" style="font-family:var(--font-display), serif;color:${tokens.ink};">${esc(scene.title)}</h1>
        ${scene.subtitle ? `<p data-cue-target="subtitle" class="art-item mt-3 text-xl" style="color:${tokens.inkMuted};">${esc(scene.subtitle)}</p>` : ''}
      </div>
      ${data.source ? `<div data-cue-target="sourceTag" class="font-mono text-sm" style="color:${tokens.inkMuted};">${esc(data.source)}</div>` : ''}
    </div>
    <div class="grid grid-cols-12 items-center gap-12">
      <div data-cue-target="content.ring" class="col-span-5 flex items-center justify-center relative">
        <svg viewBox="0 0 400 400" class="w-[410px] h-[410px] overflow-visible">
          <circle cx="200" cy="200" r="${r}" fill="none" stroke="rgba(24,26,32,0.08)" stroke-width="58" />
          ${arcsHtml}
        </svg>
        <div data-cue-target="content.center" class="absolute inset-0 flex flex-col items-center justify-center text-center pointer-events-none">
          <div class="font-mono text-5xl font-black" style="color:${tokens.ink};">${esc(data.centerValue || '100%')}</div>
          ${data.centerLabel ? `<div class="mt-1 text-base font-semibold" style="color:${tokens.inkMuted};">${esc(data.centerLabel)}</div>` : ''}
        </div>
      </div>
      <div class="col-span-7 flex flex-col gap-4">${legendHtml}</div>
    </div>
  </div>`;
}

export function buildDonutBreakdownRuntimeJs(): string {
  return `
function updateDonutBreakdown(t) {
  const segs = document.querySelectorAll('.art-donut-seg');
  if (!segs.length) return;
  const p = Math.max(0, Math.min(1, (t - 0.15) / 1.15));
  const eased = 1 - Math.pow(1 - p, 3);
  const C = 2 * Math.PI * 148;
  segs.forEach((seg) => {
    const targetLen = Number(seg.dataset.len || 0);
    seg.setAttribute('stroke-dasharray', (targetLen * eased).toFixed(2) + ' ' + C.toFixed(2));
  });
}`;
}

registerLayout({
  id: 'kinetic-text',
  family: 'editorial-2d',
  intentTags: ['kinetic', 'typography', 'title', 'ad', 'vector', 'text'],
  description: 'Vector kinetic typography (word-pop, char-spring, mask-rise, outline-draw).',
  requiredFields: ['title'],
  renderHtml: renderKineticTextHtml,
  runtimeJs: (scene, ctx) => buildKineticTextRuntimeJs(scene, ctx),
});

registerLayout({
  id: 'character-stage',
  family: 'editorial-2d',
  intentTags: ['character', 'avatar', 'story', 'dialogue', 'lip-sync', 'vector', 'rive'],
  description: 'Hybrid Editorial Flat Vector v3 + deterministic Rive WASM actor on 3-layer parallax stage.',
  requiredFields: ['title'],
  renderHtml: renderCharacterStageHtml,
  runtimeJs: (scene, ctx) => buildCharacterStageRuntimeJs(scene, ctx),
});

registerLayout({
  id: 'video-overlay-card',
  family: 'cinema-media',
  intentTags: ['video', 'broll', 'archive', 'documentary', 'overlay'],
  description: 'Real B-roll or framed archive video coexisting with editorial vector callouts and trend lines.',
  requiredFields: ['title'],
  renderHtml: renderVideoOverlayCardHtml,
  runtimeJs: () => buildVideoOverlayRuntimeJs(),
});

registerLayout({
  id: 'donut-breakdown',
  family: 'data-viz',
  intentTags: ['donut', 'pie', 'breakdown', 'data', 'chart', 'economy'],
  description: 'Animated SVG donut ring chart with semantic token roles and IBM Plex Mono legend cards.',
  requiredFields: ['title'],
  renderHtml: renderDonutBreakdownHtml,
  runtimeJs: () => buildDonutBreakdownRuntimeJs(),
});
