import { renderLucideIcon } from './icons.ts';
import type { ArtistiqueFormat, ArtistiqueSceneSpec, ArtistiqueTheme } from './types.ts';

function esc(s: string | undefined): string {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

export function getDimensions(format: ArtistiqueFormat): { width: number; height: number } {
  return format === '9:16' ? { width: 1080, height: 1920 } : { width: 1920, height: 1080 };
}

/**
 * Compiles one Artistique scene into clean, self-contained HTML using Tailwind CSS utility classes,
 * real Lucide SVG icons, and automatic GSAP choreography (zero raw CSS/canvas boilerplate).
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
  },
): string {
  const { width, height } = getDimensions(opts.format);
  const isLight = opts.theme === 'light-editorial';

  const bgClass = isLight ? 'bg-white text-[#0A0A0B]' : 'bg-[#05060A] text-white';
  const cardClass = isLight
    ? 'bg-[#F8FAFC] border border-black/10 shadow-[0_20px_50px_rgba(10,10,11,0.06)]'
    : 'bg-[#11141E]/90 border border-white/12 shadow-[0_24px_60px_rgba(0,0,0,0.55)]';
  const mutedClass = isLight ? 'text-[#52525B]' : 'text-[#9CA3AF]';
  const badgeClass = isLight
    ? 'bg-[#F4F4F5] border border-black/10 text-[#0A0A0B]'
    : 'bg-[#11141E] border border-white/15 text-[#E5E7EB]';
  const iconBoxClass = isLight
    ? 'bg-[#2563EB]/10 text-[#2563EB] border border-[#2563EB]/20'
    : 'bg-[#3B82F6]/15 text-[#60A5FA] border border-[#3B82F6]/30';

  const titleHtml = scene.highlight
    ? esc(scene.title).replace(
        esc(scene.highlight),
        `<span class="text-[#2563EB]">${esc(scene.highlight)}</span>`,
      )
    : esc(scene.title);

  const badgeHtml = scene.badge
    ? `<div class="art-item inline-flex items-center gap-3 px-5 py-2.5 rounded-full text-xl font-semibold tracking-wide ${badgeClass}">
         <span class="text-[#2563EB]">${renderLucideIcon(scene.badge.icon, 24, '#2563EB')}</span>
         <span>${esc(scene.badge.text)}</span>
       </div>`
    : '';

  const featuresHtml = scene.features?.length
    ? `<div class="grid ${opts.format === '16:9' ? 'grid-cols-2' : 'grid-cols-1'} gap-5 mt-8">
         ${scene.features
           .map(
             (f) => `<div class="art-card flex items-start gap-4 p-6 rounded-2xl ${cardClass}">
               <div class="shrink-0 flex items-center justify-center w-14 h-14 rounded-xl ${iconBoxClass}">
                 ${renderLucideIcon(f.icon, 28, '#2563EB')}
               </div>
               <div>
                 <div class="text-2xl font-bold leading-snug">${esc(f.label)}</div>
                 ${f.detail ? `<div class="mt-1 text-lg ${mutedClass}">${esc(f.detail)}</div>` : ''}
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
                 : st.accent === 'blue'
                   ? 'text-[#2563EB]'
                   : isLight
                     ? 'text-[#0A0A0B]'
                     : 'text-white';
             return `<div class="art-card p-6 rounded-2xl ${cardClass}">
               <div class="mb-4 ${color}">${renderLucideIcon(st.icon, 32, 'currentColor')}</div>
               <div class="text-5xl font-extrabold tracking-tight ${color}">${esc(st.value)}</div>
               <div class="mt-2 text-lg font-medium ${mutedClass}">${esc(st.label)}</div>
             </div>`;
           })
           .join('')}
       </div>`
    : '';

  const codeHtml = scene.code
    ? `<div class="art-card mt-8 rounded-2xl bg-[#1E1E1E] border border-black/15 p-7 text-left shadow-2xl">
         <div class="flex items-center justify-between pb-4 mb-4 border-b border-white/10">
           <div class="flex items-center gap-2.5 text-lg font-mono text-[#9CA3AF]">
             ${renderLucideIcon('terminal', 20, '#3B82F6')}
             <span>${esc(scene.code.filename)}</span>
           </div>
           ${
             scene.code.badge
               ? `<span class="px-3 py-1 rounded-full text-sm font-mono font-bold bg-[#10B981]/15 text-[#34D399] border border-[#10B981]/30">${esc(scene.code.badge)}</span>`
               : ''
           }
         </div>
         <div class="font-mono text-2xl leading-relaxed text-[#E5E7EB]">
           ${scene.code.lines.map((l) => `<div>${esc(l)}</div>`).join('')}
         </div>
       </div>`
    : '';

  const ctaHtml = scene.cta
    ? `<div class="art-card mt-10 inline-flex flex-col gap-2 px-9 py-6 rounded-2xl bg-[#0A0A0B] text-white shadow-2xl">
         <div class="flex items-center gap-3 font-mono text-3xl font-bold text-[#34D399]">
           ${renderLucideIcon('rocket', 30, '#34D399')}
           <span>${esc(scene.cta.command)}</span>
         </div>
         ${scene.cta.note ? `<div class="text-lg text-[#9CA3AF]">${esc(scene.cta.note)}</div>` : ''}
       </div>`
    : '';

  const progressStart = (opts.sceneIndex / opts.totalScenes) * 100;
  const progressEnd = ((opts.sceneIndex + 1) / opts.totalScenes) * 100;

  return `<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="UTF-8" />
  <script src="${opts.gsapPath}"></script>
  <style>${opts.tailwindCss}</style>
</head>
<body class="m-0 p-0 overflow-hidden ${bgClass}" style="width:${width}px;height:${height}px;font-family:'Segoe UI',system-ui,sans-serif;">
  <div class="relative flex flex-col justify-center w-full h-full ${opts.format === '16:9' ? 'px-28 py-20' : 'px-16 py-24'}">
    <!-- Subtle editorial corner glow (pure CSS, zero canvas spaghetti) -->
    <div class="pointer-events-none absolute -top-40 -right-40 w-[620px] h-[620px] rounded-full opacity-20 blur-3xl bg-[#2563EB]"></div>
    <div class="pointer-events-none absolute -bottom-40 -left-40 w-[520px] h-[520px] rounded-full opacity-15 blur-3xl bg-[#10B981]"></div>

    <div class="relative z-10 max-w-6xl">
      ${badgeHtml}
      <h1 class="art-item mt-6 ${opts.format === '16:9' ? 'text-7xl' : 'text-8xl'} font-extrabold tracking-tight leading-[1.06]">
        ${titleHtml}
      </h1>
      ${scene.subtitle ? `<p class="art-item mt-5 text-3xl leading-relaxed max-w-4xl ${mutedClass}">${esc(scene.subtitle)}</p>` : ''}
      ${featuresHtml}
      ${statsHtml}
      ${codeHtml}
      ${ctaHtml}
    </div>

    <!-- Chapter & Progress Footer -->
    <div class="absolute left-28 right-28 bottom-10 flex items-center gap-6">
      <span class="font-mono text-lg font-semibold ${mutedClass}">${String(opts.sceneIndex + 1).padStart(2, '0')} / ${String(opts.totalScenes).padStart(2, '0')}</span>
      <div class="flex-1 h-2 rounded-full ${isLight ? 'bg-black/10' : 'bg-white/10'} overflow-hidden">
        <div id="art-progress" class="h-full rounded-full bg-[#2563EB]" style="width:${progressStart.toFixed(2)}%"></div>
      </div>
    </div>
  </div>

  <script>
    const tl = gsap.timeline({ paused: true });
    const dur = ${opts.durationSec.toFixed(3)};
    tl.to('#art-progress', { width: '${progressEnd.toFixed(2)}%', duration: dur, ease: 'none' }, 0);
    tl.from('.art-item', { y: 42, opacity: 0, duration: 0.55, stagger: 0.08, ease: 'power4.out' }, 0.05);
    tl.from('.art-card', { y: 36, scale: 0.96, opacity: 0, duration: 0.55, stagger: 0.08, ease: 'power3.out' }, 0.28);
    tl.to('.art-item, .art-card', { opacity: 0, y: -20, duration: 0.3, ease: 'power2.in' }, Math.max(0.5, dur - 0.32));
    window.seekTo = (t) => tl.time(t, false);
    window.seekTo(0);
  </script>
</body>
</html>`;
}
