import { isBrandIcon, renderBrandShowcaseIcon, renderSmartIcon } from './brand-icons.ts';

function esc(s: string | undefined): string {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

export interface FlowNodeSpec {
  key?: string;
  id: string;
  label: string;
  sublabel?: string;
  subtitle?: string;
  icon?: string;
  accent?: string;
}

export interface FlowDiagramSpec {
  sources: FlowNodeSpec[];
  edgeLabel?: string;
  target: FlowNodeSpec & { codeLines?: string[]; filename?: string };
}

export interface CycleLoopSpec {
  centerLabel: string;
  centerSublabel?: string;
  steps: Array<{ label: string; detail?: string; icon?: string; highlight?: boolean }>;
}

export interface TimelineRailSpec {
  milestones: Array<{ year: string; label: string; detail?: string; highlight?: boolean; icon?: string }>;
}

export interface ComparisonArenaSpec {
  mode: 'languages' | 'metrics';
  items: Array<{
    label: string;
    icon?: string;
    value?: string;
    detail?: string;
    highlight?: boolean;
    accentHex?: string;
  }>;
}

export interface AnchorPoint {
  x: number;
  y: number;
}

export function computeAnchoredBezier(from: AnchorPoint, to: AnchorPoint): string {
  const dx = to.x - from.x;
  const c1x = (from.x + dx * 0.46).toFixed(1);
  const c2x = (from.x + dx * 0.54).toFixed(1);
  return `M ${from.x.toFixed(1)} ${from.y.toFixed(1)} C ${c1x} ${from.y.toFixed(1)}, ${c2x} ${to.y.toFixed(1)}, ${to.x.toFixed(1)} ${to.y.toFixed(1)}`;
}

export function computeAnchoredOrtho(from: AnchorPoint, to: AnchorPoint): string {
  const midX = ((from.x + to.x) * 0.5).toFixed(1);
  return `M ${from.x.toFixed(1)} ${from.y.toFixed(1)} L ${midX} ${from.y.toFixed(1)} L ${midX} ${to.y.toFixed(1)} L ${to.x.toFixed(1)} ${to.y.toFixed(1)}`;
}

export function renderFlowDiagramHtml(
  spec: FlowDiagramSpec,
  opts: { accentHex: string; targetCodeHtml?: string },
): string {
  const sources = spec.sources.slice(0, 4);
  const srcCount = Math.max(1, sources.length);
  const paths = sources
    .map((_, i) => {
      const yStart = Math.round(((i + 0.5) / srcCount) * 340);
      const yEnd = 170;
      const d = computeAnchoredBezier({ x: 0, y: yStart }, { x: 240, y: yEnd });
      const off = (i * 0.28).toFixed(2);
      const ghosts = [1, 2, 3]
        .map((g) => `<circle class="art-packet-ghost" data-wire="art-wire-${i}" data-offset="${off}" data-ghost="${g}" r="${6 - g}" fill="${opts.accentHex}" opacity="0" />`)
        .join('');
      return `<path data-anchor-from="source-${i}" data-anchor-to="target-0" d="${d}" fill="none" stroke="#A8A29E" stroke-width="2" stroke-linecap="round" opacity="0.35" />
      <path id="art-wire-${i}" class="art-wire" data-anchor-from="source-${i}" data-anchor-to="target-0" d="${d}" fill="none" stroke="${opts.accentHex}" stroke-width="3.5" stroke-linecap="round" />
      ${ghosts}
      <circle class="art-packet" data-wire="art-wire-${i}" data-offset="${off}" r="6" fill="${opts.accentHex}" />`;
    })
    .join('');

  return `<div class="grid grid-cols-12 gap-6 items-center w-full mt-6">
    <div class="col-span-4 flex flex-col gap-5">
      ${sources
        .map(
          (n, i) => `<div data-flow-source="${i}" data-cue-target="sources[${i}]" class="art-card flex items-center gap-4 px-6 py-5 rounded-[14px] border shadow-[0_10px_30px_rgba(20,18,15,0.06)]" style="background:var(--art-surface,#FFFFFF);border-color:rgba(20,18,15,0.08);">
            ${n.icon ? `<div class="shrink-0 flex items-center justify-center">${isBrandIcon(n.icon) ? renderBrandShowcaseIcon(n.icon, { size: 44 }) : renderSmartIcon(n.icon, { size: 28, color: opts.accentHex })}</div>` : ''}
            <div>
              <div class="font-mono text-2xl font-bold" style="color:var(--art-ink,#141413);">${esc(n.label)}</div>
              ${n.sublabel ? `<div class="text-base" style="color:var(--art-muted,#57534E);">${esc(n.sublabel)}</div>` : ''}
            </div>
          </div>`,
        )
        .join('')}
    </div>
    <div class="col-span-3 flex flex-col items-center justify-center relative">
      <svg viewBox="0 0 240 340" preserveAspectRatio="none" class="art-flow-svg w-full h-[340px] overflow-visible">${paths}</svg>
      ${spec.edgeLabel ? `<div class="art-item -mt-10 px-4 py-1.5 rounded-full border shadow-sm font-mono text-sm font-bold" style="background:var(--art-surface,#FFFFFF);border-color:rgba(20,18,15,0.1);color:${opts.accentHex}">${esc(spec.edgeLabel)}</div>` : ''}
    </div>
    <div class="col-span-5">
      <div data-flow-target="0" data-cue-target="content.target" class="art-card rounded-3xl p-7 shadow-2xl border border-white/15" style="background:var(--art-dark,#141416);color:var(--art-ink-on-dark,#FFFFFF);">
        <div class="flex items-center justify-between pb-4 mb-4 border-b border-white/10">
          <div class="flex items-center gap-3">
            ${spec.target.icon ? renderSmartIcon(spec.target.icon, { size: 28 }) : ''}
            <span class="font-mono text-xl font-bold text-white">${esc(spec.target.label)}</span>
          </div>
          ${(spec.target.sublabel || spec.target.subtitle) ? `<span class="px-3 py-1 rounded-full text-xs font-mono font-bold text-white" style="background:color-mix(in srgb, ${opts.accentHex} 22%, transparent);color:${opts.accentHex};border:1px solid color-mix(in srgb, ${opts.accentHex} 45%, transparent);">${esc(spec.target.sublabel || spec.target.subtitle)}</span>` : ''}
        </div>
        ${
          opts.targetCodeHtml
            ? `<div class="font-mono text-lg leading-relaxed">${opts.targetCodeHtml}</div>`
            : `<div class="font-mono text-xl leading-relaxed text-slate-200">${(spec.target.codeLines || []).map((l) => `<div>${esc(l)}</div>`).join('')}</div>`
        }
      </div>
    </div>
  </div>`;
}

export function renderCycleLoopHtml(spec: CycleLoopSpec, accentHex: string): string {
  const steps = spec.steps.slice(0, 4);
  const positions = [
    'top-0 left-1/2 -translate-x-1/2',
    'top-1/2 right-0 -translate-y-1/2',
    'bottom-0 left-1/2 -translate-x-1/2',
    'top-1/2 left-0 -translate-y-1/2',
  ];
  return `<div class="relative w-[1080px] h-[540px] mx-auto mt-4">
    <svg viewBox="0 0 400 400" class="absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 w-[360px] h-[360px]">
      <circle cx="200" cy="200" r="145" fill="none" stroke="rgba(17,17,17,0.10)" stroke-width="6" />
      <circle class="art-orbit-arc" cx="200" cy="200" r="145" fill="none" stroke="${accentHex}" stroke-width="7" stroke-linecap="round" stroke-dasharray="220 700" stroke-dashoffset="0" transform="rotate(-90 200 200)" />
    </svg>
    <div class="absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 text-center">
      <div id="art-iter-label" class="font-mono text-xl font-black tracking-widest uppercase" style="color:${accentHex}">${esc(spec.centerLabel)}</div>
      ${spec.centerSublabel ? `<div class="mt-1 text-base font-mono text-[#57534E]">${esc(spec.centerSublabel)}</div>` : ''}
    </div>
    ${steps
      .map(
        (st, i) => `<div class="absolute ${positions[i]} z-10">
          <div class="art-cycle-step w-[300px] p-5 rounded-[14px] border shadow-[0_10px_30px_rgba(20,18,15,0.08)]" data-cue-target="steps[${i}]" style="background:var(--art-surface,#FFFFFF);${st.highlight ? `border:2px solid ${accentHex};` : 'border-color:rgba(10,10,11,0.10);'}" data-step="${i}">
            <div class="flex items-center gap-3.5">
              ${st.icon ? `<div class="shrink-0">${isBrandIcon(st.icon) ? renderBrandShowcaseIcon(st.icon, { size: 34 }) : renderSmartIcon(st.icon, { size: 24 })}</div>` : ''}
              <div class="text-2xl font-black text-[#141413]">${esc(st.label)}</div>
            </div>
            ${st.detail ? `<div class="mt-1.5 text-base text-[#57534E]">${esc(st.detail)}</div>` : ''}
          </div>
        </div>`,
      )
      .join('')}
  </div>`;
}

export function renderTimelineRailHtml(spec: TimelineRailSpec, accentHex: string): string {
  const ms = spec.milestones.slice(0, 6);
  return `<div class="w-full max-w-6xl mx-auto mt-12">
    <div class="relative h-3 rounded-full bg-black/10 overflow-visible">
      <div class="art-rail-fill h-full rounded-full" style="width:0%;background:${accentHex};"></div>
      <div class="art-rail-head absolute top-1/2 -translate-y-1/2 w-6 h-6 rounded-full border-4 border-white shadow-lg" style="left:0%;background:${accentHex};"></div>
    </div>
    <div class="grid gap-5 mt-10" style="grid-template-columns:repeat(${ms.length}, minmax(0, 1fr));">
      ${ms
        .map(
          (m, mi) => `<div data-cue-target="milestones[${mi}]" class="art-card p-5 rounded-2xl border ${m.highlight ? 'shadow-xl' : 'shadow-sm'}" style="background:var(--art-surface,#FFFFFF);${m.highlight ? `border:2px solid ${accentHex};` : 'border-color:rgba(20,18,15,0.10);'}">
            <div class="flex items-center justify-between">
              <span class="font-mono text-2xl font-black" style="color:${m.highlight ? accentHex : 'var(--art-ink,#111111)'}">${esc(m.year)}</span>
              ${m.icon ? renderSmartIcon(m.icon, { size: 22 }) : ''}
            </div>
            <div class="mt-2 text-lg font-bold" style="color:var(--art-ink,#111111);">${esc(m.label)}</div>
            ${m.detail ? `<div class="mt-1 text-sm" style="color:var(--art-muted,#57534E);">${esc(m.detail)}</div>` : ''}
          </div>`,
        )
        .join('')}
    </div>
  </div>`;
}

export function renderComparisonArenaHtml(spec: ComparisonArenaSpec, accentHex: string): string {
  const cols = Math.min(6, Math.max(2, spec.items.length));
  return `<div class="grid gap-6 w-full max-w-6xl mx-auto mt-10" style="grid-template-columns:repeat(${cols}, minmax(0, 1fr));">
    ${spec.items
      .map(
        (it) => `<div class="art-card ${it.highlight ? 'art-arena-winner scale-105 shadow-2xl' : 'bg-white border border-black/8 shadow-[0_10px_30px_rgba(20,18,15,0.06)]'} rounded-[14px] p-7 flex flex-col items-center text-center" style="${it.highlight ? `border:2px solid ${it.accentHex || accentHex};background:color-mix(in srgb, ${it.accentHex || accentHex} 7%, #FFFFFF);` : ''}">
          ${it.icon ? (isBrandIcon(it.icon) ? `<div class="mb-5 flex items-center justify-center">${renderBrandShowcaseIcon(it.icon, { size: 58 })}</div>` : `<div class="w-12 h-12 rounded-xl bg-black/5 flex items-center justify-center mb-4">${renderSmartIcon(it.icon, { size: 28 })}</div>`) : ''}
          <div class="font-mono text-2xl font-black text-[#141413]">${esc(it.label)}</div>
          ${it.value ? `<div class="mt-2 text-4xl font-extrabold" style="color:${it.accentHex || accentHex}">${esc(it.value)}</div>` : ''}
          ${it.detail ? `<div class="mt-2 text-base text-[#57534E]">${esc(it.detail)}</div>` : ''}
        </div>`,
      )
      .join('')}
  </div>`;
}

export function buildDiagramRuntimeJs(durationSec: number, enableGhosting = false): string {
  return `
const diagDur = ${Math.max(0.5, durationSec).toFixed(4)};
const diagGhosting = ${enableGhosting ? 'true' : 'false'};
let anchorsSynced = false;
function syncAnchoredConnectors() {
  if (anchorsSynced) return;
  const flowSvg = document.querySelector('.art-flow-svg');
  if (flowSvg && typeof flowSvg.getBoundingClientRect === 'function') {
    const sRect = flowSvg.getBoundingClientRect();
    const targetEl = document.querySelector('[data-flow-target="0"]');
    if (sRect.width > 0 && sRect.height > 0 && targetEl) {
      const tRect = targetEl.getBoundingClientRect();
      const tx = ((tRect.left - sRect.left) / sRect.width) * 240;
      const ty = ((tRect.top + tRect.height * 0.5 - sRect.top) / sRect.height) * 340;
      flowSvg.querySelectorAll('[data-anchor-from]').forEach((pathEl) => {
        const key = pathEl.getAttribute('data-anchor-from') || '';
        const idx = key.replace('source-', '');
        const srcEl = document.querySelector('[data-flow-source="' + idx + '"]');
        if (!srcEl) return;
        const r = srcEl.getBoundingClientRect();
        const fx = ((r.right - sRect.left) / sRect.width) * 240;
        const fy = ((r.top + r.height * 0.5 - sRect.top) / sRect.height) * 340;
        const dx = tx - fx;
        const d = 'M ' + fx.toFixed(1) + ' ' + fy.toFixed(1) + ' C ' + (fx + dx * 0.46).toFixed(1) + ' ' + fy.toFixed(1) + ', ' + (fx + dx * 0.54).toFixed(1) + ' ' + ty.toFixed(1) + ', ' + tx.toFixed(1) + ' ' + ty.toFixed(1);
        pathEl.setAttribute('d', d);
      });
      anchorsSynced = true;
    }
  }
  const treeSvg = document.querySelector('.art-tree-svg');
  if (treeSvg && typeof treeSvg.getBoundingClientRect === 'function') {
    const sRect = treeSvg.getBoundingClientRect();
    const rootEl = document.querySelector('[data-tree-root="0"]');
    if (sRect.width > 0 && sRect.height > 0 && rootEl) {
      const rRect = rootEl.getBoundingClientRect();
      const fx = ((rRect.right - sRect.left) / sRect.width) * 260;
      const fy = ((rRect.top + rRect.height * 0.5 - sRect.top) / sRect.height) * 400;
      treeSvg.querySelectorAll('[data-ortho-branch]').forEach((pathEl) => {
        const idx = pathEl.getAttribute('data-ortho-branch') || '';
        const brEl = document.querySelector('[data-tree-branch="' + idx + '"]');
        if (!brEl) return;
        const bRect = brEl.getBoundingClientRect();
        const tx = ((bRect.left - sRect.left) / sRect.width) * 260;
        const ty = ((bRect.top + bRect.height * 0.5 - sRect.top) / sRect.height) * 400;
        const mx = ((fx + tx) * 0.5).toFixed(1);
        const d = 'M ' + fx.toFixed(1) + ' ' + fy.toFixed(1) + ' L ' + mx + ' ' + fy.toFixed(1) + ' L ' + mx + ' ' + ty.toFixed(1) + ' L ' + tx.toFixed(1) + ' ' + ty.toFixed(1);
        pathEl.setAttribute('d', d);
      });
      anchorsSynced = true;
    }
  }
}
function updateDiagrams(t) {
  syncAnchoredConnectors();
  // 1) Animated SVG flow wires & traveling data packets (dynamic length, no orphan dots!)
  const drawProg = Math.min(1, Math.max(0, (t - 0.2) / 0.7));
  document.querySelectorAll('.art-wire').forEach((w) => {
    const len = typeof w.getTotalLength === 'function' ? w.getTotalLength() : 360;
    w.setAttribute('stroke-dasharray', String(len.toFixed(1)));
    w.style.strokeDashoffset = String((len * (1 - drawProg)).toFixed(1));
  });
  document.querySelectorAll('.art-packet').forEach((pkt) => {
    const wire = document.getElementById(pkt.getAttribute('data-wire') || '');
    if (!wire || typeof wire.getTotalLength !== 'function') return;
    const len = wire.getTotalLength();
    const off = Number(pkt.getAttribute('data-offset') || 0);
    const p = ((t * 0.65 + off) % 1);
    const pt = wire.getPointAtLength(len * p);
    pkt.setAttribute('cx', pt.x.toFixed(1));
    pkt.setAttribute('cy', pt.y.toFixed(1));
    pkt.style.opacity = drawProg >= 0.85 ? '1' : '0';
  });
  if (diagGhosting) {
    document.querySelectorAll('.art-packet-ghost').forEach((gh) => {
      const wire = document.getElementById(gh.getAttribute('data-wire') || '');
      if (!wire || typeof wire.getTotalLength !== 'function') return;
      const len = wire.getTotalLength();
      const off = Number(gh.getAttribute('data-offset') || 0);
      const gIdx = Number(gh.getAttribute('data-ghost') || 1);
      const p = ((t * 0.65 + off - gIdx * 0.032) % 1 + 1) % 1;
      const pt = wire.getPointAtLength(len * p);
      gh.setAttribute('cx', pt.x.toFixed(1));
      gh.setAttribute('cy', pt.y.toFixed(1));
      gh.style.opacity = drawProg >= 0.85 ? (gIdx === 1 ? '0.42' : gIdx === 2 ? '0.22' : '0.09') : '0';
    });
  }

  // 2) Orbital cycle-loop rotating arc & active step spotlight
  const arc = document.querySelector('.art-orbit-arc');
  if (arc) {
    arc.style.strokeDashoffset = String((-t * 220).toFixed(1));
    const activeIdx = Math.floor(t * 1.1) % 4;
    document.querySelectorAll('.art-cycle-step').forEach((el, i) => {
      el.style.transform = i === activeIdx ? 'scale(1.06)' : 'scale(1)';
      el.style.boxShadow = i === activeIdx ? '0 20px 45px rgba(234,88,12,0.22)' : '';
    });
    const iterEl = document.getElementById('art-iter-label');
    if (iterEl && iterEl.textContent && iterEl.textContent.includes('ITÉRATION')) {
      iterEl.textContent = 'ITÉRATION ' + (Math.floor(t / 1.4) + 1);
    }
  }

  // 3) Timeline rail playhead scrub
  const railFill = document.querySelector('.art-rail-fill');
  const railHead = document.querySelector('.art-rail-head');
  if (railFill && railHead) {
    const rp = Math.min(1, Math.max(0, (t - 0.2) / Math.min(2.6, diagDur * 0.7)));
    railFill.style.width = (rp * 100).toFixed(1) + '%';
    railHead.style.left = 'calc(' + (rp * 100).toFixed(1) + '% - 12px)';
  }
}`;
}
