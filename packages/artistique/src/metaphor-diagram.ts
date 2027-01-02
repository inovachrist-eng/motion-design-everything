/**
 * MDE v6.5 Documentary Flat Vector Metaphor Engine (`metaphor-diagram`).
 * Turns abstract economic/systemic/historical narration into living visual metaphors:
 * - `closed-circuit`: circulating institutional loop (Treasury, Banks, Central Bank, Households)
 * - `balance-scale`: spring-damped macro balance beam comparing two weights
 * - `age-pyramid`: animated demographic pyramid morphing between two eras
 * - `pressure-gauge`: macro indicator dial (inflation, rates, FX) with threshold zones
 * - `horizon-timeline`: panoramic gliding historical timeline with camera pan
 *
 * Zero hardcoded hex colors: 100% resolved from `tokens.mde.json`.
 */
import { isDarkSurface } from './contrast-guard.ts';
import { registerLayout, type LayoutRenderContext } from './layout-registry.ts';
import { buildResolvedTokens, resolveTokenColor, type ResolvedColorTokens } from './tokens-resolver.ts';
import type { ArtistiqueSceneSpec } from './types.ts';

import { formatFrenchTypography as fmtFr } from './typography.ts';

function esc(s: unknown): string {
  return fmtFr(s);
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

function renderHeader(scene: ArtistiqueSceneSpec, tokens: ResolvedColorTokens, darkCanvas: boolean): string {
  const titleCol = darkCanvas ? tokens.inkOnDark : tokens.ink;
  const mutedCol = darkCanvas ? 'rgba(245,245,246,0.74)' : tokens.inkMuted;
  return `<div class="mb-8 flex items-end justify-between gap-8">
    <div>
      ${scene.badge ? `<div data-cue-target="badge" class="art-item mb-3 inline-flex px-4 py-1 rounded-full font-mono text-xs font-bold uppercase tracking-widest" style="background:${tokens.accent};color:${tokens.inkOnDark};">${esc(scene.badge.text)}</div>` : ''}
      <h1 data-cue-target="title" class="art-item text-5xl font-black tracking-tight leading-[1.08]" style="font-family:var(--font-display), serif;color:${titleCol};text-wrap:balance;">${esc(scene.title)}</h1>
      ${scene.subtitle ? `<p data-cue-target="subtitle" class="art-item mt-3 text-xl max-w-4xl leading-relaxed" style="color:${mutedCol};">${esc(scene.subtitle)}</p>` : ''}
    </div>
    ${scene.sourceTag ? `<div data-cue-target="sourceTag" class="font-mono text-xs px-3 py-1.5 rounded border-l-2 shrink-0" style="background:${tokens.surface};color:${tokens.inkMuted};border-color:${tokens.accent};">${esc(scene.sourceTag)}</div>` : ''}
  </div>`;
}

export function renderMetaphorDiagramHtml(scene: ArtistiqueSceneSpec, ctx: LayoutRenderContext): string {
  const tokens = getTokens(ctx);
  const darkCanvas = isDarkSurface(tokens.canvas);
  const data = (scene.content || scene.archetypeData || {}) as Record<string, any>;
  const kind = String(data.kind || 'closed-circuit');
  const header = renderHeader(scene, tokens, darkCanvas);

  // 1. Closed Circuit (Institutional Flow Loop)
  if (kind === 'closed-circuit') {
    const nodes: Array<{ label: string; sub?: string; tone?: string }> =
      Array.isArray(data.nodes) && data.nodes.length >= 3
        ? data.nodes.slice(0, 4)
        : [
            { label: 'État', sub: 'Émet des titres', tone: 'ink' },
            { label: 'Banques', sub: 'Collectent l’épargne', tone: 'secondary' },
            { label: 'Banque Centrale', sub: 'Rachète la dette', tone: 'accent' },
            { label: 'Ménages', sub: 'Épargne domestique', tone: 'success' },
          ];
    const edgeLabels: string[] = Array.isArray(data.flows) ? data.flows : ['Obligations', 'Liquidités', 'Intérêts', 'Épargne'];
    const pos = [
      { x: 260, y: 120 },
      { x: 1120, y: 120 },
      { x: 1120, y: 400 },
      { x: 260, y: 400 },
    ];
    const activeNodes = nodes.length === 3 ? [pos[0], pos[1], { x: 690, y: 400 }] : pos;
    const pathData = activeNodes.map((p, i) => {
      const n = activeNodes[(i + 1) % activeNodes.length];
      const mx = (p.x + n.x) / 2;
      const my = (p.y + n.y) / 2;
      const cx = mx + (n.y - p.y) * 0.14;
      const cy = my - (n.x - p.x) * 0.14;
      return { d: `M ${p.x} ${p.y} Q ${cx.toFixed(1)} ${cy.toFixed(1)} ${n.x} ${n.y}`, label: edgeLabels[i] || '', lx: cx, ly: cy };
    });

    return `<div class="relative z-10 w-full max-w-[1600px] mx-auto" data-metaphor-kind="closed-circuit">
      ${header}
      <div class="relative rounded-3xl border overflow-hidden p-4" style="background:${tokens.surface};border-color:${tokens.connector};box-shadow:0 18px 46px rgba(15,18,24,0.08);">
        <svg viewBox="0 0 1380 520" class="w-full h-[500px] overflow-visible">
          ${pathData
            .map(
              (pt, i) => `<g data-cue-target="flows[${i}]">
                <path class="art-meta-wire" id="meta-path-${i}" d="${pt.d}" fill="none" stroke="${i % 2 === 0 ? tokens.accent : tokens.secondary}" stroke-width="5" stroke-linecap="round" stroke-dasharray="14 10" />
                <circle class="art-meta-packet" data-path="meta-path-${i}" data-phase="${(i * 0.25).toFixed(2)}" r="9" fill="${i % 2 === 0 ? tokens.accent : tokens.warning}" />
                ${pt.label ? `<rect x="${(pt.lx - 108).toFixed(1)}" y="${(pt.ly - 21).toFixed(1)}" width="216" height="42" rx="21" fill="${tokens.canvas}" stroke="${tokens.connector}" stroke-width="2" />
                <text x="${pt.lx.toFixed(1)}" y="${(pt.ly + 7).toFixed(1)}" text-anchor="middle" font-family="var(--font-mono), monospace" font-size="19" font-weight="800" fill="${tokens.ink}">${esc(pt.label)}</text>` : ''}
              </g>`,
            )
            .join('')}
          ${nodes
            .map((node, i) => {
              const p = activeNodes[i];
              const col = resolveTokenColor(node.tone, tokens, i === 2 ? 'accent' : 'secondary');
              return `<g class="art-card" data-cue-target="nodes[${i}]" transform="translate(${p.x - 158}, ${p.y - 58})">
                <rect width="316" height="116" rx="20" fill="${col === tokens.ink ? tokens.ink : tokens.surface}" stroke="${col}" stroke-width="3.5" />
                <circle cx="38" cy="58" r="18" fill="${col}" />
                <text x="38" y="64" text-anchor="middle" font-family="var(--font-mono), monospace" font-size="15" font-weight="800" fill="${col === tokens.ink ? tokens.canvas : tokens.inkOnDark}">${i + 1}</text>
                <text x="72" y="48" font-family="var(--font-display), sans-serif" font-size="22" font-weight="900" fill="${col === tokens.ink ? tokens.canvas : tokens.ink}">${esc(node.label)}</text>
                ${node.sub ? `<text x="72" y="79" font-family="var(--font-body), sans-serif" font-size="17" fill="${col === tokens.ink ? tokens.surfaceDark : tokens.inkMuted}">${esc(node.sub)}</text>` : ''}
              </g>`;
            })
            .join('')}
          ${data.centerMetric ? `<g data-cue-target="content.center" transform="translate(690, 260)">
            <circle r="76" fill="${tokens.surfaceDark}" stroke="${tokens.accent}" stroke-width="4" />
            <text y="-4" text-anchor="middle" font-family="var(--font-mono), monospace" font-size="30" font-weight="900" fill="${tokens.inkOnDark}">${esc(data.centerMetric)}</text>
            <text y="24" text-anchor="middle" font-family="var(--font-mono), monospace" font-size="13" fill="rgba(245,245,246,0.75)">${esc(data.centerLabel || 'BOUCLE INTERNE')}</text>
          </g>` : ''}
        </svg>
      </div>
    </div>`;
  }

  // 2. Balance Scale (Macroeconomic Weight Comparison)
  if (kind === 'balance-scale') {
    const left = data.left || { label: 'Dette Publique', value: '260 % PIB', weight: 1.0, tone: 'accent' };
    const right = data.right || { label: 'Épargne Domestique', value: 'Actifs nets', weight: 0.65, tone: 'secondary' };
    const tiltTarget = Math.max(-14, Math.min(14, (Number(right.weight ?? 0.6) - Number(left.weight ?? 1.0)) * 22));
    const colL = resolveTokenColor(left.tone, tokens, 'accent');
    const colR = resolveTokenColor(right.tone, tokens, 'secondary');
    return `<div class="relative z-10 w-full max-w-[1600px] mx-auto" data-metaphor-kind="balance-scale">
      ${header}
      <div class="relative rounded-3xl border overflow-hidden p-6" style="background:${tokens.surface};border-color:${tokens.connector};box-shadow:0 18px 46px rgba(15,18,24,0.08);">
        <svg viewBox="0 0 1360 490" class="w-full h-[490px] overflow-visible">
          <line x1="120" y1="440" x2="1240" y2="440" stroke="${tokens.connector}" stroke-width="4" stroke-linecap="round" />
          <polygon points="680,150 740,440 620,440" fill="${tokens.surfaceDark}" />
          <circle cx="680" cy="150" r="22" fill="${tokens.accent}" />
          <g class="art-meta-beam" data-cue-target="content.beam" data-tilt="${tiltTarget.toFixed(1)}" transform="rotate(0, 680, 150)">
            <rect x="230" y="138" width="900" height="24" rx="12" fill="${tokens.ink}" />
            <g data-cue-target="content.left" transform="translate(260, 162)">
              <line x1="0" y1="0" x2="-60" y2="140" stroke="${tokens.inkMuted}" stroke-width="4" />
              <line x1="0" y1="0" x2="60" y2="140" stroke="${tokens.inkMuted}" stroke-width="4" />
              <rect x="-150" y="136" width="300" height="106" rx="18" fill="${colL}" />
              <text x="0" y="182" text-anchor="middle" font-family="var(--font-mono), monospace" font-size="38" font-weight="900" fill="${tokens.inkOnDark}">${esc(left.value)}</text>
              <text x="0" y="218" text-anchor="middle" font-family="var(--font-display), sans-serif" font-size="22" font-weight="700" fill="${tokens.inkOnDark}">${esc(left.label)}</text>
            </g>
            <g data-cue-target="content.right" transform="translate(1100, 162)">
              <line x1="0" y1="0" x2="-60" y2="140" stroke="${tokens.inkMuted}" stroke-width="4" />
              <line x1="0" y1="0" x2="60" y2="140" stroke="${tokens.inkMuted}" stroke-width="4" />
              <rect x="-150" y="136" width="300" height="106" rx="18" fill="${colR}" />
              <text x="0" y="182" text-anchor="middle" font-family="var(--font-mono), monospace" font-size="38" font-weight="900" fill="${tokens.inkOnDark}">${esc(right.value)}</text>
              <text x="0" y="218" text-anchor="middle" font-family="var(--font-display), sans-serif" font-size="22" font-weight="700" fill="${tokens.inkOnDark}">${esc(right.label)}</text>
            </g>
          </g>
        </svg>
      </div>
    </div>`;
  }

  // 3. Age Pyramid (Demographic Shift)
  if (kind === 'age-pyramid') {
    const cohorts: Array<{ age: string; early: number; late: number }> =
      Array.isArray(data.cohorts) && data.cohorts.length
        ? data.cohorts
        : [
            { age: '75+', early: 18, late: 54 },
            { age: '60-74', early: 36, late: 74 },
            { age: '45-59', early: 62, late: 68 },
            { age: '30-44', early: 76, late: 52 },
            { age: '15-29', early: 84, late: 38 },
            { age: '0-14', early: 72, late: 28 },
          ];
    const fromYear = String(data.fromYear || '1990');
    const toYear = String(data.toYear || '2025');
    return `<div class="relative z-10 w-full max-w-[1600px] mx-auto" data-metaphor-kind="age-pyramid">
      ${header}
      <div class="rounded-3xl border p-10" style="background:${tokens.surface};border-color:${tokens.connector};box-shadow:0 18px 46px rgba(15,18,24,0.08);">
        <div class="flex items-center justify-between mb-6 font-mono text-lg font-bold">
          <span style="color:${tokens.secondary};">◄ ${esc(fromYear)}</span>
          <span data-cue-target="content.metric" class="px-5 py-1.5 rounded-full" style="background:${tokens.surfaceDark};color:${tokens.inkOnDark};">${esc(data.metric || 'Choc démographique')}</span>
          <span style="color:${tokens.accent};">${esc(toYear)} ►</span>
        </div>
        <div class="space-y-4">
          ${cohorts
            .map(
              (c, ci) => `<div data-cue-target="cohorts[${ci}]" class="art-card grid grid-cols-12 items-center gap-4">
                <div class="col-span-5 flex justify-end">
                  <div class="art-pyr-bar h-11 rounded-l-xl" data-target-w="${Math.min(100, c.early)}" style="width:0%;background:${tokens.secondary};"></div>
                </div>
                <div class="col-span-2 text-center font-mono text-lg font-extrabold" style="color:${tokens.ink};">${esc(c.age)}</div>
                <div class="col-span-5 flex justify-start">
                  <div class="art-pyr-bar h-11 rounded-r-xl" data-target-w="${Math.min(100, c.late)}" style="width:0%;background:${tokens.accent};"></div>
                </div>
              </div>`,
            )
            .join('')}
        </div>
      </div>
    </div>`;
  }

  // 4. Pressure Gauge (Rates / Inflation / FX)
  if (kind === 'pressure-gauge') {
    const value = Math.max(0, Math.min(100, Number(data.valuePct ?? 72)));
    const reading = String(data.reading || '155 ¥ / $');
    const leftLabel = String(data.minLabel || 'Déflation');
    const rightLabel = String(data.maxLabel || 'Tension');
    const markers: Array<{ label: string; value: string; tone?: string }> = Array.isArray(data.markers)
      ? data.markers
      : [
          { label: 'Taux directeur', value: '0,25 %', tone: 'secondary' },
          { label: 'Inflation cible', value: '2,0 %', tone: 'warning' },
          { label: 'Change Yen', value: reading, tone: 'accent' },
        ];
    return `<div class="relative z-10 w-full max-w-[1600px] mx-auto" data-metaphor-kind="pressure-gauge">
      ${header}
      <div class="grid grid-cols-12 items-center gap-10">
        <div data-cue-target="content.gauge" class="col-span-7 rounded-3xl border p-8 flex flex-col items-center" style="background:${tokens.surface};border-color:${tokens.connector};">
          <svg viewBox="0 0 600 340" class="w-full max-w-[600px] overflow-visible">
            <path d="M 70 280 A 230 230 0 0 1 530 280" fill="none" stroke="rgba(24,26,32,0.10)" stroke-width="44" stroke-linecap="round" />
            <path class="art-gauge-arc" data-pct="${value}" d="M 70 280 A 230 230 0 0 1 530 280" fill="none" stroke="${tokens.accent}" stroke-width="44" stroke-linecap="round" stroke-dasharray="0 740" />
            <g class="art-gauge-needle" data-angle="${(-90 + (value / 100) * 180).toFixed(1)}" transform="rotate(-90, 300, 280)">
              <line x1="300" y1="280" x2="300" y2="88" stroke="${tokens.ink}" stroke-width="10" stroke-linecap="round" />
              <circle cx="300" cy="280" r="22" fill="${tokens.ink}" />
              <circle cx="300" cy="280" r="9" fill="${tokens.accent}" />
            </g>
            <text x="70" y="324" text-anchor="middle" font-family="var(--font-mono), monospace" font-size="18" font-weight="700" fill="${tokens.inkMuted}">${esc(leftLabel)}</text>
            <text x="530" y="324" text-anchor="middle" font-family="var(--font-mono), monospace" font-size="18" font-weight="700" fill="${tokens.accent}">${esc(rightLabel)}</text>
          </svg>
          <div data-cue-target="content.reading" class="mt-2 font-mono text-5xl font-black" style="color:${tokens.ink};">${esc(reading)}</div>
        </div>
        <div class="col-span-5 flex flex-col gap-5">
          ${markers
            .map(
              (m, mi) => `<div data-cue-target="markers[${mi}]" class="art-card rounded-2xl border p-6 flex items-center justify-between" style="background:${tokens.surface};border-color:${tokens.connector};">
                <span class="text-xl font-bold" style="color:${tokens.ink};">${esc(m.label)}</span>
                <span class="font-mono text-2xl font-black" style="color:${resolveTokenColor(m.tone, tokens, 'accent')};">${esc(m.value)}</span>
              </div>`,
            )
            .join('')}
        </div>
      </div>
    </div>`;
  }

  // 5. Horizon Timeline (Panoramic gliding narrative track)
  const events: Array<{ year: string; title: string; detail?: string; tone?: string }> =
    Array.isArray(data.events) && data.events.length
      ? data.events
      : [
          { year: '1989', title: 'Bulle financière', detail: 'Sommet du Nikkei' },
          { year: '1999', title: 'Taux zéro', detail: 'Début de la politique ZIRP' },
          { year: '2013', title: 'Abenomics', detail: 'Achats massifs BoJ' },
          { year: '2024', title: 'Fin des taux négatifs', detail: 'Normalisation prudente' },
        ];
  return `<div class="relative z-10 w-full max-w-[1620px] mx-auto overflow-hidden" data-metaphor-kind="horizon-timeline">
    ${header}
    <div class="relative rounded-3xl border p-10 overflow-hidden" style="background:${tokens.surface};border-color:${tokens.connector};">
      <div data-cue-target="content.track" class="relative h-[4px] w-full rounded-full mb-10" style="background:${tokens.connector};">
        <div class="art-meta-track-fill h-full rounded-full" style="width:0%;background:${tokens.accent};"></div>
      </div>
      <div class="art-meta-pan grid gap-6" style="grid-template-columns:repeat(${Math.min(5, events.length)}, minmax(0, 1fr));">
        ${events
          .map(
            (ev, i) => `<div data-cue-target="events[${i}]" class="art-card rounded-2xl border p-6" style="background:${tokens.canvas};border-color:${i === events.length - 1 ? tokens.accent : tokens.connector};">
              <div class="font-mono text-3xl font-black mb-2" style="color:${resolveTokenColor(ev.tone, tokens, i % 2 === 0 ? 'accent' : 'secondary')};">${esc(ev.year)}</div>
              <div class="text-2xl font-extrabold mb-2" style="color:${tokens.ink};">${esc(ev.title)}</div>
              ${ev.detail ? `<p class="text-base leading-relaxed" style="color:${tokens.inkMuted};">${esc(ev.detail)}</p>` : ''}
            </div>`,
          )
          .join('')}
      </div>
    </div>
  </div>`;
}

export function buildMetaphorDiagramRuntimeJs(durationSec: number): string {
  const dur = Math.max(1.5, durationSec).toFixed(3);
  return `
function updateMetaphorDiagram(t) {
  const dur = ${dur};
  // 1. Closed-circuit continuous dash flow + traveling packets
  document.querySelectorAll('.art-meta-wire').forEach((w, idx) => {
    w.setAttribute('stroke-dashoffset', String((-(t * (48 + idx * 4))).toFixed(1)));
  });
  document.querySelectorAll('.art-meta-packet').forEach((dot) => {
    const pid = dot.getAttribute('data-path');
    const pathEl = pid ? document.getElementById(pid) : null;
    if (!pathEl || typeof pathEl.getTotalLength !== 'function') return;
    const len = pathEl.getTotalLength();
    const phase = Number(dot.getAttribute('data-phase') || 0);
    const u = ((t * 0.34 + phase) % 1 + 1) % 1;
    const pt = pathEl.getPointAtLength(u * len);
    dot.setAttribute('cx', pt.x.toFixed(1));
    dot.setAttribute('cy', pt.y.toFixed(1));
  });

  // 2. Balance scale damped spring tilt
  const beam = document.querySelector('.art-meta-beam');
  if (beam) {
    const target = Number(beam.getAttribute('data-tilt') || 0);
    const p = Math.min(1, Math.max(0, t / 1.4));
    const damped = 1 - Math.exp(-4.2 * p) * Math.cos(8.5 * p);
    const wobble = Math.sin(t * 1.4) * 0.6;
    beam.setAttribute('transform', 'rotate(' + (target * damped + wobble).toFixed(2) + ', 680, 150)');
  }

  // 3. Age pyramid smooth bar expansion
  const pyrP = Math.min(1, Math.max(0, (t - 0.15) / Math.min(1.6, dur * 0.36)));
  const pyrEase = 1 - Math.pow(1 - pyrP, 3);
  document.querySelectorAll('.art-pyr-bar').forEach((bar) => {
    const tw = Number(bar.getAttribute('data-target-w') || 40);
    bar.style.width = (tw * pyrEase).toFixed(1) + '%';
  });

  // 4. Pressure gauge arc + needle spring
  const arc = document.querySelector('.art-gauge-arc');
  const needle = document.querySelector('.art-gauge-needle');
  if (arc && needle) {
    const pct = Number(arc.getAttribute('data-pct') || 60);
    const gp = Math.min(1, Math.max(0, (t - 0.12) / 1.25));
    const gEase = 1 - Math.exp(-4.5 * gp) * Math.cos(7.2 * gp);
    const arcLen = 722.5 * (pct / 100) * Math.min(1.04, gEase);
    arc.setAttribute('stroke-dasharray', arcLen.toFixed(1) + ' 740');
    const targetAng = Number(needle.getAttribute('data-angle') || 0);
    needle.setAttribute('transform', 'rotate(' + (-90 + (targetAng + 90) * gEase).toFixed(2) + ', 300, 280)');
  }

  // 5. Horizon timeline progress bar
  const fill = document.querySelector('.art-meta-track-fill');
  if (fill) {
    const tp = Math.min(1, Math.max(0, t / Math.max(1.2, dur * 0.72)));
    fill.style.width = (tp * 100).toFixed(1) + '%';
  }
}`;
}

registerLayout({
  id: 'metaphor-diagram',
  family: 'editorial-2d',
  intentTags: ['metaphor', 'circuit', 'balance', 'pyramid', 'gauge', 'documentary', 'economy', 'flat-vector'],
  description: 'Animated documentary flat vector metaphors (closed-circuit, balance-scale, age-pyramid, pressure-gauge, horizon-timeline).',
  requiredFields: ['title', 'content.kind'],
  durationSec: { min: 6, ideal: 14, max: 28 },
  tokensUsed: ['canvas', 'surface', 'surfaceDark', 'ink', 'inkMuted', 'inkOnDark', 'accent', 'secondary', 'warning', 'connector'],
  whenToUse: 'Use whenever narration explains an economic, systemic, demographic, or causal mechanism instead of falling back to KPI cards.',
  avoidWhen: 'Avoid for single-word punchlines or verbatim code listings.',
  sampleScene: {
    id: 'demo-metaphor',
    layout: 'metaphor-diagram',
    title: 'La boucle fermée de la dette',
    content: { kind: 'closed-circuit', centerMetric: '90 %', centerLabel: 'DOMESTIQUE' },
  },
  renderHtml: renderMetaphorDiagramHtml,
  runtimeJs: (_scene, ctx) => buildMetaphorDiagramRuntimeJs(ctx.durationSec),
});
