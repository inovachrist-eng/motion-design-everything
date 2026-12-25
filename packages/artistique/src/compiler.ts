import { pathToFileURL } from 'node:url';
import { renderLucideIcon } from './icons.ts';
import type {
  ArtistiqueFormat,
  ArtistiqueMood,
  ArtistiqueSceneSpec,
  ArtistiqueTheme,
} from './types.ts';

function esc(s: string | undefined): string {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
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
  glowA: string;
  glowB: string;
  progressTrack: string;
  progressFill: string;
}

function getMoodPalette(mood: ArtistiqueMood): MoodPalette {
  switch (mood) {
    case 'nostalgia-warm':
      return {
        bg: 'bg-[#FAF6EE]',
        text: 'text-[#1C1917]',
        muted: 'text-[#57534E]',
        card: 'bg-[#FFFDF9] border border-[#D6CFC2] shadow-[0_24px_60px_rgba(28,25,23,0.09)]',
        badge: 'bg-[#F3EADF] border border-[#D6CFC2] text-[#78350F]',
        iconBox: 'bg-[#D97706]/12 text-[#B45309] border border-[#D97706]/25',
        accentText: 'text-[#B45309]',
        accentHex: '#B45309',
        glowA: 'bg-[#F59E0B]',
        glowB: 'bg-[#EA580C]',
        progressTrack: 'bg-[#1C1917]/10',
        progressFill: 'bg-[#B45309]',
      };
    case 'oxide-rust':
      return {
        bg: 'bg-[#090B12]',
        text: 'text-[#F8FAFC]',
        muted: 'text-[#94A3B8]',
        card: 'bg-[#111624]/95 border border-[#38BDF8]/20 shadow-[0_28px_70px_rgba(0,0,0,0.65)]',
        badge: 'bg-[#0F172A] border border-[#38BDF8]/30 text-[#7DD3FC]',
        iconBox: 'bg-[#0EA5E9]/15 text-[#38BDF8] border border-[#38BDF8]/30',
        accentText: 'text-[#38BDF8]',
        accentHex: '#38BDF8',
        glowA: 'bg-[#0EA5E9]',
        glowB: 'bg-[#F97316]',
        progressTrack: 'bg-white/10',
        progressFill: 'bg-[#38BDF8]',
      };
    case 'midnight-blue':
      return {
        bg: 'bg-[#060914]',
        text: 'text-white',
        muted: 'text-[#94A3B8]',
        card: 'bg-[#0F1629]/90 border border-[#3B82F6]/20 shadow-[0_28px_70px_rgba(0,0,0,0.6)]',
        badge: 'bg-[#111B33] border border-[#3B82F6]/30 text-[#93C5FD]',
        iconBox: 'bg-[#2563EB]/20 text-[#60A5FA] border border-[#3B82F6]/30',
        accentText: 'text-[#60A5FA]',
        accentHex: '#60A5FA',
        glowA: 'bg-[#2563EB]',
        glowB: 'bg-[#10B981]',
        progressTrack: 'bg-white/10',
        progressFill: 'bg-[#3B82F6]',
      };
    case 'dark-studio':
      return {
        bg: 'bg-[#05060A]',
        text: 'text-white',
        muted: 'text-[#9CA3AF]',
        card: 'bg-[#11141E]/90 border border-white/12 shadow-[0_24px_60px_rgba(0,0,0,0.55)]',
        badge: 'bg-[#11141E] border border-white/15 text-[#E5E7EB]',
        iconBox: 'bg-[#3B82F6]/15 text-[#60A5FA] border border-[#3B82F6]/30',
        accentText: 'text-[#3B82F6]',
        accentHex: '#3B82F6',
        glowA: 'bg-[#2563EB]',
        glowB: 'bg-[#10B981]',
        progressTrack: 'bg-white/10',
        progressFill: 'bg-[#2563EB]',
      };
    case 'light-editorial':
    default:
      return {
        bg: 'bg-white',
        text: 'text-[#0A0A0B]',
        muted: 'text-[#52525B]',
        card: 'bg-[#F8FAFC] border border-black/10 shadow-[0_20px_50px_rgba(10,10,11,0.06)]',
        badge: 'bg-[#F4F4F5] border border-black/10 text-[#0A0A0B]',
        iconBox: 'bg-[#2563EB]/10 text-[#2563EB] border border-[#2563EB]/20',
        accentText: 'text-[#2563EB]',
        accentHex: '#2563EB',
        glowA: 'bg-[#2563EB]',
        glowB: 'bg-[#10B981]',
        progressTrack: 'bg-black/10',
        progressFill: 'bg-[#2563EB]',
      };
  }
}

function renderChartHtml(scene: ArtistiqueSceneSpec, p: MoodPalette): string {
  if (!scene.chart || !scene.chart.points?.length) return '';
  const { type, title, unit = '', points } = scene.chart;
  const maxVal = Math.max(...points.map((pt) => pt.value), 1);

  if (type === 'line') {
    const W = 1200;
    const H = 360;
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
    return `<div class="art-card mt-8 p-8 rounded-3xl ${p.card}">
      <div class="flex items-center justify-between mb-4">
        <div class="text-2xl font-bold">${esc(title)}</div>
        ${unit ? `<span class="font-mono text-lg ${p.muted}">${esc(unit)}</span>` : ''}
      </div>
      <svg viewBox="0 0 ${W} ${H}" class="w-full h-[360px] overflow-visible">
        <defs>
          <linearGradient id="chartGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="${p.accentHex}" stop-opacity="0.32" />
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

  // Bar / Timeline chart
  return `<div class="art-card mt-8 p-8 rounded-3xl ${p.card}">
    <div class="flex items-center justify-between mb-6">
      <div class="text-2xl font-bold">${esc(title)}</div>
      ${unit ? `<span class="font-mono text-lg ${p.muted}">${esc(unit)}</span>` : ''}
    </div>
    <div class="flex flex-col gap-5">
      ${points
        .map((pt) => {
          const pct = Math.max(8, Math.round((pt.value / maxVal) * 100));
          const barColor = pt.highlight ? 'bg-[#10B981]' : p.progressFill;
          return `<div class="flex items-center gap-6">
            <div class="w-48 shrink-0 font-semibold text-xl truncate">${esc(pt.label)}</div>
            <div class="flex-1 h-10 rounded-xl ${p.progressTrack} overflow-hidden">
              <div class="art-bar h-full rounded-xl ${barColor} flex items-center justify-end pr-4 text-white font-mono font-bold text-lg" data-target="${pct}%" style="width:0%">
                ${esc(String(pt.value))}${esc(unit)}
              </div>
            </div>
            ${pt.note ? `<div class="w-44 shrink-0 text-base ${p.muted}">${esc(pt.note)}</div>` : ''}
          </div>`;
        })
        .join('')}
    </div>
  </div>`;
}

/**
 * Compiles one Artistique V3/V4 (.mde.json) scene into self-contained HTML using
 * real Tailwind CSS v4 (including 3D transforms), Lucide SVG icons, film grain,
 * and automatic GSAP documentary camera choreography.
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
  },
): string {
  const { width, height } = getDimensions(opts.format);
  const mood: ArtistiqueMood = scene.mood || opts.theme;
  const p = getMoodPalette(mood);
  const layout = scene.layout || 'hero';
  const imgSrc = toFileSrc(scene.imagePath);

  const titleHtml = scene.highlight
    ? esc(scene.title).replace(
        esc(scene.highlight),
        `<span class="${p.accentText}">${esc(scene.highlight)}</span>`,
      )
    : esc(scene.title);

  const badgeHtml = scene.badge
    ? `<div class="art-item inline-flex items-center gap-3 px-5 py-2.5 rounded-full text-xl font-semibold tracking-wide ${p.badge}">
         <span>${renderLucideIcon(scene.badge.icon, 24, p.accentHex)}</span>
         <span>${esc(scene.badge.text)}</span>
       </div>`
    : '';

  const featuresHtml = scene.features?.length
    ? `<div class="grid ${opts.format === '16:9' ? 'grid-cols-2' : 'grid-cols-1'} gap-5 mt-8">
         ${scene.features
           .map(
             (f) => `<div class="art-card flex items-start gap-4 p-6 rounded-2xl ${p.card}">
               <div class="shrink-0 flex items-center justify-center w-14 h-14 rounded-xl ${p.iconBox}">
                 ${renderLucideIcon(f.icon, 28, p.accentHex)}
               </div>
               <div>
                 <div class="text-2xl font-bold leading-snug">${esc(f.label)}</div>
                 ${f.detail ? `<div class="mt-1 text-lg ${p.muted}">${esc(f.detail)}</div>` : ''}
               </div>
             </div>`,
           )
           .join('')}
       </div>`
    : '';

  const statsHtml = scene.stats?.length
    ? `<div class="grid ${opts.format === '16:9' ? 'grid-cols-4' : 'grid-cols-2'} gap-5 mt-8">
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
               <div class="mt-2 text-lg font-medium ${p.muted}">${esc(st.label)}</div>
             </div>`;
           })
           .join('')}
       </div>`
    : '';

  const codeHtml = scene.code
    ? `<div class="art-card mt-8 rounded-2xl bg-[#11131A] border border-white/15 p-7 text-left shadow-2xl">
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
         <div class="font-mono text-2xl leading-relaxed text-[#E5E7EB]">
           ${scene.code.lines.map((l) => `<div class="art-code-line">${esc(l) || '&nbsp;'}</div>`).join('')}
         </div>
       </div>`
    : '';

  const codeDiffHtml = scene.codeDiff
    ? `<div class="grid grid-cols-2 gap-6 mt-8 perspective-[1600px]">
         <div class="art-card art-3d-left rounded-2xl bg-[#181414] border border-rose-500/30 p-7 shadow-2xl">
           <div class="flex items-center justify-between pb-3 mb-4 border-b border-white/10">
             <span class="font-mono text-lg text-rose-400 font-bold">${esc(scene.codeDiff.beforeLabel)}</span>
             <span class="px-3 py-1 rounded-full text-xs font-mono bg-rose-500/20 text-rose-300">AVANT</span>
           </div>
           <div class="font-mono text-xl leading-relaxed text-rose-100/85">
             ${scene.codeDiff.beforeLines.map((l) => `<div class="art-code-line">${esc(l) || '&nbsp;'}</div>`).join('')}
           </div>
         </div>
         <div class="art-card art-3d-right rounded-2xl bg-[#0F172A] border border-emerald-400/35 p-7 shadow-2xl">
           <div class="flex items-center justify-between pb-3 mb-4 border-b border-white/10">
             <span class="font-mono text-lg text-emerald-400 font-bold">${esc(scene.codeDiff.afterLabel)}</span>
             <span class="px-3 py-1 rounded-full text-xs font-mono bg-emerald-500/20 text-emerald-300">APRÈS</span>
           </div>
           <div class="font-mono text-xl leading-relaxed text-emerald-50">
             ${scene.codeDiff.afterLines.map((l) => `<div class="art-code-line">${esc(l) || '&nbsp;'}</div>`).join('')}
           </div>
         </div>
       </div>`
    : '';

  const ctaHtml = scene.cta
    ? `<div class="art-card mt-10 inline-flex flex-col gap-2 px-9 py-6 rounded-2xl bg-[#0A0A0B] text-white shadow-2xl border border-white/10">
         <div class="flex items-center gap-3 font-mono text-3xl font-bold text-[#34D399]">
           ${renderLucideIcon('rocket', 30, '#34D399')}
           <span>${esc(scene.cta.command)}</span>
         </div>
         ${scene.cta.note ? `<div class="text-lg text-[#9CA3AF]">${esc(scene.cta.note)}</div>` : ''}
       </div>`
    : '';

  const chartHtml = renderChartHtml(scene, p);

  // Specialized Documentary Layouts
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
        <h1 class="art-item mt-8 text-8xl font-extrabold tracking-tight leading-[1.03]">${titleHtml}</h1>
        ${scene.subtitle ? `<p class="art-item mt-6 text-3xl leading-relaxed max-w-4xl ${imgSrc ? 'text-white/80' : p.muted}">${esc(scene.subtitle)}</p>` : ''}
      </div>`;
  } else if (layout === 'browser-tour') {
    bodyContent = `
      <div class="relative z-10 grid grid-cols-12 gap-10 items-center w-full max-w-[1720px] mx-auto">
        <div class="col-span-5">
          ${badgeHtml}
          <h1 class="art-item mt-6 text-6xl font-extrabold tracking-tight leading-[1.08]">${titleHtml}</h1>
          ${scene.subtitle ? `<p class="art-item mt-5 text-2xl leading-relaxed ${p.muted}">${esc(scene.subtitle)}</p>` : ''}
        </div>
        <div class="col-span-7 perspective-[1600px]">
          <div class="art-browser-3d rounded-3xl overflow-hidden border border-black/15 shadow-[0_40px_100px_rgba(0,0,0,0.28)] bg-[#0F172A] transform-3d">
            <div class="flex items-center gap-3 px-5 py-3.5 bg-[#1E293B] border-b border-white/10">
              <span class="w-3.5 h-3.5 rounded-full bg-rose-400"></span>
              <span class="w-3.5 h-3.5 rounded-full bg-amber-400"></span>
              <span class="w-3.5 h-3.5 rounded-full bg-emerald-400"></span>
              <div class="ml-4 flex-1 px-4 py-1 rounded-lg bg-black/30 font-mono text-sm text-slate-300 truncate">${esc(scene.browserUrl || 'https://tailwindcss.com')}</div>
            </div>
            <div class="relative h-[580px] overflow-hidden bg-white">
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
          <h1 class="art-item mt-6 text-6xl font-extrabold tracking-tight leading-[1.08]">${titleHtml}</h1>
          ${scene.subtitle ? `<p class="art-item mt-5 text-2xl leading-relaxed ${p.muted}">${esc(scene.subtitle)}</p>` : ''}
          ${featuresHtml}
        </div>
        <div class="col-span-6 perspective-[1600px]">
          <div class="art-card art-3d-right rounded-3xl overflow-hidden shadow-2xl border border-black/10 h-[620px] bg-black/5">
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
        <div class="art-item mt-10 text-6xl font-extrabold leading-[1.18] tracking-tight">
          &laquo; ${esc(scene.quote.text)} &raquo;
        </div>
        <div class="art-card mt-10 inline-flex items-center gap-4 px-7 py-4 rounded-2xl ${p.card}">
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
        <h1 class="art-item mt-5 text-6xl font-extrabold tracking-tight leading-[1.08]">${titleHtml}</h1>
        ${scene.subtitle ? `<p class="art-item mt-4 text-2xl ${p.muted} max-w-4xl">${esc(scene.subtitle)}</p>` : ''}
        <div class="grid grid-cols-3 gap-7 mt-10 perspective-[1600px]">
          ${scene.collage
            .map(
              (c, idx) => `<div class="art-card art-collage-card rounded-3xl overflow-hidden ${p.card}" data-idx="${idx}">
                ${
                  c.imagePath
                    ? `<div class="h-56 overflow-hidden"><img src="${toFileSrc(c.imagePath)}" class="w-full h-full object-cover" /></div>`
                    : `<div class="h-32 flex items-center justify-center bg-gradient-to-br from-amber-500/20 to-blue-500/20 font-mono text-4xl font-black ${p.accentText}">${esc(c.year)}</div>`
                }
                <div class="p-6">
                  <div class="font-mono text-sm font-bold uppercase tracking-widest ${p.accentText}">${esc(c.year)}</div>
                  <div class="mt-1 text-2xl font-bold">${esc(c.title)}</div>
                  ${c.subtitle ? `<div class="mt-2 text-lg ${p.muted}">${esc(c.subtitle)}</div>` : ''}
                </div>
              </div>`,
            )
            .join('')}
        </div>
      </div>`;
  } else if (layout === 'custom-tailwind' && scene.customHtml) {
    bodyContent = `<div class="relative z-10 w-full max-w-[1720px] mx-auto">${scene.customHtml}</div>`;
  } else {
    // Standard enriched layouts (hero, features, stats, code, code-evolution, data-chart, cta)
    bodyContent = `
      <div class="relative z-10 max-w-[1640px] w-full mx-auto">
        ${badgeHtml}
        <h1 class="art-item mt-6 ${opts.format === '16:9' ? 'text-7xl' : 'text-8xl'} font-extrabold tracking-tight leading-[1.06]">
          ${titleHtml}
        </h1>
        ${scene.subtitle ? `<p class="art-item mt-5 text-3xl leading-relaxed max-w-5xl ${p.muted}">${esc(scene.subtitle)}</p>` : ''}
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
  const grainOpacity = opts.filmGrain ?? 0.035;

  return `<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="UTF-8" />
  <script src="${opts.gsapPath}"></script>
  <style>${opts.tailwindCss}</style>
</head>
<body class="m-0 p-0 overflow-hidden ${p.bg} ${p.text}" style="width:${width}px;height:${height}px;font-family:'Segoe UI',system-ui,sans-serif;">
  <div class="art-stage relative flex flex-col justify-center w-full h-full ${opts.format === '16:9' ? 'px-24 py-16' : 'px-14 py-20'}">
    <div class="pointer-events-none absolute -top-40 -right-40 w-[640px] h-[640px] rounded-full opacity-20 blur-3xl ${p.glowA}"></div>
    <div class="pointer-events-none absolute -bottom-40 -left-40 w-[560px] h-[560px] rounded-full opacity-15 blur-3xl ${p.glowB}"></div>

    ${bodyContent}

    <!-- Subtle Documentary Chapter & Progress Footer -->
    <div class="absolute left-24 right-24 bottom-8 z-20 flex items-center gap-6">
      <span class="font-mono text-base font-semibold ${p.muted}">${scene.act ? `${esc(scene.act)} • ` : ''}${String(opts.sceneIndex + 1).padStart(2, '0')} / ${String(opts.totalScenes).padStart(2, '0')}</span>
      <div class="flex-1 h-1.5 rounded-full ${p.progressTrack} overflow-hidden">
        <div id="art-progress" class="h-full rounded-full ${p.progressFill}" style="width:${progressStart.toFixed(2)}%"></div>
      </div>
    </div>

    ${
      grainOpacity > 0
        ? `<svg class="pointer-events-none fixed inset-0 w-full h-full z-30" style="opacity:${grainOpacity}"><filter id="n"><feTurbulence type="fractalNoise" baseFrequency="0.8" numOctaves="2" stitchTiles="stitch"/></filter><rect width="100%" height="100%" filter="url(#n)"/></svg>`
        : ''
    }
  </div>

  <script>
    const tl = gsap.timeline({ paused: true });
    const dur = ${opts.durationSec.toFixed(3)};

    tl.to('#art-progress', { width: '${progressEnd.toFixed(2)}%', duration: dur, ease: 'none' }, 0);
    tl.from('.art-item', { y: 44, opacity: 0, duration: 0.65, stagger: 0.09, ease: 'power4.out' }, 0.05);
    tl.from('.art-card', { y: 40, scale: 0.95, opacity: 0, duration: 0.65, stagger: 0.09, ease: 'power3.out' }, 0.25);

    // 3D Browser Tour smooth orbital camera + vertical auto-scroll
    if (document.querySelector('.art-browser-3d')) {
      tl.fromTo('.art-browser-3d',
        { rotateY: -14, rotateX: 8, scale: 0.92, opacity: 0 },
        { rotateY: -5, rotateX: 3, scale: 1, opacity: 1, duration: 1.1, ease: 'power3.out' }, 0.15);
      tl.to('.art-browser-3d', { rotateY: 4, rotateX: 1, duration: Math.max(1, dur - 1.5), ease: 'sine.inOut' }, 1.25);
      if (${scene.browserScroll ? 'true' : 'false'}) {
        tl.to('.art-browser-scroll', { yPercent: -42, duration: Math.max(2, dur - 1.8), ease: 'sine.inOut' }, 1.2);
      }
    }

    // 3D Split / Code-Diff subtle depth tilt
    if (document.querySelector('.art-3d-left')) {
      tl.fromTo('.art-3d-left', { rotateY: 12, x: -30 }, { rotateY: 3, x: 0, duration: 1.0, ease: 'power3.out' }, 0.2);
    }
    if (document.querySelector('.art-3d-right')) {
      tl.fromTo('.art-3d-right', { rotateY: -12, x: 30 }, { rotateY: -3, x: 0, duration: 1.0, ease: 'power3.out' }, 0.3);
    }

    // Ken Burns documentary slow zoom on photos
    if (document.querySelector('.art-kenburns')) {
      tl.fromTo('.art-kenburns', { scale: 1.02 }, { scale: 1.12, duration: dur, ease: 'none' }, 0);
    }

    // Animated SVG line & bar charts
    if (document.querySelector('.art-chart-line')) {
      tl.to('.art-chart-line', { strokeDashoffset: 0, duration: Math.min(2.4, dur * 0.45), ease: 'power2.out' }, 0.4);
      tl.from('.art-chart-dot', { scale: 0, opacity: 0, stagger: 0.12, duration: 0.4, ease: 'back.out(1.7)' }, 0.6);
    }
    document.querySelectorAll('.art-bar').forEach((el, i) => {
      const target = el.getAttribute('data-target') || '50%';
      tl.to(el, { width: target, duration: 0.9, ease: 'power3.out' }, 0.4 + i * 0.12);
    });

    // Collage 3D nostalgia tilt
    document.querySelectorAll('.art-collage-card').forEach((el, i) => {
      const rot = (i - 1) * 4;
      tl.fromTo(el, { rotateZ: rot * 2, y: 60 }, { rotateZ: rot * 0.5, y: 0, duration: 0.85, ease: 'power3.out' }, 0.25 + i * 0.12);
    });

    // Gentle exit
    tl.to('.art-item, .art-card, .art-browser-3d', { opacity: 0, y: -16, duration: 0.32, ease: 'power2.in' }, Math.max(0.6, dur - 0.35));

    window.seekTo = (t) => tl.time(t, false);
    window.seekTo(0);
  </script>
</body>
</html>`;
}
