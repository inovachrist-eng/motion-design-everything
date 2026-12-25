import { pathToFileURL } from 'node:url';
import { buildBackgroundRuntimeJs, renderDynamicBackgroundHtml } from './backgrounds.ts';
import { renderLucideIcon } from './icons.ts';
import { compileCompositionHtml } from './scene-graph.ts';
import { highlightCodeLine } from './syntax.ts';
import type {
  ArtistiqueFormat,
  ArtistiqueMood,
  ArtistiqueSceneSpec,
  ArtistiqueTheme,
  SceneTimingMetadata,
} from './types.ts';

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
  return esc(s)
    .replace(/\s+([?!:;»])/g, '&nbsp;$1')
    .replace(/(«)\s+/g, '$1&nbsp;');
}

function toFileSrc(p?: string): string {
  if (!p) return '';
  if (p.startsWith('http://') || p.startsWith('https://') || p.startsWith('file://') || p.startsWith('data:')) {
    return p;
  }
  return pathToFileURL(p).href;
}

export function getDimensions(format: ArtistiqueFormat): { width: number; height: number } {
  return format === '9:16' ? { width: 1080, height: 1920 } : { width: 1920, height: 1080 };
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
        bg: 'bg-[#090B12]',
        text: 'text-[#F8FAFC]',
        muted: 'text-[#94A3B8]',
        card: 'bg-[#111624]/95 border border-[#38BDF8]/20 shadow-[0_20px_50px_rgba(0,0,0,0.55)]',
        badge: 'bg-[#0F172A] border border-[#38BDF8]/30 text-[#7DD3FC]',
        iconBox: 'bg-[#0EA5E9]/15 text-[#38BDF8] border border-[#38BDF8]/30',
        accentText: 'text-[#38BDF8]',
        accentHex: '#38BDF8',
        stageGradient:
          'radial-gradient(680px circle at 90% 10%, rgba(14,165,233,0.18), transparent 65%), radial-gradient(580px circle at 10% 90%, rgba(249,115,22,0.12), transparent 68%)',
        progressTrack: 'bg-white/10',
        progressFill: 'bg-[#38BDF8]',
        captionBg: 'bg-[#0B1120]/90 text-[#F8FAFC] border border-[#38BDF8]/25',
      };
    case 'midnight-blue':
      return {
        bg: 'bg-[#060914]',
        text: 'text-white',
        muted: 'text-[#94A3B8]',
        card: 'bg-[#0F1629]/90 border border-[#3B82F6]/20 shadow-[0_20px_50px_rgba(0,0,0,0.55)]',
        badge: 'bg-[#111B33] border border-[#3B82F6]/30 text-[#93C5FD]',
        iconBox: 'bg-[#2563EB]/20 text-[#60A5FA] border border-[#3B82F6]/30',
        accentText: 'text-[#60A5FA]',
        accentHex: '#60A5FA',
        stageGradient:
          'radial-gradient(660px circle at 90% 10%, rgba(37,99,235,0.20), transparent 65%), radial-gradient(560px circle at 10% 90%, rgba(16,185,129,0.13), transparent 68%)',
        progressTrack: 'bg-white/10',
        progressFill: 'bg-[#3B82F6]',
        captionBg: 'bg-[#0B1224]/90 text-white border border-[#3B82F6]/25',
      };
    case 'dark-studio':
      return {
        bg: 'bg-[#05060A]',
        text: 'text-white',
        muted: 'text-[#9CA3AF]',
        card: 'bg-[#11141E]/90 border border-white/12 shadow-[0_20px_50px_rgba(0,0,0,0.5)]',
        badge: 'bg-[#11141E] border border-white/15 text-[#E5E7EB]',
        iconBox: 'bg-[#3B82F6]/15 text-[#60A5FA] border border-[#3B82F6]/30',
        accentText: 'text-[#3B82F6]',
        accentHex: '#3B82F6',
        stageGradient:
          'radial-gradient(640px circle at 90% 10%, rgba(37,99,235,0.18), transparent 65%), radial-gradient(560px circle at 10% 90%, rgba(16,185,129,0.12), transparent 68%)',
        progressTrack: 'bg-white/10',
        progressFill: 'bg-[#2563EB]',
        captionBg: 'bg-[#11141E]/90 text-white border border-white/15',
      };
    case 'light-editorial':
    default:
      return {
        bg: 'bg-white',
        text: 'text-[#0A0A0B]',
        muted: 'text-[#52525B]',
        card: 'bg-[#F8FAFC] border border-black/10 shadow-[0_16px_40px_rgba(10,10,11,0.06)]',
        badge: 'bg-[#F4F4F5] border border-black/10 text-[#0A0A0B]',
        iconBox: 'bg-[#2563EB]/10 text-[#2563EB] border border-[#2563EB]/20',
        accentText: 'text-[#2563EB]',
        accentHex: '#2563EB',
        stageGradient:
          'radial-gradient(640px circle at 92% 8%, rgba(37,99,235,0.11), transparent 66%), radial-gradient(560px circle at 8% 92%, rgba(16,185,129,0.10), transparent 66%)',
        progressTrack: 'bg-black/10',
        progressFill: 'bg-[#2563EB]',
        captionBg: 'bg-[#0A0A0B]/88 text-white border border-white/10',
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
      <svg viewBox="0 0 ${W} ${H}" class="w-full h-[340px] overflow-visible">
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
            (c) => `<g class="art-chart-dot">
              <circle cx="${c.x.toFixed(1)}" cy="${c.y.toFixed(1)}" r="${c.pt.highlight ? 11 : 7}" fill="${c.pt.highlight ? '#10B981' : p.accentHex}" />
              <text x="${c.x.toFixed(1)}" y="${(c.y - 18).toFixed(1)}" text-anchor="middle" fill="currentColor" font-size="22" font-weight="700">${esc(String(c.pt.value))}${esc(unit)}</text>
              <text x="${c.x.toFixed(1)}" y="${H - 6}" text-anchor="middle" fill="currentColor" opacity="0.65" font-size="20">${esc(c.pt.label)}</text>
            </g>`,
          )
          .join('')}
      </svg>
    </div>`;
  }

  // Bar / Timeline chart — readable external labels for short bars (< 24%)
  return `<div class="art-card mt-7 p-7 rounded-3xl ${p.card}">
    <div class="flex items-center justify-between mb-6">
      <div class="text-2xl font-bold">${formatFrenchTypography(title)}</div>
      ${unit ? `<span class="font-mono text-lg ${p.muted}">${esc(unit)}</span>` : ''}
    </div>
    <div class="flex flex-col gap-5">
      ${points
        .map((pt) => {
          const pct = Math.max(4, Math.round((pt.value / maxVal) * 100));
          const barColor = pt.highlight ? 'bg-[#10B981]' : p.progressFill;
          const labelStr = `${esc(String(pt.value))}${esc(unit)}`;
          const outsideLabel = pct < 24;
          return `<div class="flex items-center gap-6">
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
 * Compiles one Artistique V5 (.mde.json) scene into self-contained HTML:
 * - Zero per-frame SVG feTurbulence / Gaussian blur-3xl overhead (lightweight CSS radial-gradient).
 * - Editorial French typography (`text-wrap: balance`, non-breaking punctuation).
 * - Syntax highlighting + line numbers, readable bar chart labels, intentional browser-tour waypoints.
 * - Voice-beat-synced card reveals and synchronized captions driven by TTS timing metadata.
 */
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
      },
    );
  }
  const mood: ArtistiqueMood = scene.mood || opts.theme;
  const p = getMoodPalette(mood);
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
    ? `<div class="art-item inline-flex items-center gap-3 px-5 py-2 rounded-full text-lg font-semibold tracking-wide ${p.badge}">
         <span>${renderLucideIcon(scene.badge.icon, 22, p.accentHex)}</span>
         <span>${esc(scene.badge.text)}</span>
       </div>`
    : '';

  const featuresHtml = scene.features?.length
    ? `<div class="grid ${opts.format === '16:9' ? 'grid-cols-2' : 'grid-cols-1'} gap-5 mt-7">
         ${scene.features
           .map(
             (f) => `<div class="art-card flex items-start gap-4 p-6 rounded-2xl ${p.card}">
               <div class="shrink-0 flex items-center justify-center w-14 h-14 rounded-xl ${p.iconBox}">
                 ${renderLucideIcon(f.icon, 28, p.accentHex)}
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

  const statsHtml = scene.stats?.length
    ? `<div class="grid ${opts.format === '16:9' ? 'grid-cols-4' : 'grid-cols-2'} gap-5 mt-7">
         ${scene.stats
           .map((st) => {
             const color =
               st.accent === 'emerald'
                 ? 'text-[#10B981]'
                 : st.accent === 'amber'
                   ? 'text-[#D97706]'
                   : st.accent === 'blue'
                     ? p.accentText
                     : p.text;
             return `<div class="art-card p-6 rounded-2xl ${p.card}">
               <div class="mb-4 ${color}">${renderLucideIcon(st.icon, 32, 'currentColor')}</div>
               <div class="text-5xl font-extrabold tracking-tight ${color}">${esc(st.value)}</div>
               <div class="mt-2 text-lg font-medium ${p.muted}">${formatFrenchTypography(st.label)}</div>
             </div>`;
           })
           .join('')}
       </div>`
    : '';

  const codeHtml = scene.code
    ? `<div class="art-card mt-7 rounded-2xl bg-[#0D1117] border border-white/15 p-7 text-left shadow-2xl">
         <div class="flex items-center justify-between pb-4 mb-4 border-b border-white/10">
           <div class="flex items-center gap-2.5 text-lg font-mono text-[#9CA3AF]">
             ${renderLucideIcon('terminal', 20, '#38BDF8')}
             <span>${esc(scene.code.filename)}</span>
           </div>
           ${
             scene.code.badge
               ? `<span class="px-3 py-1 rounded-full text-sm font-mono font-bold bg-[#10B981]/15 text-[#34D399] border border-[#10B981]/30">${esc(scene.code.badge)}</span>`
               : ''
           }
         </div>
         <div class="font-mono text-xl leading-relaxed text-[#E5E7EB]">
           ${renderCodeLines(scene.code.lines)}
         </div>
       </div>`
    : '';

  const codeDiffHtml = scene.codeDiff
    ? `<div class="grid grid-cols-2 gap-6 mt-7 perspective-[1600px]">
         <div class="art-card art-3d-left rounded-2xl bg-[#161214] border border-rose-500/30 p-7 shadow-2xl">
           <div class="flex items-center justify-between pb-3 mb-4 border-b border-white/10">
             <span class="font-mono text-lg text-rose-400 font-bold">${esc(scene.codeDiff.beforeLabel)}</span>
             <span class="px-3 py-1 rounded-full text-xs font-mono bg-rose-500/20 text-rose-300">AVANT</span>
           </div>
           <div class="font-mono text-xl leading-relaxed text-rose-100/90">
             ${renderCodeLines(scene.codeDiff.beforeLines)}
           </div>
         </div>
         <div class="art-card art-3d-right rounded-2xl bg-[#0D1424] border border-emerald-400/35 p-7 shadow-2xl">
           <div class="flex items-center justify-between pb-3 mb-4 border-b border-white/10">
             <span class="font-mono text-lg text-emerald-400 font-bold">${esc(scene.codeDiff.afterLabel)}</span>
             <span class="px-3 py-1 rounded-full text-xs font-mono bg-emerald-500/20 text-emerald-300">APRÈS</span>
           </div>
           <div class="font-mono text-xl leading-relaxed text-emerald-50">
             ${renderCodeLines(scene.codeDiff.afterLines)}
           </div>
         </div>
       </div>`
    : '';

  const ctaHtml = scene.cta
    ? `<div class="art-card mt-9 inline-flex flex-col gap-2 px-9 py-6 rounded-2xl bg-[#0A0A0B] text-white shadow-2xl border border-white/10">
         <div class="flex items-center gap-3 font-mono text-3xl font-bold text-[#34D399]">
           ${renderLucideIcon('rocket', 30, '#34D399')}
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
        imgSrc
          ? `<div class="absolute inset-0 overflow-hidden">
               <img src="${imgSrc}" class="art-kenburns w-full h-full object-cover opacity-35 scale-105" />
               <div class="absolute inset-0 bg-gradient-to-t from-black/85 via-black/45 to-black/30"></div>
             </div>`
          : ''
      }
      <div class="relative z-10 flex flex-col items-center justify-center text-center max-w-5xl mx-auto px-12 ${imgSrc ? 'text-white' : ''}">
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
        <div class="col-span-6 perspective-[1600px]">
          <div class="art-card art-3d-right rounded-3xl overflow-hidden shadow-2xl border border-black/10 h-[580px] bg-black/5">
            ${
              imgSrc
                ? `<img src="${imgSrc}" class="art-kenburns w-full h-full object-cover" />`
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
  } else if (layout === 'custom-tailwind' && scene.customHtml) {
    bodyContent = `<div class="relative z-10 w-full max-w-[1720px] mx-auto">${scene.customHtml}</div>`;
  } else {
    bodyContent = `
      <div class="relative z-10 max-w-[1640px] w-full mx-auto">
        ${badgeHtml}
        <h1 class="art-item mt-5 ${opts.format === '16:9' ? 'text-6xl' : 'text-7xl'} font-extrabold tracking-tight leading-[1.07]" style="text-wrap:balance">
          ${titleHtml}
        </h1>
        ${scene.subtitle ? `<p class="art-item mt-4 text-2xl leading-relaxed max-w-5xl ${p.muted}" style="text-wrap:balance">${formatFrenchTypography(scene.subtitle)}</p>` : ''}
        ${featuresHtml}
        ${statsHtml}
        ${codeHtml}
        ${codeDiffHtml}
        ${chartHtml}
        ${ctaHtml}
      </div>`;
  }

  const progressStart = (opts.sceneIndex / opts.totalScenes) * 100;
  const progressEnd = ((opts.sceneIndex + 1) / opts.totalScenes) * 100;
  const showCaptions = opts.captions !== false && scene.subtitleStyle !== 'off';
  const sentenceCues = opts.timing?.sentences || [];
  const waypoints = scene.browserWaypoints?.length ? scene.browserWaypoints : [0, -14, -26];
  const bgRendered = renderDynamicBackgroundHtml(scene.background, mood);
  const bgRuntimeJs = buildBackgroundRuntimeJs(bgRendered.sequenceMeta, opts.durationSec);

  return `<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="UTF-8" />
  <script src="${opts.gsapPath}"></script>
  <style>${opts.tailwindCss}</style>
</head>
<body class="m-0 p-0 overflow-hidden ${p.bg} ${p.text}" style="width:${width}px;height:${height}px;font-family:'Inter','Plus Jakarta Sans','Segoe UI',system-ui,sans-serif;">
  <div class="art-stage relative flex flex-col justify-center w-full h-full ${opts.format === '16:9' ? 'px-24 pb-24 pt-12' : 'px-14 pb-28 pt-16'}">
    ${bgRendered.html}
    ${bodyContent}

    ${
      showCaptions && sentenceCues.length > 0
        ? `<div id="art-caption-wrap" class="pointer-events-none absolute left-24 right-24 bottom-16 z-25 flex justify-center">
             <div id="art-caption" class="px-6 py-2.5 rounded-2xl text-xl font-medium tracking-tight text-center max-w-4xl shadow-lg ${p.captionBg}" style="opacity:0"></div>
           </div>`
        : ''
    }

    <!-- Subtle Documentary Chapter & Progress Footer -->
    <div class="absolute left-24 right-24 bottom-7 z-20 flex items-center gap-6">
      <span class="font-mono text-base font-semibold ${p.muted}">${scene.act ? `${esc(scene.act)} • ` : ''}${String(opts.sceneIndex + 1).padStart(2, '0')} / ${String(opts.totalScenes).padStart(2, '0')}</span>
      <div class="flex-1 h-1.5 rounded-full ${p.progressTrack} overflow-hidden">
        <div id="art-progress" class="h-full rounded-full ${p.progressFill}" style="width:${progressStart.toFixed(2)}%"></div>
      </div>
    </div>
  </div>

  <script>
    const tl = gsap.timeline({ paused: true });
    const dur = ${opts.durationSec.toFixed(4)};
    const cues = ${JSON.stringify(sentenceCues)};
    const waypoints = ${JSON.stringify(waypoints)};

    tl.to('#art-progress', { width: '${progressEnd.toFixed(2)}%', duration: dur, ease: 'none' }, 0);
    tl.from('.art-item', { y: 36, opacity: 0, duration: 0.55, stagger: 0.08, ease: 'power4.out' }, 0.05);

    // Voice-beat-synced card reveals spread across narration window
    const cards = Array.from(document.querySelectorAll('.art-card'));
    if (cards.length > 0) {
      const revealSpan = Math.min(dur * 0.55, Math.max(1.2, cards.length * 1.4));
      cards.forEach((card, i) => {
        const at = cards.length === 1 ? 0.25 : 0.25 + (i / cards.length) * revealSpan;
        tl.from(card, { y: 34, scale: 0.96, opacity: 0, duration: 0.55, ease: 'power3.out' }, at);
      });
    }

    // 3D Browser Tour with intentional scroll waypoints (hold on Hero first)
    if (document.querySelector('.art-browser-3d')) {
      tl.fromTo('.art-browser-3d',
        { rotateY: -12, rotateX: 6, scale: 0.94, opacity: 0 },
        { rotateY: -4, rotateX: 2, scale: 1, opacity: 1, duration: 0.9, ease: 'power3.out' }, 0.12);
      tl.to('.art-browser-3d', { rotateY: 3, rotateX: 1, duration: Math.max(1, dur - 1.2), ease: 'sine.inOut' }, 1.0);
      if (${scene.browserScroll ? 'true' : 'false'} && waypoints.length > 1) {
        const holdStart = dur * 0.30;
        const stepDur = Math.max(0.8, (dur * 0.60) / (waypoints.length - 1));
        for (let w = 1; w < waypoints.length; w++) {
          tl.to('.art-browser-scroll', { yPercent: waypoints[w], duration: stepDur, ease: 'power2.inOut' }, holdStart + (w - 1) * stepDur);
        }
      }
    }

    if (document.querySelector('.art-3d-left')) {
      tl.fromTo('.art-3d-left', { rotateY: 10, x: -24 }, { rotateY: 2, x: 0, duration: 0.85, ease: 'power3.out' }, 0.2);
    }
    if (document.querySelector('.art-3d-right')) {
      tl.fromTo('.art-3d-right', { rotateY: -10, x: 24 }, { rotateY: -2, x: 0, duration: 0.85, ease: 'power3.out' }, 0.35);
    }

    if (document.querySelector('.art-kenburns')) {
      tl.fromTo('.art-kenburns', { scale: 1.02 }, { scale: 1.10, duration: dur, ease: 'none' }, 0);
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

    window.seekTo = (t) => {
      tl.time(t, false);
      updateBackground(t);
      updateCaption(t);
    };
    window.seekTo(0);
  </script>
</body>
</html>`;
}
