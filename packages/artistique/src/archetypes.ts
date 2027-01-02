import { isBrandIcon, renderBrandShowcaseIcon, renderSmartIcon } from './brand-icons.ts';
import { computeAnchoredOrtho } from './diagrams.ts';
import { buildResolvedTokens, type ResolvedColorTokens } from './tokens-resolver.ts';
import type { ArtistiqueSceneSpec } from './types.ts';

import { formatFrenchTypography } from './typography.ts';

function esc(s: unknown): string {
  return formatFrenchTypography(s);
}

export const EDITORIAL_TECH_CSS = `
.editorial-canvas { background-color: var(--art-canvas, #FAF7F2); background-image: radial-gradient(rgba(20,18,15,0.05) 1px, transparent 1px); background-size: 20px 20px; }
.card-light { background: var(--art-surface, #FFFFFF); color: var(--art-ink, #141413); border-radius: 14px; border: 1px solid rgba(20,18,15,0.08); box-shadow: 0 10px 30px rgba(20,18,15,0.06), 0 2px 6px rgba(20,18,15,0.03); }
.card-dark { background: var(--art-dark, #1A1918); color: var(--art-ink-on-dark, #F5F2EB); border-radius: 14px; box-shadow: 0 14px 36px rgba(10,10,11,0.18); }
.hatched-zone { background-image: repeating-linear-gradient(-45deg, rgba(10,10,11,0.055), rgba(10,10,11,0.055) 6px, transparent 6px, transparent 12px); border: 1.5px dashed rgba(10,10,11,0.22); }
.perimeter-orange { border: 1.5px dashed var(--art-accent, #E85D22); border-radius: 18px; }
.perimeter-grey { border: 1.5px dashed rgba(10,10,11,0.22); border-radius: 18px; }
.source-tag { font-family: var(--font-mono, 'JetBrains Mono', monospace); font-size: 13px; color: var(--art-muted, #57534E); background: var(--art-surface, rgba(255,255,255,0.88)); border-left: 2.5px solid var(--art-accent, #E85D22); padding: 5px 12px; border-radius: 0 6px 6px 0; }
.title-pill { display: inline-block; background: var(--art-accent, #E85D22); color: #FFFFFF; padding: 2px 16px; border-radius: 10px; }
.art-chapter-line { background: var(--art-accent, #E85D22); }
h1, h2 { font-family: var(--font-display, 'Plus Jakarta Sans', sans-serif); }
`;

function renderIconSmart(name?: string, size = 44): string {
  if (!name) return '';
  return isBrandIcon(name) ? renderBrandShowcaseIcon(name, { size }) : renderSmartIcon(name, { size: Math.min(size, 28) });
}

function renderSourceTag(tag?: string): string {
  if (!tag) return '';
  return `<div class="relative z-20 flex justify-end w-full max-w-[1620px] mx-auto mb-4"><div data-cue-target="sourceTag" class="source-tag">${esc(tag)}</div></div>`;
}

function formatPillTitle(title: string, highlight?: string): string {
  if (!highlight) return esc(title);
  return esc(title).replace(esc(highlight), `<span class="title-pill">${esc(highlight)}</span>`);
}

export function renderArchetypeHtml(
  scene: ArtistiqueSceneSpec,
  accentHex = '#E85D22',
  tokensInput?: ResolvedColorTokens,
): string | null {
  const layout = scene.layout;
  const tokens = tokensInput || buildResolvedTokens({ accent: accentHex });
  const d = (scene.archetypeData || {}) as Record<string, any>;
  const sourceHtml = renderSourceTag(scene.sourceTag || d.sourceTag);

  // 1. Chapter Card (Respiration: 2-3s)
  if (layout === 'chapter-card') {
    const num = d.chapter || scene.act || 'CHAPITRE 01';
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1520px] mx-auto text-left pl-12">
        <div class="art-chapter-line h-[4px] w-24 rounded-full mb-7" style="background:${tokens.accent};"></div>
        <div data-cue-target="badge" class="art-item font-mono text-xl font-bold tracking-[0.18em] uppercase mb-4" style="color:${tokens.inkMuted};">— ${esc(num)}</div>
        <h1 data-cue-target="title" class="art-item text-7xl font-black uppercase tracking-[-0.02em] leading-[1.08]" style="color:${tokens.ink};">${formatPillTitle(scene.title, scene.highlight)}</h1>
        ${scene.subtitle ? `<p data-cue-target="subtitle" class="art-item mt-6 text-2xl max-w-3xl leading-relaxed" style="color:${tokens.inkMuted};">${esc(scene.subtitle)}</p>` : ''}
      </div>`;
  }

  // 2. Punchline Minimaliste (60-70% cream whitespace)
  if (layout === 'punchline') {
    const left = d.left || scene.title;
    const op = d.operator || '≠';
    const right = d.right || scene.highlight || '';
    const opColor = op === '=' ? '#229A52' : accentHex;
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1500px] mx-auto flex flex-col items-center justify-center text-center">
        ${d.kicker ? `<div data-cue-target="badge" class="art-item font-mono text-base uppercase tracking-[0.2em] mb-8" style="color:${tokens.inkMuted};">${esc(d.kicker)}</div>` : ''}
        <div data-cue-target="title" class="art-item flex items-center justify-center gap-10 flex-wrap">
          ${d.icon ? renderIconSmart(d.icon, 72) : ''}
          <span data-cue-target="content.statement" class="text-7xl font-black uppercase tracking-[-0.02em]" style="color:${tokens.ink};">${esc(left)}</span>
          ${right ? `<span class="text-8xl font-black" style="color:${opColor}">${esc(op)}</span><span class="text-7xl font-black uppercase tracking-[-0.02em]" style="color:${tokens.ink};">${esc(right)}</span>` : ''}
        </div>
        ${scene.subtitle ? `<p data-cue-target="subtitle" class="art-item mt-8 text-2xl max-w-2xl" style="color:${tokens.inkMuted};">${esc(scene.subtitle)}</p>` : ''}
      </div>`;
  }

  // 3. Decomposition Tree (Left anchor -> orthogonal SVG connectors -> 2-4 right cards)
  if (layout === 'decomposition-tree') {
    const root = d.root || { label: scene.title, sublabel: scene.subtitle, icon: 'rust' };
    const branches: Array<{ label: string; detail?: string; icon?: string; accent?: boolean }> = d.branches || [];
    const n = Math.max(1, branches.length);
    const ys = branches.map((_, i) => (n === 1 ? 200 : 60 + (i / (n - 1)) * 280));
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1600px] mx-auto">
        <div class="mb-10 flex items-center justify-between">
          <h1 data-cue-target="title" class="art-item text-5xl font-black uppercase tracking-[-0.02em]" style="color:${tokens.ink};">${formatPillTitle(scene.title, scene.highlight)}</h1>
        </div>
        <div class="grid grid-cols-12 items-center gap-0">
          <div class="col-span-4">
            <div data-tree-root="0" data-cue-target="content.root" class="art-card card-dark p-8 flex items-center gap-5">
              ${renderIconSmart(root.icon, 56)}
              <div>
                <div class="text-3xl font-extrabold text-[#F5F2EB]">${esc(root.label)}</div>
                ${root.sublabel ? `<div class="mt-1.5 text-base font-mono text-[#A8A29E]">${esc(root.sublabel)}</div>` : ''}
              </div>
            </div>
          </div>
          <div class="col-span-3">
            <svg viewBox="0 0 260 400" preserveAspectRatio="none" class="art-tree-svg w-full h-[380px] overflow-visible">
              ${ys
                .map(
                  (y, i) => `<path class="art-ortho-wire" data-ortho-branch="${i}" d="${computeAnchoredOrtho({ x: 0, y: 200 }, { x: 260, y })}" fill="none" stroke="${tokens.connector}" stroke-width="2.5" stroke-linejoin="round" stroke-linecap="round" />`,
                )
                .join('')}
            </svg>
          </div>
          <div class="col-span-5 flex flex-col gap-5">
            ${branches
              .map(
                (b, i) => `<div data-tree-branch="${i}" data-cue-target="branches[${i}]" class="art-card card-light p-6 flex items-center gap-5" style="${b.accent ? `border:2px solid ${tokens.accent};` : ''}">
                  ${renderIconSmart(b.icon, 42)}
                  <div>
                    <div class="text-2xl font-bold" style="color:${tokens.ink};">${esc(b.label)}</div>
                    ${b.detail ? `<div class="mt-1 text-base" style="color:${tokens.inkMuted};">${esc(b.detail)}</div>` : ''}
                  </div>
                </div>`,
              )
              .join('')}
          </div>
        </div>
      </div>`;
  }

  // 4. Before / After (White legacy vs Dark target + optional Scanner Wipe)
  if (layout === 'before-after') {
    const before = d.before || { label: 'Avant', items: [] };
    const after = d.after || { label: 'Après', items: [] };
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1580px] mx-auto">
        <h1 data-cue-target="title" class="art-item text-5xl font-black uppercase tracking-[-0.02em] mb-10" style="color:${tokens.ink};">${formatPillTitle(scene.title, scene.highlight)}</h1>
        <div class="relative grid grid-cols-2 gap-10 items-stretch">
          <div data-cue-target="content.before" class="art-card card-light p-9 flex flex-col justify-between">
            <div>
              <div class="flex items-center gap-4 mb-6">
                ${renderIconSmart(before.icon, 48)}
                <div>
                  <div class="font-mono text-xs uppercase tracking-widest" style="color:${tokens.inkMuted};">${esc(before.kicker || 'SITUATION INITIALE')}</div>
                  <div class="text-3xl font-extrabold" style="color:${tokens.ink};">${esc(before.label)}</div>
                </div>
              </div>
              <ul class="space-y-3 text-xl" style="color:${tokens.inkMuted};">
                ${(before.items || []).map((it: string) => `<li class="flex items-center gap-3"><span class="w-2 h-2 rounded-full" style="background:${tokens.connector};"></span>${esc(it)}</li>`).join('')}
              </ul>
            </div>
          </div>
          <div data-cue-target="content.after" class="art-card card-dark p-9 flex flex-col justify-between border border-white/10">
            <div>
              <div class="flex items-center gap-4 mb-6">
                ${renderIconSmart(after.icon, 48)}
                <div>
                  <div class="font-mono text-xs uppercase tracking-widest" style="color:${tokens.accent};">${esc(after.kicker || 'ÉVOLUTION')}</div>
                  <div class="text-3xl font-extrabold" style="color:${tokens.inkOnDark};">${esc(after.label)}</div>
                </div>
              </div>
              <ul class="space-y-3 text-xl" style="color:${tokens.inkOnDark};">
                ${(after.items || []).map((it: string) => `<li class="flex items-center gap-3"><span class="w-2.5 h-2.5 rounded-full bg-[#229A52]"></span>${esc(it)}</li>`).join('')}
              </ul>
            </div>
          </div>
          ${d.scannerWipe ? `<div class="art-scanner-beam pointer-events-none absolute top-0 bottom-0 w-1.5 bg-[#E85D22] shadow-[0_0_24px_#E85D22]" style="left:0%;"></div>` : ''}
        </div>
        ${d.verdict ? `<div class="art-card mt-8 inline-flex items-center gap-3 px-6 py-3 rounded-full text-white font-mono text-lg font-bold" style="background:${accentHex}">${esc(d.verdict)}</div>` : ''}
      </div>`;
  }

  // 7. Strikethrough & Stamp (Refutation by Persistence)
  if (layout === 'strikethrough-stamp') {
    const claim = d.claim || scene.title;
    const stamp = d.stamp || 'MYTHE RÉFUTÉ';
    const reality = d.reality || scene.subtitle || '';
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1440px] mx-auto flex flex-col items-center text-center">
        <div class="relative inline-block">
          <div data-cue-target="content.claim" class="art-strike-target text-6xl font-black tracking-[-0.02em] px-6 py-4" style="opacity:1;color:${tokens.ink};">${esc(claim)}</div>
          <div class="art-strike-line absolute left-0 right-0 top-1/2 rounded-full origin-left" style="height:6px;background:${tokens.danger};transform:scaleX(0);"></div>
          <div data-cue-target="content.stamp" class="art-stamp absolute -top-8 -right-12 px-6 py-2.5 rounded-xl font-mono text-2xl font-black uppercase tracking-widest shadow-xl" style="background:${tokens.canvas};border:4px solid ${tokens.danger};color:${tokens.danger};transform:rotate(-4deg) scale(1.25);opacity:0;">${esc(stamp)}</div>
        </div>
        ${reality ? `<div data-cue-target="content.reality" class="art-card card-dark mt-14 px-10 py-6 max-w-3xl text-2xl font-semibold leading-relaxed" style="color:${tokens.inkOnDark};">${esc(reality)}</div>` : ''}
      </div>`;
  }

  // 8. Editorial Data (dot-matrix | segmented-bar | async-timeline | tradeoff-triangle)
  if (layout === 'editorial-data') {
    const mode = d.mode || 'segmented-bar';
    if (mode === 'segmented-bar') {
      const pct = Math.max(5, Math.min(95, Number(d.percent ?? 72)));
      return `${sourceHtml}
        <div class="relative z-10 w-full max-w-[1480px] mx-auto">
          <h1 class="art-item text-5xl font-black uppercase tracking-[-0.02em] text-[#141413] mb-10">${formatPillTitle(scene.title, scene.highlight)}</h1>
          <div class="card-light p-10">
            <div class="flex justify-between font-mono text-lg font-bold mb-4">
              <span style="color:${accentHex}">${esc(d.activeLabel || 'Actif')} — ${pct}%</span>
              <span class="text-[#57534E]">${esc(d.remainingLabel || 'Restant / I/O')} — ${100 - pct}%</span>
            </div>
            <div class="h-16 rounded-2xl overflow-hidden flex border border-black/10">
              <div class="art-seg-fill h-full flex items-center justify-center font-mono font-bold text-white text-xl" data-pct="${pct}" style="width:0%;background:${accentHex};">${pct}%</div>
              <div class="flex-1 h-full hatched-zone"></div>
            </div>
          </div>
        </div>`;
    }
    // Default: dot-matrix
    const count = Math.min(240, Number(d.dots ?? 160));
    const dotsHtml = Array.from({ length: count }, (_, i) => `<span class="w-2.5 h-2.5 rounded-full ${i === 0 ? 'bg-[#E85D22]' : 'bg-[#141413]/80'}"></span>`).join('');
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1480px] mx-auto">
        <h1 class="art-item text-5xl font-black uppercase tracking-[-0.02em] text-[#141413] mb-8">${formatPillTitle(scene.title, scene.highlight)}</h1>
        <div class="card-light p-10 flex items-center gap-12">
          <div class="grid grid-cols-20 gap-2.5 flex-1">${dotsHtml}</div>
          <div class="shrink-0 text-right">
            <div class="font-mono text-6xl font-black text-[#E85D22]">${esc(d.multiplier || '×1800')}</div>
            <div class="mt-2 text-xl text-[#57534E]">${esc(d.caption || scene.subtitle || '')}</div>
          </div>
        </div>
      </div>`;
  }

  // 9. Comparison Matrix
  if (layout === 'comparison-matrix') {
    const cols: string[] = d.columns || ['Sécurité', 'Vitesse', 'IA-Ready'];
    const rows: Array<{ name: string; icon?: string; dark?: boolean; cells: Array<'ok' | 'err' | 'na' | string> }> = d.rows || [];
    const renderCell = (c: string, isDark: boolean) => {
      if (c === 'ok') {
        return isDark
          ? `<div class="mx-auto w-11 h-11 rounded-full bg-[#229A52]/30 border border-[#4ADE80]/60 text-[#4ADE80] flex items-center justify-center font-black text-2xl">✓</div>`
          : `<div class="mx-auto w-10 h-10 rounded-full bg-[#229A52]/15 text-[#229A52] flex items-center justify-center font-black text-xl">✓</div>`;
      }
      if (c === 'err') {
        return isDark
          ? `<div class="mx-auto px-3 py-1 rounded-full bg-[#DC2626]/30 border border-[#FCA5A5]/50 text-[#FCA5A5] font-mono text-sm font-bold">✕</div>`
          : `<div class="mx-auto px-3 py-1 rounded-full bg-[#DC2626]/15 text-[#DC2626] font-mono text-sm font-bold">✕</div>`;
      }
      if (c === 'na') {
        return isDark
          ? `<div class="mx-auto w-16 h-9 rounded-lg border border-dashed border-white/25 flex items-center justify-center font-mono text-[#E8E2D8]">—</div>`
          : `<div class="mx-auto w-16 h-9 rounded-lg hatched-zone flex items-center justify-center font-mono text-[#57534E]">—</div>`;
      }
      return `<span class="font-mono text-base font-bold ${isDark ? 'text-[#F5F2EB]' : 'text-[#141413]'}">${esc(c)}</span>`;
    };
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1560px] mx-auto">
        <h1 data-cue-target="title" class="art-item text-5xl font-black uppercase tracking-[-0.02em] mb-8" style="color:${tokens.ink};">${formatPillTitle(scene.title, scene.highlight)}</h1>
        <div class="card-light p-8">
          <div class="grid items-center gap-4 pb-4 border-b border-black/10 font-mono text-sm uppercase tracking-wider" style="grid-template-columns:280px repeat(${cols.length}, minmax(0, 1fr));color:${tokens.inkMuted};">
            <div>${esc(d.firstColumnLabel || d.rowHeader || 'Critère')}</div>
            ${cols.map((c) => `<div class="text-center">${esc(c)}</div>`).join('')}
          </div>
          <div class="divide-y divide-black/6">
            ${rows
              .map(
                (r, ri) => `<div data-cue-target="rows[${ri}]" class="art-card grid items-center gap-4 py-4 px-3 rounded-xl ${r.dark ? 'my-2' : ''}" style="grid-template-columns:280px repeat(${cols.length}, minmax(0, 1fr));${r.dark ? `background:${tokens.surfaceDark};color:${tokens.inkOnDark};` : `color:${tokens.ink};`}">
                  <div class="flex items-center gap-4">
                    ${renderIconSmart(r.icon, 36)}
                    <span class="text-xl font-extrabold">${esc(r.name)}</span>
                  </div>
                  ${r.cells.map((c) => `<div class="flex justify-center">${renderCell(c, Boolean(r.dark))}</div>`).join('')}
                </div>`,
              )
              .join('')}
          </div>
        </div>
      </div>`;
  }

  // 10. Isometric Voxel (True multi-face 3D isometric SVG cubes)
  if (layout === 'isometric-voxel') {
    const layers: Array<{ label: string; color?: string }> = d.layers || [
      { label: 'Socle', color: tokens.accent },
      { label: 'Couche 2', color: tokens.surfaceDark },
      { label: 'Couche 3', color: tokens.success },
    ];
    const shade = (hex: string, amt: number) => {
      const n = parseInt((hex || tokens.accent).replace('#', ''), 16);
      const r = Math.max(0, Math.min(255, ((n >> 16) & 255) + amt));
      const g = Math.max(0, Math.min(255, ((n >> 8) & 255) + amt));
      const b = Math.max(0, Math.min(255, (n & 255) + amt));
      return `#${((1 << 24) + (r << 16) + (g << 8) + b).toString(16).slice(1)}`;
    };
    const cubesSvg = layers
      .map((l, i) => {
        const base = l.color || (i === 0 ? tokens.accent : i === 1 ? tokens.surfaceDark : tokens.success);
        const top = shade(base, 26);
        const left = base;
        const right = shade(base, -32);
        const yOff = 330 - i * 116;
        return `<g class="art-voxel" data-cue-target="layers[${i}]">
          <polygon points="260,${yOff - 48} 430,${yOff + 14} 260,${yOff + 76} 90,${yOff + 14}" fill="${top}" stroke="rgba(255,255,255,0.28)" stroke-width="1.5" />
          <polygon points="90,${yOff + 14} 260,${yOff + 76} 260,${yOff + 114} 90,${yOff + 52}" fill="${left}" stroke="rgba(0,0,0,0.12)" stroke-width="1" />
          <polygon points="430,${yOff + 14} 260,${yOff + 76} 260,${yOff + 114} 430,${yOff + 52}" fill="${right}" stroke="rgba(0,0,0,0.18)" stroke-width="1" />
          <text x="260" y="${yOff + 20}" text-anchor="middle" fill="#FFFFFF" font-family="JetBrains Mono, monospace" font-size="18" font-weight="800">${esc(l.label)}</text>
        </g>`;
      })
      .join('');
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1540px] mx-auto grid grid-cols-12 items-center gap-12">
        <div class="col-span-5">
          <h1 data-cue-target="title" class="art-item text-5xl font-black uppercase tracking-[-0.02em]" style="color:${tokens.ink};">${formatPillTitle(scene.title, scene.highlight)}</h1>
          ${scene.subtitle ? `<p data-cue-target="subtitle" class="art-item mt-5 text-2xl leading-relaxed" style="color:${tokens.inkMuted};">${esc(scene.subtitle)}</p>` : ''}
        </div>
        <div class="col-span-7 flex items-center justify-center">
          <svg viewBox="0 0 520 440" class="w-[580px] h-[460px] overflow-visible">
            <g opacity="0.22">
              <polygon points="260,310 470,395 260,480 50,395" fill="none" stroke="#141413" stroke-dasharray="6 6" stroke-width="1.5" />
            </g>
            ${cubesSvg}
          </svg>
        </div>
      </div>`;
  }

  // 13. Migration Grid (Folder + 0 / 6 validés)
  if (layout === 'migration-grid') {
    const folder = d.folder || 'services/ [legacy → rust]';
    const items: Array<{ name: string; icon?: string; migrated?: boolean }> = d.items || [];
    const done = items.filter((i) => i.migrated).length;
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1520px] mx-auto">
        <h1 class="art-item text-5xl font-black uppercase tracking-[-0.02em] text-[#141413] mb-8">${formatPillTitle(scene.title, scene.highlight)}</h1>
        <div class="perimeter-grey p-8 bg-[#FAF7F2]/80">
          <div class="flex items-center justify-between mb-6 font-mono">
            <span class="text-xl font-bold text-[#141413]">${esc(folder)}</span>
            <span class="px-4 py-1.5 rounded-full bg-[#229A52]/15 text-[#229A52] font-bold text-lg">${done} / ${items.length} validés</span>
          </div>
          <div class="grid grid-cols-3 gap-5">
            ${items
              .map(
                (it) => `<div class="art-card p-6 rounded-[14px] flex items-center justify-between ${it.migrated ? 'card-light border-[#E85D22]/40' : 'perimeter-grey bg-transparent opacity-70'}">
                  <div class="flex items-center gap-4">
                    ${renderIconSmart(it.icon, 36)}
                    <span class="font-mono text-xl font-bold text-[#141413]">${esc(it.name)}</span>
                  </div>
                  ${it.migrated ? `<span class="px-3 py-1 rounded-full bg-[#E85D22] text-white font-mono text-xs font-bold">RUST</span>` : `<span class="font-mono text-xs text-[#57534E]">en attente</span>`}
                </div>`,
              )
              .join('')}
          </div>
        </div>
      </div>`;
  }

  // 14. Hybrid Tool Cards (White card + #1A1918 mini-terminal $ command)
  if (layout === 'hybrid-tool-cards') {
    const tools: Array<{ name: string; command: string; desc: string; status?: 'ok' | 'warning'; statusText?: string; icon?: string }> = d.tools || [];
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1560px] mx-auto">
        <h1 class="art-item text-5xl font-black uppercase tracking-[-0.02em] text-[#141413] mb-8">${formatPillTitle(scene.title, scene.highlight)}</h1>
        <div class="grid gap-6" style="grid-template-columns:repeat(${Math.min(3, Math.max(1, tools.length))}, minmax(0, 1fr));">
          ${tools
            .map(
              (t) => `<div class="art-card card-light p-7 flex flex-col justify-between gap-5">
                <div>
                  <div class="flex items-center gap-4 mb-4">
                    ${renderIconSmart(t.icon, 40)}
                    <div class="text-2xl font-extrabold text-[#141413]">${esc(t.name)}</div>
                  </div>
                  <div class="rounded-xl px-4 py-3 font-mono text-base text-[#F5F2EB]" style="background:var(--art-dark,#1A1918)">$ ${esc(t.command)}</div>
                  <p class="mt-4 text-lg text-[#57534E]">${esc(t.desc)}</p>
                </div>
                ${t.statusText ? `<div class="inline-flex self-start px-3.5 py-1 rounded-full font-mono text-sm font-bold ${t.status === 'warning' ? 'bg-[#D99B26]/15 text-[#B45309]' : 'bg-[#229A52]/15 text-[#229A52]'}">${esc(t.statusText)}</div>` : ''}
              </div>`,
            )
            .join('')}
        </div>
      </div>`;
  }

  // 15. Inline Char Diff
  if (layout === 'inline-char-diff') {
    const leftText = String(d.left || 'user_id: "42"');
    const rightText = String(d.right || 'user_id: 42');
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1480px] mx-auto text-center">
        <h1 class="art-item text-5xl font-black uppercase tracking-[-0.02em] text-[#141413] mb-12">${formatPillTitle(scene.title, scene.highlight)}</h1>
        <div class="grid grid-cols-2 gap-10">
          <div class="art-card card-light p-9 font-mono text-3xl text-[#141413]">${esc(leftText)}</div>
          <div class="art-card card-dark p-9 font-mono text-3xl text-[#F5F2EB] border-2 border-[#DC2626]">${esc(rightText)}</div>
        </div>
        ${d.flag ? `<div class="art-card mt-8 inline-flex px-6 py-2.5 rounded-full bg-[#DC2626] text-white font-mono text-lg font-bold">⚑ ${esc(d.flag)}</div>` : ''}
      </div>`;
  }

  // 16. Latency Brace (2 timelines sharing hatched I/O wait zone)
  if (layout === 'latency-brace') {
    const aLabel = d.aLabel || 'Python';
    const bLabel = d.bLabel || 'Rust';
    return `${sourceHtml}
      <div class="relative z-10 w-full max-w-[1480px] mx-auto">
        <h1 class="art-item text-5xl font-black uppercase tracking-[-0.02em] text-[#141413] mb-10">${formatPillTitle(scene.title, scene.highlight)}</h1>
        <div class="card-light p-10 space-y-6">
          <div class="flex items-center gap-6">
            <div class="w-40 font-mono text-xl font-bold text-[#141413]">${esc(aLabel)}</div>
            <div class="flex-1 h-14 rounded-xl overflow-hidden flex">
              <div class="w-[26%] bg-[#1A1918] text-white font-mono text-sm flex items-center justify-center">CPU 18ms</div>
              <div class="flex-1 hatched-zone flex items-center justify-center font-mono text-base text-[#57534E]">Attente BDD / Réseau (120ms)</div>
            </div>
          </div>
          <div class="flex items-center gap-6">
            <div class="w-40 font-mono text-xl font-bold text-[#E85D22]">${esc(bLabel)}</div>
            <div class="flex-1 h-14 rounded-xl overflow-hidden flex">
              <div class="w-[4%] bg-[#E85D22] text-white font-mono text-xs flex items-center justify-center">1ms</div>
              <div class="flex-1 hatched-zone flex items-center justify-center font-mono text-base text-[#57534E]">Attente BDD / Réseau (120ms)</div>
            </div>
          </div>
          <div class="pt-4 flex justify-center">
            <span class="px-6 py-2 rounded-full bg-[#D99B26]/18 border border-[#D99B26]/40 text-[#92400E] font-mono text-lg font-bold">⏱ ${esc(d.note || 'Même attente I/O')}</span>
          </div>
        </div>
      </div>`;
  }

  return null;
}

export function buildArchetypeRuntimeJs(durationSec: number): string {
  return `
const archDur = ${Math.max(0.5, durationSec).toFixed(4)};
function updateArchetypes(t) {
  // Orthogonal tree connectors draw via dynamic stroke-dashoffset
  const orthoP = Math.min(1, Math.max(0, (t - 0.15) / 0.55));
  document.querySelectorAll('.art-ortho-wire').forEach((w) => {
    const len = typeof w.getTotalLength === 'function' ? w.getTotalLength() : 600;
    w.setAttribute('stroke-dasharray', String(len.toFixed(1)));
    w.style.strokeDashoffset = String((len * (1 - orthoP)).toFixed(1));
  });
  // Scanner wipe beam
  const beam = document.querySelector('.art-scanner-beam');
  if (beam) {
    const bp = Math.min(1, Math.max(0, (t - 0.4) / Math.min(1.6, archDur * 0.5)));
    beam.style.left = (bp * 100).toFixed(1) + '%';
    beam.style.opacity = bp > 0.01 && bp < 0.99 ? '1' : '0';
  }
  // Strikethrough & Stamp (Refutation by Persistence)
  const sLine = document.querySelector('.art-strike-line');
  const sTarget = document.querySelector('.art-strike-target');
  const stamp = document.querySelector('.art-stamp');
  if (sLine && sTarget) {
    const sp = Math.min(1, Math.max(0, (t - 0.55) / 0.28));
    sLine.style.transform = 'scaleX(' + sp.toFixed(3) + ')';
    sTarget.style.opacity = sp > 0.85 ? '0.30' : '1';
  }
  if (stamp) {
    const stP = Math.min(1, Math.max(0, (t - 0.9) / 0.26));
    const sc = 1.25 - 0.25 * stP;
    stamp.style.opacity = stP > 0 ? String(Math.min(1, stP * 1.4).toFixed(2)) : '0';
    stamp.style.transform = 'rotate(-4deg) scale(' + sc.toFixed(3) + ')';
  }
  // Segmented bar fill
  const seg = document.querySelector('.art-seg-fill');
  if (seg) {
    const targetPct = Number(seg.getAttribute('data-pct') || 70);
    const fp = Math.min(1, Math.max(0, (t - 0.2) / 0.7));
    seg.style.width = (targetPct * fp).toFixed(1) + '%';
  }
}`;
}
