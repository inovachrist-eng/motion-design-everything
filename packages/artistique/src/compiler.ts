import { renderAquiOverlayRuntimeHtml, type TextOverlaySpec } from './aqui-styles.ts';
import { pathToFileURL } from 'node:url';
import {
  buildArchetypeRuntimeJs,
  EDITORIAL_TECH_CSS,
  renderArchetypeHtml,
} from './archetypes.ts';
import { buildBackgroundRuntimeJs, renderDynamicBackgroundHtml } from './backgrounds.ts';
import { renderSmartIcon } from './brand-icons.ts';
import {
  buildDiagramRuntimeJs,
  renderComparisonArenaHtml,
  renderCycleLoopHtml,
  renderFlowDiagramHtml,
  renderTimelineRailHtml,
} from './diagrams.ts';
import { compileCompositionHtml } from './scene-graph.ts';
import { getLayout } from './layout-registry.ts';
import { isDarkSurface } from './contrast-guard.ts';
import { buildResolvedTokens } from './tokens-resolver.ts';
import { formatFrenchTypography as _formatFrenchTypography } from './typography.ts';
import './vector-story.ts';
import './metaphor-diagram.ts';
import './spatial-world-3d.ts';
import { computeConstrainedRevealTimes } from './time-budget.ts';
import {
  buildMotionBlurRuntimeJs,
  buildPhysicsRuntimeJs,
  resolveMotionBlurFlags,
} from './physics.ts';
import { renderCodeSurfaceShell } from './shiki.ts';
import { highlightCodeLine } from './syntax.ts';
import type {
  ArtistiqueFormat,
  ArtistiqueMood,
  ArtistiqueSceneSpec,
  ArtistiqueTheme,
  CharacterRigSpec,
  FontConfigSpec,
  MotionBlurMode,
  PaletteOverrideSpec,
  SceneTimingMetadata,
} from './types.ts';

function regTokensBgHex(mood: ArtistiqueMood, palette?: PaletteOverrideSpec): string {
  return buildResolvedTokens(palette, mood).canvas;
}

/** A scene that brings its own dark background keeps light text, even when the brand canvas is light. */
function hasDarkBackground(bg: ArtistiqueSceneSpec['background']): boolean {
  if (!bg) return false;
  if (typeof bg === 'string') return /^#[0-9a-f]{6}$/i.test(bg) && isDarkSurface(bg);
  if (bg.type === 'sequence') return bg.items.length > 0 && bg.items.every(hasDarkBackground);
  if (bg.type === 'image-kenburns' || bg.type === 'video') return (bg.scrim ?? 0) >= 0.5;
  return Boolean(bg.color) && isDarkSurface(bg.color!);
}

function esc(s: string | undefined): string {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

/**
 * Inserts non-breaking spaces before French high punctuation (?, !, :, ;, »)
 * so punctuation can never be orphaned alone on a new line.
 */
export function formatFrenchTypography(s: string | undefined): string {
  return _formatFrenchTypography(s);
}

function toFileSrc(p?: string): string {
  if (!p) return '';
  if (p.startsWith('http://') || p.startsWith('https://') || p.startsWith('file://') || p.startsWith('data:')) {
    return p;
  }
  return pathToFileURL(p).href;
}

export function getDimensions(format: ArtistiqueFormat | string): { width: number; height: number } {
  if (format === '9:16') return { width: 1080, height: 1920 };
  if (format === '1:1') return { width: 1080, height: 1080 };
  if (format === '16:9') return { width: 1920, height: 1080 };
  const m = /^(\d+(?:\.\d+)?)\s*[:x/]\s*(\d+(?:\.\d+)?)$/.exec(String(format ?? '').trim());
  if (m) {
    const rw = Number(m[1]);
    const rh = Number(m[2]);
    if (Number.isFinite(rw) && Number.isFinite(rh) && rw > 0 && rh > 0) {
      const even = (n: number) => Math.max(2, Math.floor(n / 2) * 2);
      if (rw > rh) return { width: 1920, height: even((1920 * rh) / rw) };
      if (rw < rh) return { width: even((1080 * rw) / rh), height: 1080 };
      return { width: 1080, height: 1080 };
    }
  }
  return { width: 1920, height: 1080 };
}

interface MoodPalette {
  bg: string;
  text: string;
  muted: string;
  card: string;
  badge: string;
  iconBox: string;
  accentText: string;
  accentHex: string;
  stageGradient: string;
  progressTrack: string;
  progressFill: string;
  captionBg: string;
}

function getMoodPalette(mood: ArtistiqueMood): MoodPalette {
  switch (mood) {
    case 'nostalgia-warm':
      return {
        bg: 'bg-[#FAF6EE]',
        text: 'text-[#1C1917]',
        muted: 'text-[#57534E]',
        card: 'bg-[#FFFDF9] border border-[#D6CFC2] shadow-[0_18px_40px_rgba(28,25,23,0.08)]',
        badge: 'bg-[#F3EADF] border border-[#D6CFC2] text-[#78350F]',
        iconBox: 'bg-[#D97706]/12 text-[#B45309] border border-[#D97706]/25',
        accentText: 'text-[#B45309]',
        accentHex: '#B45309',
        stageGradient:
          'radial-gradient(620px circle at 92% 8%, rgba(245,158,11,0.16), transparent 68%), radial-gradient(560px circle at 8% 92%, rgba(234,88,12,0.12), transparent 68%)',
        progressTrack: 'bg-[#1C1917]/10',
        progressFill: 'bg-[#B45309]',
        captionBg: 'bg-[#1C1917]/88 text-[#FAF6EE] border border-white/10',
      };
    case 'oxide-rust':
      return {
        bg: 'bg-[#080B12]',
        text: 'text-[#F8FAFC]',
        muted: 'text-[#CBD5E1]',
        card: 'bg-[#0F172A]/95 border border-[#38BDF8]/25 shadow-[0_20px_50px_rgba(0,0,0,0.55)]',
        badge: 'bg-[#0F172A] border border-[#38BDF8]/35 text-[#7DD3FC]',
        iconBox: 'bg-[#0EA5E9]/18 text-[#38BDF8] border border-[#38BDF8]/35',
        accentText: 'text-[#38BDF8]',
        accentHex: '#38BDF8',
        stageGradient:
          'radial-gradient(680px circle at 90% 10%, rgba(14,165,233,0.18), transparent 65%), radial-gradient(580px circle at 10% 90%, rgba(249,115,22,0.12), transparent 68%)',
        progressTrack: 'bg-white/12',
        progressFill: 'bg-[#38BDF8]',
        captionBg: 'bg-[#0B1120]/92 text-[#F8FAFC] border border-[#38BDF8]/25',
      };
    case 'midnight-blue':
      return {
        bg: 'bg-[#060914]',
        text: 'text-white',
        muted: 'text-[#CBD5E1]',
        card: 'bg-[#0F172A]/94 border border-[#3B82F6]/25 shadow-[0_20px_50px_rgba(0,0,0,0.55)]',
        badge: 'bg-[#111B33] border border-[#3B82F6]/35 text-[#93C5FD]',
        iconBox: 'bg-[#2563EB]/20 text-[#60A5FA] border border-[#3B82F6]/35',
        accentText: 'text-[#60A5FA]',
        accentHex: '#60A5FA',
        stageGradient:
          'radial-gradient(660px circle at 90% 10%, rgba(37,99,235,0.20), transparent 65%), radial-gradient(560px circle at 10% 90%, rgba(16,185,129,0.13), transparent 68%)',
        progressTrack: 'bg-white/12',
        progressFill: 'bg-[#3B82F6]',
        captionBg: 'bg-[#0B1224]/92 text-white border border-[#3B82F6]/25',
      };
    case 'dark-studio':
      return {
        bg: 'bg-[#07090F]',
        text: 'text-white',
        muted: 'text-[#CBD5E1]',
        card: 'bg-[#111827]/94 border border-white/15 shadow-[0_20px_50px_rgba(0,0,0,0.55)]',
        badge: 'bg-[#111827] border border-white/20 text-[#F1F5F9]',
        iconBox: 'bg-[#3B82F6]/18 text-[#60A5FA] border border-[#3B82F6]/35',
        accentText: 'text-[#60A5FA]',
        accentHex: '#60A5FA',
        stageGradient:
          'radial-gradient(640px circle at 90% 10%, rgba(37,99,235,0.18), transparent 65%), radial-gradient(560px circle at 10% 90%, rgba(16,185,129,0.12), transparent 68%)',
        progressTrack: 'bg-white/12',
        progressFill: 'bg-[#3B82F6]',
        captionBg: 'bg-[#111827]/92 text-white border border-white/15',
      };
    case 'mapper-editorial':
      return {
        bg: 'bg-[#F5F5F6]',
        text: 'text-[#0A0A0B]',
        muted: 'text-[#5C5C62]',
        card: 'bg-[#FFFFFF] border border-[#0A0A0B]/10 shadow-[0_10px_30px_rgba(10,10,11,0.06)]',
        badge: 'bg-[#FFFFFF] border border-[#0A0A0B]/12 text-[#0A0A0B]',
        iconBox: 'bg-[#2563EB]/10 text-[#2563EB] border border-[#2563EB]/25',
        accentText: 'text-[#2563EB]',
        accentHex: '#2563EB',
        stageGradient:
          'radial-gradient(640px circle at 92% 8%, rgba(37,99,235,0.08), transparent 66%), radial-gradient(560px circle at 8% 92%, rgba(10,10,11,0.04), transparent 66%)',
        progressTrack: 'bg-[#0A0A0B]/10',
        progressFill: 'bg-[#2563EB]',
        captionBg: 'bg-[#0A0A0B]/92 text-[#F5F5F6] border border-white/10',
      };
    case 'light-editorial':
    default:
      return {
        bg: 'bg-[#FAF7F2]',
        text: 'text-[#141413]',
        muted: 'text-[#57534E]',
        card: 'bg-[#FFFFFF] border border-[#141413]/8 shadow-[0_10px_30px_rgba(20,18,15,0.06)]',
        badge: 'bg-[#FFFFFF] border border-[#141413]/12 text-[#141413]',
        iconBox: 'bg-[#E85D22]/10 text-[#E85D22] border border-[#E85D22]/25',
        accentText: 'text-[#E85D22]',
        accentHex: '#E85D22',
        stageGradient:
          'radial-gradient(640px circle at 92% 8%, rgba(232,93,34,0.08), transparent 66%), radial-gradient(560px circle at 8% 92%, rgba(217,155,38,0.06), transparent 66%)',
        progressTrack: 'bg-[#141413]/10',
        progressFill: 'bg-[#E85D22]',
        captionBg: 'bg-[#1A1918]/92 text-[#F5F2EB] border border-white/10',
      };
  }
}

function renderChartHtml(scene: ArtistiqueSceneSpec, p: MoodPalette): string {
  if (!scene.chart || !scene.chart.points?.length) return '';
  const { type, title, unit = '', points } = scene.chart;
  const maxVal = Math.max(...points.map((pt) => pt.value), 1);

  if (type === 'line') {
    const W = 1200;
    const H = 340;
    const padX = 70;
    const padY = 40;
    const stepX = points.length > 1 ? (W - padX * 2) / (points.length - 1) : 0;
    const coords = points.map((pt, i) => ({
      x: padX + i * stepX,
      y: H - padY - (pt.value / maxVal) * (H - padY * 2),
      pt,
    }));
    const poly = coords.map((c) => `${c.x.toFixed(1)},${c.y.toFixed(1)}`).join(' ');
    const area = `${padX},${H - padY} ${poly} ${coords[coords.length - 1].x.toFixed(1)},${H - padY}`;
    return `<div class="art-card mt-7 p-7 rounded-3xl ${p.card}">
      <div class="flex items-center justify-between mb-4">
        <div class="text-2xl font-bold">${formatFrenchTypography(title)}</div>
        ${unit ? `<span class="font-mono text-lg ${p.muted}">${esc(unit)}</span>` : ''}
      </div>
      <svg data-cue-target="content.line" viewBox="0 0 ${W} ${H}" class="w-full h-[340px] overflow-visible">
        <defs>
          <linearGradient id="chartGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="${p.accentHex}" stop-opacity="0.30" />
            <stop offset="100%" stop-color="${p.accentHex}" stop-opacity="0.0" />
          </linearGradient>
        </defs>
        <polygon points="${area}" fill="url(#chartGrad)" class="art-chart-area" />
        <polyline points="${poly}" fill="none" stroke="${p.accentHex}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" class="art-chart-line" stroke-dasharray="2600" stroke-dashoffset="2600" />
        ${coords
          .map(
            (c, pi) => `<g class="art-chart-dot" data-cue-target="points[${pi}]">
              <circle cx="${c.x.toFixed(1)}" cy="${c.y.toFixed(1)}" r="${c.pt.highlight ? 11 : 7}" fill="${c.pt.highlight ? '#10B981' : p.accentHex}" />
              <text x="${c.x.toFixed(1)}" y="${(c.y - 18).toFixed(1)}" text-anchor="middle" fill="currentColor" font-size="22" font-weight="700">${esc(String(c.pt.value))}${esc(unit)}</text>
              <text x="${c.x.toFixed(1)}" y="${H - 6}" text-anchor="middle" fill="currentColor" opacity="0.65" font-size="20">${esc(c.pt.label)}</text>
            </g>`,
          )
          .join('')}
      </svg>
    </div>`;
  }

  // Diverging bar chart (centered zero axis) when any point value is negative
  const hasNegative = points.some((pt) => Number(pt.value) < 0);
  if (hasNegative) {
    const maxAbs = Math.max(...points.map((pt) => Math.abs(Number(pt.value) || 0)), 1);
    return `<div class="art-card mt-7 p-8 rounded-3xl ${p.card}" data-diverging="true">
      <div class="flex items-center justify-between mb-7">
        <div class="text-2xl font-bold">${formatFrenchTypography(title)}</div>
        ${unit ? `<span class="font-mono text-lg ${p.muted}">${esc(unit)}</span>` : ''}
      </div>
      <div class="flex flex-col gap-6">
        ${points
          .map((pt, idx) => {
            const val = Number(pt.value) || 0;
            const halfPct = Math.max(6, Math.round((Math.abs(val) / maxAbs) * 92));
            const labelStr = `${val > 0 ? '+' : ''}${esc(String(val))}${esc(unit)}`;
            return `<div class="grid grid-cols-12 items-center gap-4" data-cue-target="bars[${idx}]">
              <div class="col-span-2 font-bold text-2xl truncate">${esc(pt.label)}</div>
              <div class="col-span-7 relative h-14 flex items-center">
                <div class="w-1/2 h-full flex justify-end items-center pr-0">
                  ${val < 0 ? `<div class="art-bar h-full rounded-l-xl flex items-center justify-start pl-4 text-white font-mono font-bold text-xl" data-target="${halfPct}%" style="width:0%;background:${p.accentHex};">${labelStr}</div>` : ''}
                </div>
                <div class="w-[3px] h-16 shrink-0 rounded-full" style="background:currentColor;opacity:0.45;"></div>
                <div class="w-1/2 h-full flex justify-start items-center pl-0">
                  ${val >= 0 ? `<div class="art-bar h-full rounded-r-xl bg-[#10B981] flex items-center justify-end pr-4 text-white font-mono font-bold text-xl" data-target="${halfPct}%" style="width:0%;">${labelStr}</div>` : ''}
                </div>
              </div>
              <div class="col-span-3 text-lg font-medium ${p.muted}">${esc(pt.note || '')}</div>
            </div>`;
          })
          .join('')}
        <div class="grid grid-cols-12 items-center">
          <div class="col-span-2"></div>
          <div class="col-span-7 text-center font-mono text-sm font-bold opacity-60">0${esc(unit)}</div>
          <div class="col-span-3"></div>
        </div>
      </div>
    </div>`;
  }

  // Standard positive bar / Timeline chart — readable external labels for short bars (< 24%)
  return `<div class="art-card mt-7 p-7 rounded-3xl ${p.card}">
    <div class="flex items-center justify-between mb-6">
      <div class="text-2xl font-bold">${formatFrenchTypography(title)}</div>
      ${unit ? `<span class="font-mono text-lg ${p.muted}">${esc(unit)}</span>` : ''}
    </div>
    <div class="flex flex-col gap-5">
      ${points
        .map((pt, idx) => {
          const pct = Math.max(4, Math.round((pt.value / maxVal) * 100));
          const barColor = pt.highlight ? 'bg-[#10B981]' : p.progressFill;
          const labelStr = `${esc(String(pt.value))}${esc(unit)}`;
          const outsideLabel = pct < 24;
          return `<div class="flex items-center gap-6" data-cue-target="bars[${idx}]">
            <div class="w-52 shrink-0 font-semibold text-xl truncate">${esc(pt.label)}</div>
            <div class="flex-1 h-11 rounded-xl ${p.progressTrack} overflow-hidden flex items-center">
              <div class="art-bar h-full rounded-xl ${barColor} flex items-center justify-end pr-4 text-white font-mono font-bold text-lg" data-target="${pct}%" style="width:0%">
                ${outsideLabel ? '' : labelStr}
              </div>
              ${outsideLabel ? `<span class="ml-3 font-mono font-bold text-lg ${pt.highlight ? 'text-[#10B981]' : p.accentText}">${labelStr}</span>` : ''}
            </div>
            ${pt.note ? `<div class="w-48 shrink-0 text-base ${p.muted}">${esc(pt.note)}</div>` : ''}
          </div>`;
        })
        .join('')}
    </div>
  </div>`;
}

function renderCodeLines(lines: string[]): string {
  return lines
    .map(
      (l, i) => `<div class="art-code-line flex items-baseline gap-4">
        <span class="w-7 shrink-0 text-right select-none text-sm text-slate-500 font-mono">${i + 1}</span>
        <span class="whitespace-pre">${highlightCodeLine(l)}</span>
      </div>`,
    )
    .join('');
}

/**
 * Compiles one Artistique V5 (compiled film) scene into self-contained HTML:
 * - Zero per-frame SVG feTurbulence / Gaussian blur-3xl overhead (lightweight CSS radial-gradient).
 * - Editorial French typography (`text-wrap: balance`, non-breaking punctuation).
 * - Syntax highlighting + line numbers, readable bar chart labels, intentional browser-tour waypoints.
 * - Voice-beat-synced card reveals and synchronized captions driven by TTS timing metadata.
 */
function collectAquiOverlays(scene: ArtistiqueSceneSpec): TextOverlaySpec[] {
  const direct = Array.isArray(scene.textOverlays) ? (scene.textOverlays as unknown as TextOverlaySpec[]) : [];
  const fromLayers: TextOverlaySpec[] = [];
  for (const layer of scene.layers ?? []) {
    if (layer?.use !== 'text-overlay') continue;
    const p = (layer.props ?? {}) as Record<string, unknown>;
    const timing = layer as { de?: unknown; a?: unknown; from?: unknown; to?: unknown };
    const type = String(p.kind ?? p.type ?? 'keyword_card') as TextOverlaySpec['type'];
    const rawStart = timing.de ?? timing.from ?? p.start;
    const rawEnd = timing.a ?? timing.to ?? p.end;
    const startSec = typeof rawStart === 'number' ? rawStart : 0;
    const endSec = typeof rawEnd === 'number' ? rawEnd : startSec + 2;
    fromLayers.push({
      type,
      startSec,
      endSec,
      ...(typeof p.text === 'string' ? { text: p.text } : {}),
      ...(typeof p.subtitle === 'string' ? { subtitle: p.subtitle } : {}),
      ...(typeof p.icon === 'string' ? { icon: p.icon } : {}),
      ...(Array.isArray(p.words) ? { words: p.words as TextOverlaySpec['words'] } : {}),
    } as TextOverlaySpec);
  }
  return [...direct, ...fromLayers];
}

export function compileSceneHtml(
  scene: ArtistiqueSceneSpec,
  opts: {
    theme: ArtistiqueTheme;
    format: ArtistiqueFormat;
    durationSec: number;
    sceneIndex: number;
    totalScenes: number;
    tailwindCss: string;
    gsapPath: string;
    filmGrain?: number;
    timing?: SceneTimingMetadata;
    captions?: boolean;
    useXfade?: boolean;
    hideFooter?: boolean;
    fonts?: FontConfigSpec;
    palette?: PaletteOverrideSpec;
    safeZone?: { top: number; right: number; bottom: number; left: number };
    motion?: { enterEase?: string; panEase?: string };
    motionBlur?: MotionBlurMode;
    characters?: Record<string, CharacterRigSpec>;
    shikiMap?: Record<string, string>;
    audioRms?: number[];
    fps?: number;
    stylePreset?: string;
  },
): string {
  const { width, height } = getDimensions(opts.format);
  if (scene.composition?.elements?.length) {
    return compileCompositionHtml(
      scene,
      {
        ...scene.composition,
        width: scene.composition.width ?? width,
        height: scene.composition.height ?? height,
      },
      {
        durationSec: opts.durationSec,
        tailwindCss: opts.tailwindCss,
        timing: opts.timing,
        captions: opts.captions,
        palette: opts.palette,
      },
    );
  }
  const mood: ArtistiqueMood = scene.mood || opts.theme;
  const resolvedCanvas = opts.palette?.canvas || '';
  const effectiveMood: ArtistiqueMood =
    mood === 'dark-editorial'
      ? 'dark-studio'
      : mood === 'warm-editorial'
        ? 'nostalgia-warm'
        : resolvedCanvas && !isDarkSurface(resolvedCanvas) && !hasDarkBackground(scene.background) && (mood === 'dark-studio' || mood === 'midnight-blue' || mood === 'oxide-rust')
          ? 'light-editorial'
          : mood;
  const brandTokens = buildResolvedTokens(opts.palette, mood);
  // Layouts pick light or dark titles from the canvas: give them the one the viewer sees.
  const onDark = hasDarkBackground(scene.background) && ['dark-studio', 'midnight-blue', 'oxide-rust'].includes(mood);
  const sceneTokens = onDark && !isDarkSurface(brandTokens.canvas) ? { ...brandTokens, canvas: brandTokens.surfaceDark } : brandTokens;
  const p = getMoodPalette(effectiveMood);
  const layout = scene.layout || 'hero';
  const imgSrc = toFileSrc(scene.imagePath);

  const formattedTitle = formatFrenchTypography(scene.title);
  const formattedHighlight = scene.highlight ? formatFrenchTypography(scene.highlight) : '';
  const titleHtml = formattedHighlight
    ? formattedTitle.replace(
        formattedHighlight,
        `<span class="${p.accentText}">${formattedHighlight}</span>`,
      )
    : formattedTitle;

  const badgeHtml = scene.badge
    ? `<div data-cue-target="badge" class="art-item inline-flex items-center gap-3 px-5 py-2 rounded-full text-lg font-semibold tracking-wide ${p.badge}">
         ${scene.badge.icon ? `<span>${renderSmartIcon(scene.badge.icon, { size: 22, color: p.accentHex })}</span>` : ''}
         <span>${esc(scene.badge.text)}</span>
       </div>`
    : '';

  const featuresHtml = scene.features?.length
    ? `<div class="grid ${opts.format === '16:9' ? 'grid-cols-2' : 'grid-cols-1'} gap-5 mt-7">
         ${scene.features
           .map(
             (f) => `<div class="art-card flex items-start gap-4 p-6 rounded-2xl ${p.card}">
               <div class="shrink-0 flex items-center justify-center w-14 h-14 rounded-xl ${p.iconBox}">
                 ${renderSmartIcon(f.icon, { size: 28, color: p.accentHex })}
               </div>
               <div>
                 <div class="text-2xl font-bold leading-snug">${formatFrenchTypography(f.label)}</div>
                 ${f.detail ? `<div class="mt-1 text-lg ${p.muted}">${formatFrenchTypography(f.detail)}</div>` : ''}
               </div>
             </div>`,
           )
           .join('')}
       </div>`
    : '';

  const statsCols = scene.stats?.length
    ? opts.format === '16:9'
      ? Math.min(4, Math.max(1, scene.stats.length))
      : Math.min(2, scene.stats.length)
    : 4;
  const statsHtml = scene.stats?.length
    ? `<div class="grid gap-6 mt-8" style="grid-template-columns:repeat(${statsCols}, minmax(0, 1fr));">
         ${scene.stats
           .map((st, idx) => {
             const color =
               st.accent === 'emerald'
                 ? 'text-[#10B981]'
                 : st.accent === 'amber'
                   ? 'text-[#D97706]'
                   : st.accent === 'blue'
                     ? p.accentText
                     : p.text;
             const labelColor = isDarkSurface(resolvedCanvas || '#F4EFE6') ? p.muted : 'text-[#3A3730]';
             return `<div data-cue-target="items[${idx}]" class="art-card p-8 rounded-2xl ${p.card}">
               ${st.icon ? `<div class="mb-4 ${color}">${renderSmartIcon(st.icon, { size: 32, color: 'currentColor' })}</div>` : ''}
               <div class="text-5xl font-extrabold tracking-tight ${color}">${esc(st.value)}</div>
               <div class="mt-3 text-xl font-semibold leading-snug ${labelColor}">${formatFrenchTypography(st.label)}</div>
             </div>`;
           })
           .join('')}
       </div>`
    : '';

  const shikiCode = opts.shikiMap?.[`${scene.id}:code`];
  const shikiBefore = opts.shikiMap?.[`${scene.id}:before`];
  const shikiAfter = opts.shikiMap?.[`${scene.id}:after`];
  const shikiFlow = opts.shikiMap?.[`${scene.id}:flow`];

  const codeHtml = scene.code
    ? `<div class="mt-7 text-left">${renderCodeSurfaceShell(
        shikiCode || renderCodeLines(scene.code.lines),
        {
          filename: scene.code.filename,
          badge: scene.code.badge,
          badgeVariant: 'success',
          iconHtml: renderSmartIcon(
            scene.code.filename.endsWith('.rs')
              ? 'rust'
              : scene.code.filename.endsWith('.php')
                ? 'php'
                : 'terminal',
            { size: 18, color: '#38BDF8' },
          ),
        },
      )}</div>`
    : '';

  const codeDiffHtml = scene.codeDiff
    ? `<div class="grid grid-cols-2 gap-6 mt-7 text-left">
         <div class="art-card overflow-hidden rounded-[14px] border border-[#E8E2D8] bg-[#FFFFFF] text-[#141413] shadow-[0_10px_30px_rgba(20,18,15,0.06)]">
           <div class="flex items-center justify-between gap-3 border-b border-[#E8E2D8] bg-[#F5F2EB] px-4 py-2.5">
             <div class="flex items-center gap-2.5 min-w-0">
               ${renderSmartIcon(scene.codeDiff.beforeLabel.toLowerCase().includes('php') ? 'php' : scene.codeDiff.beforeLabel.toLowerCase().includes('ts') ? 'typescript' : 'code', { size: 18 })}
               <span class="truncate font-mono text-sm font-semibold text-[#141413]">${esc(scene.codeDiff.beforeLabel)}</span>
             </div>
             <span class="shrink-0 px-2.5 py-0.5 rounded-md border text-[11px] font-mono font-bold uppercase tracking-wider bg-[#DC2626]/12 text-[#DC2626] border-[#DC2626]/30">LEGACY</span>
           </div>
           <div class="py-3.5 px-1 overflow-hidden">${shikiBefore || renderCodeLines(scene.codeDiff.beforeLines)}</div>
         </div>
         ${renderCodeSurfaceShell(shikiAfter || renderCodeLines(scene.codeDiff.afterLines), {
           filename: scene.codeDiff.afterLabel,
           badge: 'CIBLE',
           badgeVariant: 'success',
           iconHtml: renderSmartIcon(
             scene.codeDiff.afterLabel.toLowerCase().includes('rust') ? 'rust' : 'code',
             { size: 18, color: '#E85D22' },
           ),
         })}
       </div>`
    : '';

  const ctaHtml = scene.cta
    ? `<div class="art-card mt-9 inline-flex flex-col gap-2 px-9 py-6 rounded-2xl bg-[#0A0A0B] text-white shadow-2xl border border-white/10">
         <div class="flex items-center gap-3 font-mono text-3xl font-bold text-[#34D399]">
           ${renderSmartIcon('rocket', { size: 30, color: '#34D399' })}
           <span>${esc(scene.cta.command)}</span>
         </div>
         ${scene.cta.note ? `<div class="text-lg text-[#9CA3AF]">${formatFrenchTypography(scene.cta.note)}</div>` : ''}
       </div>`
    : '';

  const chartHtml = renderChartHtml(scene, p);

  let bodyContent = '';
  if (layout === 'cinema-title') {
    bodyContent = `
      ${
        imgSrc && !scene.background
          ? `<div class="absolute inset-0 z-0 overflow-hidden pointer-events-none">
               <img src="${imgSrc}" class="art-kenburns w-full h-full object-cover opacity-35 scale-105" />
               <div class="absolute inset-0 bg-gradient-to-t from-black/85 via-black/45 to-black/30"></div>
             </div>`
          : ''
      }
      <div class="relative z-20 flex flex-col items-center justify-center text-center max-w-5xl mx-auto px-12 text-white">
        ${badgeHtml}
        <h1 class="art-item mt-7 text-7xl font-extrabold tracking-tight leading-[1.06]" style="text-wrap:balance">${titleHtml}</h1>
        ${scene.subtitle ? `<p class="art-item mt-5 text-3xl leading-relaxed max-w-4xl ${imgSrc ? 'text-white/85' : p.muted}" style="text-wrap:balance">${formatFrenchTypography(scene.subtitle)}</p>` : ''}
      </div>`;
  } else if (layout === 'browser-tour') {
    bodyContent = `
      <div class="relative z-10 grid grid-cols-12 gap-10 items-center w-full max-w-[1720px] mx-auto">
        <div class="col-span-5">
          ${badgeHtml}
          <h1 class="art-item mt-5 text-6xl font-extrabold tracking-tight leading-[1.08]" style="text-wrap:balance">${titleHtml}</h1>
          ${scene.subtitle ? `<p class="art-item mt-5 text-2xl leading-relaxed ${p.muted}" style="text-wrap:balance">${formatFrenchTypography(scene.subtitle)}</p>` : ''}
        </div>
        <div class="col-span-7 perspective-[1600px]">
          <div class="art-browser-3d rounded-3xl overflow-hidden border border-black/15 shadow-[0_32px_80px_rgba(0,0,0,0.24)] bg-[#0F172A] transform-3d">
            <div class="flex items-center gap-3 px-5 py-3.5 bg-[#1E293B] border-b border-white/10">
              <span class="w-3.5 h-3.5 rounded-full bg-rose-400"></span>
              <span class="w-3.5 h-3.5 rounded-full bg-amber-400"></span>
              <span class="w-3.5 h-3.5 rounded-full bg-emerald-400"></span>
              <div class="ml-4 flex-1 px-4 py-1 rounded-lg bg-black/30 font-mono text-sm text-slate-300 truncate">${esc(scene.browserUrl || 'https://tailwindcss.com')}</div>
            </div>
            <div class="relative h-[560px] overflow-hidden bg-white">
              ${
                imgSrc
                  ? `<img src="${imgSrc}" class="art-browser-scroll w-full object-cover object-top" />`
                  : `<div class="flex items-center justify-center h-full text-slate-400 font-mono text-xl">Live Web Capture</div>`
              }
            </div>
          </div>
        </div>
      </div>`;
  } else if (layout === 'split-story') {
    bodyContent = `
      <div class="relative z-10 grid grid-cols-12 gap-12 items-center w-full max-w-[1720px] mx-auto">
        <div class="col-span-6">
          ${badgeHtml}
          <h1 class="art-item mt-5 text-6xl font-extrabold tracking-tight leading-[1.08]" style="text-wrap:balance">${titleHtml}</h1>
          ${scene.subtitle ? `<p class="art-item mt-5 text-2xl leading-relaxed ${p.muted}">${formatFrenchTypography(scene.subtitle)}</p>` : ''}
          ${featuresHtml}
        </div>
        <div class="col-span-6">
          <div class="art-card rounded-3xl overflow-hidden shadow-2xl border border-black/10 h-[580px] bg-black/5" style="backface-visibility:hidden;">
            ${
              imgSrc
                ? `<img src="${imgSrc}" class="art-kenburns w-full h-full object-cover" style="backface-visibility:hidden;will-change:transform;" />`
                : `<div class="flex items-center justify-center h-full ${p.muted} font-mono text-2xl">${esc(scene.act || 'DOCUMENTARY')}</div>`
            }
          </div>
        </div>
      </div>`;
  } else if (layout === 'quote-cinema' && scene.quote) {
    bodyContent = `
      <div class="relative z-10 max-w-5xl mx-auto text-center px-10">
        ${badgeHtml}
        <div class="art-item mt-9 text-5xl font-extrabold leading-[1.2] tracking-tight" style="text-wrap:balance">
          &laquo;&nbsp;${formatFrenchTypography(scene.quote.text)}&nbsp;&raquo;
        </div>
        <div class="art-card mt-9 inline-flex items-center gap-4 px-7 py-4 rounded-2xl ${p.card}">
          <div class="text-left">
            <div class="text-2xl font-bold ${p.accentText}">${esc(scene.quote.author)}</div>
            <div class="text-lg ${p.muted}">${esc(scene.quote.role || '')}${scene.quote.year ? ` • ${esc(scene.quote.year)}` : ''}</div>
          </div>
        </div>
      </div>`;
  } else if (layout === 'collage-nostalgia' && scene.collage?.length) {
    bodyContent = `
      <div class="relative z-10 w-full max-w-[1680px] mx-auto">
        ${badgeHtml}
        <h1 class="art-item mt-5 text-6xl font-extrabold tracking-tight leading-[1.08]" style="text-wrap:balance">${titleHtml}</h1>
        ${scene.subtitle ? `<p class="art-item mt-4 text-2xl ${p.muted} max-w-4xl">${formatFrenchTypography(scene.subtitle)}</p>` : ''}
        <div class="grid grid-cols-3 gap-7 mt-9 perspective-[1600px]">
          ${scene.collage
            .map(
              (c, idx) => `<div class="art-card art-collage-card rounded-3xl overflow-hidden ${p.card}" data-idx="${idx}">
                ${
                  c.imagePath
                    ? `<div class="h-52 overflow-hidden"><img src="${toFileSrc(c.imagePath)}" class="w-full h-full object-cover" /></div>`
                    : `<div class="h-28 flex items-center justify-center bg-gradient-to-br from-amber-500/20 to-blue-500/20 font-mono text-4xl font-black ${p.accentText}">${esc(c.year)}</div>`
                }
                <div class="p-6">
                  <div class="font-mono text-sm font-bold uppercase tracking-widest ${p.accentText}">${esc(c.year)}</div>
                  <div class="mt-1 text-2xl font-bold">${formatFrenchTypography(c.title)}</div>
                  ${c.subtitle ? `<div class="mt-2 text-lg ${p.muted}">${formatFrenchTypography(c.subtitle)}</div>` : ''}
                </div>
              </div>`,
            )
            .join('')}
        </div>
      </div>`;
  } else if (layout === 'flow-diagram' && scene.flowDiagram) {
    bodyContent = `
      <div class="relative z-10 max-w-[1680px] w-full mx-auto">
        ${badgeHtml}
        <h1 class="art-item mt-4 text-6xl font-extrabold tracking-tight leading-[1.07]" style="text-wrap:balance">${titleHtml}</h1>
        ${scene.subtitle ? `<p class="art-item mt-3 text-2xl ${p.muted}">${formatFrenchTypography(scene.subtitle)}</p>` : ''}
        ${renderFlowDiagramHtml(scene.flowDiagram, { accentHex: p.accentHex, targetCodeHtml: shikiFlow })}
      </div>`;
  } else if (layout === 'cycle-loop' && scene.cycleLoop) {
    bodyContent = `
      <div class="relative z-10 max-w-[1680px] w-full mx-auto text-center">
        ${badgeHtml}
        <h1 class="art-item mt-4 text-6xl font-extrabold tracking-tight leading-[1.07]" style="text-wrap:balance">${titleHtml}</h1>
        ${renderCycleLoopHtml(scene.cycleLoop, p.accentHex)}
      </div>`;
  } else if (layout === 'timeline-rail' && scene.timelineRail) {
    bodyContent = `
      <div class="relative z-10 max-w-[1680px] w-full mx-auto">
        ${badgeHtml}
        <h1 class="art-item mt-5 text-6xl font-extrabold tracking-tight leading-[1.07]" style="text-wrap:balance">${titleHtml}</h1>
        ${scene.subtitle ? `<p class="art-item mt-3 text-2xl ${p.muted}">${formatFrenchTypography(scene.subtitle)}</p>` : ''}
        ${renderTimelineRailHtml(scene.timelineRail, p.accentHex)}
      </div>`;
  } else if (layout === 'comparison-arena' && scene.comparisonArena) {
    bodyContent = `
      <div class="relative z-10 max-w-[1680px] w-full mx-auto text-center">
        ${badgeHtml}
        <h1 class="art-item mt-5 text-6xl font-extrabold tracking-tight leading-[1.07]" style="text-wrap:balance">${titleHtml}</h1>
        ${scene.subtitle ? `<p class="art-item mt-3 text-2xl ${p.muted}">${formatFrenchTypography(scene.subtitle)}</p>` : ''}
        ${renderComparisonArenaHtml(scene.comparisonArena, p.accentHex)}
      </div>`;
  } else if (layout === 'custom-tailwind' && scene.customHtml) {
    bodyContent = `<div class="relative z-10 w-full max-w-[1720px] mx-auto">${scene.customHtml}</div>`;
  } else {
    const reg = getLayout(layout);
    const ctxDark = opts.palette?.cardDark || (mood === 'mapper-editorial' ? '#0A0A0B' : '#1A1918');
    const ctxCanvas = opts.palette?.canvas || (mood === 'mapper-editorial' ? '#F5F5F6' : '#FAF7F2');
    const ctxInk = opts.palette?.ink || (mood === 'mapper-editorial' ? '#0A0A0B' : '#141413');
    const ctxMuted = opts.palette?.muted || (mood === 'mapper-editorial' ? '#5C5C62' : '#57534E');
    if (reg?.renderHtml) {
      const resolvedTokens = sceneTokens;
      bodyContent = reg.renderHtml(scene, {
        accentHex: resolvedTokens.accent,
        darkBg: resolvedTokens.surfaceDark,
        canvasBg: resolvedTokens.canvas,
        inkColor: resolvedTokens.ink,
        mutedColor: resolvedTokens.inkMuted,
        durationSec: opts.durationSec,
        timing: opts.timing,
        characters: opts.characters,
        tokens: resolvedTokens,
      });
    } else {
      const resolvedTokens = sceneTokens;
      const archetypeHtml = renderArchetypeHtml(scene, resolvedTokens.accent, resolvedTokens);
      if (archetypeHtml) {
        bodyContent = archetypeHtml;
      } else {
        bodyContent = `
      <div class="relative z-10 max-w-[1640px] w-full mx-auto">
        ${badgeHtml}
        <h1 data-cue-target="title" class="art-item mt-5 ${opts.format === '16:9' ? 'text-6xl' : 'text-7xl'} font-extrabold tracking-tight leading-[1.07]" style="text-wrap:balance">
          ${titleHtml}
        </h1>
        ${scene.subtitle ? `<p data-cue-target="subtitle" class="art-item mt-4 text-2xl leading-relaxed max-w-5xl ${p.muted}" style="text-wrap:balance">${formatFrenchTypography(scene.subtitle)}</p>` : ''}
        ${featuresHtml}
        ${statsHtml}
        ${codeHtml}
        ${codeDiffHtml}
        ${chartHtml}
        ${ctaHtml}
      </div>`;
      }
    }
  }

  const progressStart = (opts.sceneIndex / opts.totalScenes) * 100;
  const progressEnd = ((opts.sceneIndex + 1) / opts.totalScenes) * 100;
  const showCaptions = opts.captions === true && scene.subtitleStyle !== 'off';
  const sentenceCues = opts.timing?.sentences || [];
  const waypoints = scene.browserWaypoints?.length ? scene.browserWaypoints : [0, -14, -26];
  const bgRendered = renderDynamicBackgroundHtml(
    scene.background ??
      (effectiveMood === 'dark-studio'
        ? { type: 'paper-dot-grid', color: regTokensBgHex(mood, opts.palette) }
        : effectiveMood === 'nostalgia-warm'
          ? { type: 'paper-dot-grid', color: '#ECE3D3' }
          : opts.palette?.canvas
            ? { type: 'paper-dot-grid', color: opts.palette.canvas }
            : undefined),
    effectiveMood,
  );
  const bgRuntimeJs = buildBackgroundRuntimeJs(bgRendered.sequenceMeta, opts.durationSec);
  const camMove = scene.cameraMove || '';
  const blurMode = scene.motionBlur ?? opts.motionBlur ?? 'off';
  const blurFlags = resolveMotionBlurFlags(blurMode, {
    cameraMove: camMove,
    motionVerb: scene.motionVerb,
    layout,
  });
  const diagramRuntimeJs = buildDiagramRuntimeJs(opts.durationSec, blurFlags.ghosting);
  const motionBlurRuntimeJs = buildMotionBlurRuntimeJs({
    flags: blurFlags,
    cameraMove: camMove,
    motionVerb: scene.motionVerb,
  });
  const blurSvgFilterHtml = blurFlags.directional
    ? `<svg width="0" height="0" aria-hidden="true" style="position:absolute;pointer-events:none;"><defs><filter id="mde-motion-blur" x="-15%" y="-15%" width="130%" height="130%"><feGaussianBlur id="mde-blur-node" stdDeviation="0 0" /></filter></defs></svg>`
    : '';
  const archetypeRuntimeJs = buildArchetypeRuntimeJs(opts.durationSec);
  const regTokens = sceneTokens;
  const regRuntime = getLayout(layout)?.runtimeJs?.(scene, {
    accentHex: regTokens.accent,
    darkBg: regTokens.surfaceDark,
    canvasBg: regTokens.canvas,
    inkColor: regTokens.ink,
    mutedColor: regTokens.inkMuted,
    durationSec: opts.durationSec,
    timing: opts.timing,
    characters: opts.characters,
    tokens: regTokens,
  }) || '';
  const hasSpatial3D = layout === 'spatial-3d';
  const hasSpatialWorld = layout === 'spatial-world';
  const enterEase = opts.motion?.enterEase || 'power3.out';
  const isMapper = mood === 'mapper-editorial';
  const artAccent = opts.palette?.accent || p.accentHex;
  const artDark = opts.palette?.cardDark || (isMapper ? '#0A0A0B' : '#1A1918');
  const artCanvas = opts.palette?.canvas || (isMapper ? '#F5F5F6' : '#FAF7F2');
  const artInk = opts.palette?.ink || (isMapper ? '#0A0A0B' : '#141413');
  const artMuted = opts.palette?.muted || (isMapper ? '#5C5C62' : '#57534E');
  const physicsRuntimeJs = buildPhysicsRuntimeJs({
    verb: scene.motionVerb,
    accentHex: artAccent,
    canvasHex: artCanvas,
    durationSec: opts.durationSec,
  });
  const fDisp = opts.fonts?.display || (isMapper ? 'Bricolage Grotesque' : 'Plus Jakarta Sans');
  const fBody = opts.fonts?.body || (isMapper ? 'Plus Jakarta Sans' : 'Inter');
  const fMono = opts.fonts?.mono || 'JetBrains Mono';
  const googleFontsLink =
    opts.fonts?.source === 'system'
      ? ''
      : `<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=${encodeURIComponent(fDisp)}:wght@700;800&family=${encodeURIComponent(fBody)}:wght@400;600;700&family=${encodeURIComponent(fMono)}:wght@400;600;700&display=swap" />`;

  const isLightMood = mood === 'light-editorial' || mood === 'mapper-editorial' || mood === 'nostalgia-warm';
  const bodyBgStyle = isLightMood ? `background:${artCanvas};` : '';
  const bodyInkStyle = isLightMood ? `color:${artInk};` : '';
  return `<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="UTF-8" />
  ${googleFontsLink}
  <script src="${opts.gsapPath}"></script>
  <style>:root{--font-display:'${fDisp}',sans-serif;--font-body:'${fBody}',sans-serif;--font-mono:'${fMono}',monospace;--art-accent:${artAccent};--art-dark:${artDark};--art-canvas:${artCanvas};--art-surface:${opts.palette?.cardLight || '#FFFFFF'};--art-ink:${artInk};--art-ink-on-dark:${opts.palette?.inkOnDark || '#F5F2EB'};--art-muted:${artMuted};}*,*::before,*::after{transition:none !important;animation:none !important;}${opts.tailwindCss}${EDITORIAL_TECH_CSS}</style>
</head>
<body class="m-0 p-0 overflow-hidden ${p.bg} ${p.text}" style="width:${width}px;height:${height}px;${bodyBgStyle}${bodyInkStyle}font-family:var(--font-body),'Inter','Plus Jakarta Sans','Segoe UI',system-ui,sans-serif;">
  ${blurSvgFilterHtml}
  <div class="art-stage relative flex flex-col justify-center w-full h-full ${opts.format === '16:9' ? 'px-24 pb-24 pt-12' : 'px-14 pb-28 pt-16'}">
    ${bgRendered.html}
    ${bodyContent}
    ${renderAquiOverlayRuntimeHtml(
      collectAquiOverlays(scene),
      scene.cutFlash,
      scene.stylePreset ?? opts.stylePreset,
    ).html}

    ${
      showCaptions && sentenceCues.length > 0
        ? `<div id="art-caption-wrap" class="pointer-events-none absolute left-24 right-24 bottom-16 z-25 flex justify-center">
             <div id="art-caption" class="px-6 py-2.5 rounded-2xl text-xl font-medium tracking-tight text-center max-w-4xl shadow-lg ${p.captionBg}" style="opacity:0"></div>
           </div>`
        : ''
    }

    ${
      opts.hideFooter
        ? ''
        : `<!-- Subtle Documentary Chapter & Progress Footer -->
    <div class="absolute left-24 right-24 bottom-7 z-20 flex items-center gap-6">
      <span class="font-mono text-base font-semibold ${p.muted}">${scene.act ? `${esc(scene.act)} • ` : ''}${String(opts.sceneIndex + 1).padStart(2, '0')} / ${String(opts.totalScenes).padStart(2, '0')}</span>
      <div class="flex-1 h-1.5 rounded-full ${p.progressTrack} overflow-hidden">
        <div id="art-progress" class="h-full rounded-full ${p.progressFill}" style="width:${progressStart.toFixed(2)}%"></div>
      </div>
    </div>`
    }
  </div>

  <script>
    // Authored position of every cue target, read BEFORE any tween exists: an SVG
    // transform="translate(x,y)" is GSAP's own y, so animating to y: 0 would erase it.
    const cueRestPose = new Map();
    document.querySelectorAll('[data-cue-target], [data-cue-id]').forEach((el) => {
      cueRestPose.set(el, { y: Number(gsap.getProperty(el, 'y')) || 0, scale: Number(gsap.getProperty(el, 'scaleX')) || 1 });
    });

    const tl = gsap.timeline({ paused: true });
    const dur = ${opts.durationSec.toFixed(4)};
    const cues = ${JSON.stringify(sentenceCues)};
    const waypoints = ${JSON.stringify(waypoints)};

    ${opts.hideFooter ? '' : `tl.to('#art-progress', { width: '${progressEnd.toFixed(2)}%', duration: dur, ease: 'none' }, 0);`}
    tl.from('.art-item', { y: 36, opacity: 0, duration: 0.55, stagger: 0.08, ease: 'power4.out' }, 0.05);

    // Directional spatial camera entrance (skip when spatial-world handles true 6-DOF 3D camera)
    const camMove = ${JSON.stringify(camMove)};
    const isSpatialWorld = ${hasSpatialWorld ? 'true' : 'false'};
    if (!isSpatialWorld) {
      if (camMove === 'pan-up') tl.from('.art-stage > .relative', { y: 90, opacity: 0, duration: 0.7, ease: 'expo.out' }, 0);
      else if (camMove === 'pan-down') tl.from('.art-stage > .relative', { y: -90, opacity: 0, duration: 0.7, ease: 'expo.out' }, 0);
      else if (camMove === 'pan-left') tl.from('.art-stage > .relative', { x: 110, opacity: 0, duration: 0.7, ease: 'expo.out' }, 0);
      else if (camMove === 'pan-right') tl.from('.art-stage > .relative', { x: -110, opacity: 0, duration: 0.7, ease: 'expo.out' }, 0);
      else if (camMove === 'zoom-in') tl.from('.art-stage > .relative', { scale: 0.94, opacity: 0, duration: 0.75, ease: 'power4.out' }, 0);
      else if (camMove === 'zoom-out') tl.from('.art-stage > .relative', { scale: 1.05, opacity: 0, duration: 0.75, ease: 'power4.out' }, 0);
    }

    // Constrained Time-Budgeting Timeline (skip blind card hijack when cues target explicit slots)
    const sceneCues = ${JSON.stringify(scene.cues || scene.beats || [])};
    const wordCues = ${JSON.stringify(opts.timing?.words || [])};
    const enterEase = ${JSON.stringify(enterEase)};
    const hasExplicitTargetedCues = sceneCues.some((c) => Boolean(c.target || c.targetKey));
    window.mdeHasTargetedCues = hasExplicitTargetedCues;
    const cards = Array.from(document.querySelectorAll('.art-card'));
    if (cards.length > 0 && !hasExplicitTargetedCues) {
      const revealPlan = ${JSON.stringify(
        computeConstrainedRevealTimes(
          16,
          opts.durationSec,
          scene.cues || scene.beats || [],
          opts.timing?.words || [],
        ),
      )};
      // Living choreography across 100% of scene duration (44% freeze cap removed in v7.1)
      const maxRevealStart = Math.max(0.2, dur - 0.65);
      function resolveCueTime(cue, fallbackAt) {
        if (cue.atWord && wordCues.length) {
          const needle = String(cue.atWord).toLowerCase();
          const hit = wordCues.find((w) => String(w.text || '').toLowerCase().includes(needle));
          if (hit && typeof hit.startSec === 'number') return Math.min(maxRevealStart, hit.startSec);
        }
        return Math.min(maxRevealStart, Number(cue.atSec ?? fallbackAt));
      }
      if (sceneCues.length >= 2) {
        cards.forEach((card, i) => {
          const cue = sceneCues[Math.min(i, sceneCues.length - 1)];
          const slot = revealPlan[Math.min(i, revealPlan.length - 1)];
          const defaultAt = cards.length === 1 ? 0.18 : 0.18 + (i / (cards.length - 1)) * Math.max(0, maxRevealStart - 0.18);
          const at = Math.max(0.18, resolveCueTime(cue, slot ? slot.atSec : defaultAt));
          const targetEl = (cue.reveal && document.querySelector('[data-cue-id="' + cue.reveal + '"]')) || card;
          tl.from(targetEl, { y: 20, scale: 0.96, opacity: 0, duration: 0.38, ease: enterEase }, at);
          if (cue.action === 'focus' || typeof cue.focus === 'number') {
            const restoreAt = Math.min(Math.max(at + 0.85, dur - 0.65), at + Math.max(1.4, dur * 0.22));
            cards.forEach((other, j) => {
              if (j !== i) {
                tl.to(other, { opacity: 0.45, duration: 0.26, ease: 'power2.out' }, at);
                tl.to(other, { opacity: 1, duration: 0.32, ease: 'power2.out' }, restoreAt);
              }
            });
            tl.to(targetEl, { opacity: 1, scale: 1.02, duration: 0.26, ease: 'power2.out' }, at);
            tl.to(targetEl, { scale: 1, duration: 0.32, ease: 'power2.out' }, restoreAt);
          }
        });
      } else {
        const revealSpan = Math.min(maxRevealStart - 0.18, Math.max(0.6, cards.length * 0.48));
        cards.forEach((card, i) => {
          const at = cards.length === 1 ? 0.18 : 0.18 + (i / (cards.length - 1)) * Math.max(0, revealSpan);
          tl.from(card, { y: 22, scale: 0.96, opacity: 0, duration: 0.38, ease: enterEase }, at);
        });
      }
    }

    // Crisp 2D editorial Browser Tour (zero 3D subpixel shimmering during scroll)
    if (document.querySelector('.art-browser-3d')) {
      tl.fromTo('.art-browser-3d',
        { y: 24, scale: 0.98, opacity: 0 },
        { y: 0, scale: 1, opacity: 1, duration: 0.75, ease: 'power3.out' }, 0.12);
      if (${scene.browserScroll ? 'true' : 'false'} && waypoints.length > 1) {
        const holdStart = dur * 0.30;
        const stepDur = Math.max(0.9, (dur * 0.58) / (waypoints.length - 1));
        for (let w = 1; w < waypoints.length; w++) {
          tl.to('.art-browser-scroll', { yPercent: waypoints[w], duration: stepDur, ease: 'power2.inOut' }, holdStart + (w - 1) * stepDur);
        }
      }
    }

    if (document.querySelector('.art-3d-left')) {
      tl.fromTo('.art-3d-left', { x: -24, opacity: 0 }, { x: 0, opacity: 1, duration: 0.7, ease: 'power3.out' }, 0.2);
    }
    if (document.querySelector('.art-3d-right')) {
      tl.fromTo('.art-3d-right', { x: 24, opacity: 0 }, { x: 0, opacity: 1, duration: 0.7, ease: 'power3.out' }, 0.3);
    }

    if (document.querySelector('.art-kenburns')) {
      tl.fromTo('.art-kenburns', { scale: 1.0 }, { scale: 1.06, duration: dur, ease: 'none' }, 0);
    }

    if (document.querySelector('.art-chart-line')) {
      tl.to('.art-chart-line', { strokeDashoffset: 0, duration: Math.min(2.4, dur * 0.45), ease: 'power2.out' }, 0.35);
      tl.from('.art-chart-dot', { scale: 0, opacity: 0, stagger: 0.12, duration: 0.4, ease: 'back.out(1.7)' }, 0.55);
    }
    document.querySelectorAll('.art-bar').forEach((el, i) => {
      const target = el.getAttribute('data-target') || '50%';
      tl.to(el, { width: target, duration: 0.85, ease: 'power3.out' }, 0.4 + i * 0.15);
    });

    document.querySelectorAll('.art-collage-card').forEach((el, i) => {
      const rot = (i - 1) * 3;
      tl.fromTo(el, { rotateZ: rot * 2, y: 48 }, { rotateZ: rot * 0.4, y: 0, duration: 0.8, ease: 'power3.out' }, 0.25 + i * 0.22);
    });

    // Only apply GSAP exit fade when FFmpeg xfade is disabled (prevents double-fade ghosting)
    if (${opts.useXfade ? 'false' : 'true'}) {
      tl.to('.art-item, .art-card, .art-browser-3d', { opacity: 0, y: -14, duration: 0.30, ease: 'power2.in' }, Math.max(0.6, dur - 0.32));
    }

    const captionEl = document.getElementById('art-caption');
    function updateCaption(t) {
      if (!captionEl || !cues.length) return;
      const active = cues.find((c) => t >= c.startSec && t <= c.endSec + 0.15);
      if (active) {
        captionEl.textContent = active.text;
        captionEl.style.opacity = '1';
      } else {
        captionEl.style.opacity = '0';
      }
    }

    ${bgRuntimeJs}
    ${diagramRuntimeJs}
    ${archetypeRuntimeJs}
    ${physicsRuntimeJs}
    ${motionBlurRuntimeJs}
    ${regRuntime}
    ${renderAquiOverlayRuntimeHtml(
      collectAquiOverlays(scene),
      scene.cutFlash,
      scene.stylePreset ?? opts.stylePreset,
    ).js}

    if (document.querySelectorAll('.art-voxel').length > 0) {
      tl.from('.art-voxel', { y: -90, opacity: 0, duration: 0.45, stagger: 0.12, ease: 'power3.out' }, 0.15);
    }

    window.mdeAudioRms = ${JSON.stringify(opts.audioRms || [])};
    window.mdeFps = ${Number(opts.fps || 24)};
    window.mdeSceneCues = ${JSON.stringify(scene.cues || scene.beats || [])};

    // Execute targeted highlight/focus/zoom cues directly on data-cue-target / data-cue-id elements
    (window.mdeSceneCues || []).forEach((cue) => {
      const sel = cue.target || cue.targetKey || cue.reveal;
      if (!sel) return;
      const safeSel = String(sel).replace(/"/g, '');
      const el =
        document.querySelector('[data-cue-target="' + safeSel + '"]') ||
        document.querySelector('[data-cue-id="' + safeSel + '"]') ||
        document.querySelector('[data-cue-target="' + safeSel.replace(/^content\./, '') + '"]');
      if (!el) return;
      const at = Math.max(0.15, Math.min(dur - 0.45, Number(cue.atSec ?? 0.3)));
      const rest = cueRestPose.get(el) || { y: 0, scale: 1 };
      if (cue.action === 'highlight' || cue.action === 'focus') {
        tl.to(el, { scale: rest.scale * 1.035, duration: 0.32, ease: 'power2.out' }, at);
        tl.to(el, { scale: rest.scale, duration: 0.38, ease: 'power2.inOut' }, Math.min(dur - 0.35, at + 2.2));
      } else if (cue.action === 'zoom' && !isSpatialWorld) {
        tl.to(el, { scale: rest.scale * 1.045, duration: 0.42, ease: 'expo.out' }, at);
        tl.to(el, { scale: rest.scale, duration: 0.55, ease: 'power3.inOut' }, Math.min(dur - 0.4, at + 2.2));
      } else if (cue.action === 'hide') {
        tl.to(el, { opacity: 0.25, duration: 0.3, ease: 'power2.out' }, at);
      } else if (cue.action === 'reveal' && at > 0.35) {
        // Initialize hidden at t=0 to eliminate late fromTo opacity flash (flicker fix)
        gsap.set(el, { opacity: 0, y: rest.y + 20, scale: rest.scale * 0.96 });
        tl.to(el, { opacity: 1, y: rest.y, scale: rest.scale, duration: 0.45, ease: 'expo.out' }, at);
      }
    });

    window.__mdeDisposeScene = () => {
      if (typeof window.__mdeDisposeRive === 'function') { try { window.__mdeDisposeRive(); } catch {} }
      document.querySelectorAll('video').forEach((v) => { try { v.pause(); v.removeAttribute('src'); v.load(); } catch {} });
      document.querySelectorAll('canvas').forEach((c) => {
        try {
          const gl = c.getContext('webgl') || c.getContext('webgl2');
          const ext = gl && gl.getExtension('WEBGL_lose_context');
          if (ext) ext.loseContext();
        } catch {}
      });
    };

    window.seekTo = (t) => {
      tl.time(t, false);
      updateMotionBlur(t);
      updateBackground(t);
      updateDiagrams(t);
      updateArchetypes(t);
      updateMotionVerb(t);
      if (typeof updateKineticText === "function") updateKineticText(t);
      if (typeof updateParallaxStage === "function") updateParallaxStage(t);
      if (typeof updateRiveActors === "function") updateRiveActors(t);
      if (typeof updateCharacterStage === "function") updateCharacterStage(t);
      if (typeof updateVideoOverlay === "function") updateVideoOverlay(t);
      if (typeof updateAquiOverlays === "function") updateAquiOverlays(t);
      if (typeof updateDonutBreakdown === "function") updateDonutBreakdown(t);
      if (typeof updateMetaphorDiagram === "function") updateMetaphorDiagram(t);
      ${hasSpatial3D ? 'if (typeof updateSpatial3D === "function") updateSpatial3D(t);' : ''}
      ${hasSpatialWorld ? 'if (typeof updateSpatialWorld === "function") updateSpatialWorld(t);' : ''}
      updateCaption(t);
    };
    window.seekTo(0);
  </script>
</body>
</html>`;
}
