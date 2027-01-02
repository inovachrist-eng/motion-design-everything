import { buildLabelCollisionRuntimeJs, isDarkSurface } from './contrast-guard.ts';
import { buildResolvedTokens, type ResolvedColorTokens } from './tokens-resolver.ts';
import type { ArtistiqueSceneSpec, CharacterRigSpec, SceneTimingMetadata } from './types.ts';

export type LayoutFamily =
  | 'editorial-2d'
  | 'cinema-media'
  | 'spatial-3d'
  | 'code-terminal'
  | 'data-viz'
  | 'web-capture';

export interface LayoutRenderContext {
  accentHex: string;
  darkBg: string;
  canvasBg: string;
  inkColor: string;
  mutedColor: string;
  durationSec: number;
  timing?: SceneTimingMetadata;
  characters?: Record<string, CharacterRigSpec>;
  tokens?: ResolvedColorTokens;
}

export interface RegisteredLayout {
  id: string;
  family: LayoutFamily;
  intentTags: string[];
  description: string;
  requiredFields: string[];
  durationSec?: { min: number; ideal: number; max: number };
  tokensUsed?: string[];
  whenToUse?: string;
  avoidWhen?: string;
  sampleScene?: Partial<ArtistiqueSceneSpec>;
  example?: Record<string, unknown>;
  renderHtml?: (scene: ArtistiqueSceneSpec, ctx: LayoutRenderContext) => string;
  runtimeJs?: (scene: ArtistiqueSceneSpec, ctx: LayoutRenderContext) => string;
}

const REGISTRY = new Map<string, RegisteredLayout>();

export function registerLayout(def: RegisteredLayout): void {
  REGISTRY.set(def.id, def);
}

export function getLayout(id: string): RegisteredLayout | undefined {
  return REGISTRY.get(id);
}

export function listLayouts(): RegisteredLayout[] {
  return [...REGISTRY.values()];
}

export function discoverLayouts(intent?: string, family?: LayoutFamily): RegisteredLayout[] {
  const q = (intent || '').trim().toLowerCase();
  return [...REGISTRY.values()].filter((l) => {
    if (family && l.family !== family) return false;
    if (!q) return true;
    return (
      l.id.toLowerCase().includes(q) ||
      l.description.toLowerCase().includes(q) ||
      l.intentTags.some((t) => t.toLowerCase().includes(q))
    );
  });
}

function esc(s: unknown): string {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

// --- Built-in Layout Registry entries across all 6 visual families ---
const BUILTINS: RegisteredLayout[] = [
  { id: 'cinema-title', family: 'cinema-media', intentTags: ['hook', 'intro', 'photo', 'kenburns', 'cinematic'], description: 'Full-bleed cinematic opening with Ken Burns image scrim and hero typography.', requiredFields: ['title'] },
  { id: 'split-story', family: 'cinema-media', intentTags: ['story', 'photo', 'media', 'history'], description: 'Split layout pairing high-res photo/media with structured narrative cards.', requiredFields: ['title'] },
  { id: 'collage-nostalgia', family: 'cinema-media', intentTags: ['archive', 'collage', 'gallery', 'timeline'], description: 'Layered angled photo collage cards with subtle depth drift.', requiredFields: ['title'] },
  { id: 'browser-tour', family: 'web-capture', intentTags: ['website', 'demo', 'live', 'product', 'scroll'], description: 'Crisp 2D browser window displaying a live Playwright capture with smooth scroll waypoints.', requiredFields: ['title'] },
  { id: 'data-chart', family: 'data-viz', intentTags: ['chart', 'benchmark', 'metrics', 'line', 'bar', 'growth'], description: 'Animated SVG line/bar chart bound directly to imports.data JSON datasets.', requiredFields: ['title'] },
  { id: 'editorial-data', family: 'data-viz', intentTags: ['ratio', 'dot-matrix', 'segmented-bar', 'stats'], description: 'Editorial dot-matrix or segmented bar visualization with hatched remaining zones.', requiredFields: ['title'] },
  { id: 'latency-brace', family: 'data-viz', intentTags: ['latency', 'io', 'comparison', 'timeline'], description: 'Dual stacked horizontal timelines highlighting shared I/O wait time.', requiredFields: ['title'] },
  { id: 'code', family: 'code-terminal', intentTags: ['code', 'snippet', 'shiki', 'vscode'], description: 'VS Code-grade Shiki syntax-highlighted CodeSurface with auto-wrap and line focus.', requiredFields: ['code.lines'] },
  { id: 'code-evolution', family: 'code-terminal', intentTags: ['diff', 'refactor', 'before-after', 'migration'], description: 'Semantic Light (legacy) vs Dark (target) side-by-side Shiki code diff.', requiredFields: ['codeDiff.beforeLines', 'codeDiff.afterLines'] },
  { id: 'hybrid-tool-cards', family: 'code-terminal', intentTags: ['cli', 'tools', 'commands', 'terminal'], description: 'White cards embedding dark monospace CLI command bars and status pills.', requiredFields: ['archetypeData.tools'] },
  { id: 'chapter-card', family: 'editorial-2d', intentTags: ['chapter', 'break', 'act', 'respiration'], description: 'High-impact chapter divider with animated accent bar and display title pill.', requiredFields: ['title'] },
  { id: 'punchline', family: 'editorial-2d', intentTags: ['punchline', 'minimal', 'statement', 'conclusion'], description: 'Minimalist statement frame surrounded by generous breathing space.', requiredFields: ['title'] },
  { id: 'strikethrough-stamp', family: 'editorial-2d', intentTags: ['myth', 'refutation', 'stamp', 'correction'], description: 'Animated red strikethrough, ghosting opacity, and spring-loaded tilted stamp.', requiredFields: ['title'] },
  { id: 'decomposition-tree', family: 'editorial-2d', intentTags: ['tree', 'architecture', 'breakdown', 'hierarchy'], description: 'Anchor node connected via orthogonal SVG paths to stacked branch cards.', requiredFields: ['archetypeData.branches'] },
  { id: 'before-after', family: 'editorial-2d', intentTags: ['comparison', 'contrast', 'migration', 'wipe'], description: 'Light legacy card vs dark target card with optional scanner wipe beam.', requiredFields: ['archetypeData.before', 'archetypeData.after'] },
  { id: 'flow-diagram', family: 'editorial-2d', intentTags: ['pipeline', 'flow', 'api', 'routing', 'packets'], description: 'Multi-source Bézier pipeline with traveling data packets converging on target card.', requiredFields: ['flowDiagram.sources'] },
  { id: 'cycle-loop', family: 'editorial-2d', intentTags: ['loop', 'iteration', 'feedback', 'agents'], description: 'Orbital feedback loop with sweeping progress arc and live iteration counter.', requiredFields: ['cycleLoop.steps'] },
  { id: 'timeline-rail', family: 'editorial-2d', intentTags: ['history', 'milestones', 'chronology', 'roadmap'], description: 'Horizontal animated progress rail with playhead and milestone cards.', requiredFields: ['timelineRail.milestones'] },
  { id: 'comparison-arena', family: 'editorial-2d', intentTags: ['languages', 'versus', 'grid', 'logos'], description: 'Side-by-side showcase cards with unboxed official brand logos.', requiredFields: ['comparisonArena.items'] },
  { id: 'comparison-matrix', family: 'editorial-2d', intentTags: ['matrix', 'table', 'features', 'audit'], description: 'Structured comparison table with high-contrast checks, error pills, and hatched cells.', requiredFields: ['archetypeData.rows'] },
  { id: 'migration-grid', family: 'editorial-2d', intentTags: ['modules', 'migration', 'progress', 'checklist'], description: 'Directory perimeter tracking progressive module migration with live counter.', requiredFields: ['archetypeData.items'] },
  { id: 'inline-char-diff', family: 'editorial-2d', intentTags: ['bug', 'diff', 'precision', 'logic'], description: 'Side-by-side strings highlighting subtle critical logic bugs.', requiredFields: ['title'] },
  { id: 'isometric-voxel', family: 'spatial-3d', intentTags: ['3d', 'isometric', 'voxel', 'layers', 'stack'], description: 'Multi-face isometric 3D SVG layer stack over a dashed wireframe grid.', requiredFields: ['title'] },
  {
    id: 'spatial-3d',
    family: 'spatial-3d',
    intentTags: ['3d', 'webgl', 'canvas', 'orbit', 'spatial', 'network', 'architecture', 'nodes'],
    description: 'Deterministic 3D orbital stage (Canvas 3D projection driven by seekTo(t)) with depth-sorted nodes, glowing edges, and floating labels.',
    requiredFields: ['title'],
    example: {
      nodes: [
        { label: 'Core Rust', role: 'primary', x: 0, y: 0, z: 0 },
        { label: 'Scanner', role: 'node', x: -190, y: -60, z: 90 },
        { label: 'Vite Plugin', role: 'node', x: 190, y: 60, z: -80 },
      ],
    },
    renderHtml: (scene, ctx) => {
      const tokens =
        ctx.tokens ||
        buildResolvedTokens({
          canvas: ctx.canvasBg,
          cardDark: ctx.darkBg,
          ink: ctx.inkColor,
          muted: ctx.mutedColor,
          accent: ctx.accentHex,
        });
      const darkCanvas = isDarkSurface(tokens.canvas);
      const titleColor = darkCanvas ? tokens.inkOnDark : tokens.ink;
      const mutedColor = darkCanvas ? 'rgba(245,245,246,0.74)' : tokens.inkMuted;
      const pillBg = darkCanvas ? 'rgba(255,255,255,0.09)' : 'rgba(24,26,32,0.06)';
      const pillBorder = darkCanvas ? 'rgba(255,255,255,0.18)' : 'rgba(24,26,32,0.14)';
      const d = (scene.archetypeData || {}) as Record<string, any>;
      const nodes = Array.isArray(d.nodes) && d.nodes.length
        ? d.nodes
        : [
            { label: 'Core Node', color: tokens.accent, size: 34, x: 0, y: 0, z: 0 },
            { label: 'Flux A', color: tokens.success, size: 22, x: -200, y: -70, z: 110 },
            { label: 'Flux B', color: tokens.inkOnDark, size: 22, x: 210, y: -50, z: -90 },
            { label: 'Flux C', color: tokens.warning, size: 20, x: -120, y: 110, z: -120 },
            { label: 'Sortie', color: tokens.accent, size: 20, x: 150, y: 100, z: 130 },
          ];
      return `<div class="relative z-10 w-full max-w-[1620px] mx-auto grid grid-cols-12 items-center gap-10" data-spatial-surface="${darkCanvas ? 'dark' : 'light'}">
        <div class="col-span-5">
          ${scene.badge ? `<div class="art-item inline-flex items-center gap-2 px-4 py-1.5 rounded-full text-sm font-mono font-bold mb-5 border" style="border-color:${pillBorder};background:${pillBg};color:${titleColor};">${esc(scene.badge.text)}</div>` : ''}
          <h1 class="art-item text-6xl font-black tracking-tight leading-[1.06]" style="color:${titleColor};">${esc(scene.title)}</h1>
          ${scene.subtitle ? `<p class="art-item mt-5 text-2xl leading-relaxed" style="color:${mutedColor};">${esc(scene.subtitle)}</p>` : ''}
          <div class="art-item mt-7 flex flex-wrap gap-3">
            ${nodes.slice(0, 4).map((n: any) => `<span class="px-3.5 py-1.5 rounded-lg font-mono text-sm font-semibold border" style="border-color:${pillBorder};background:${pillBg};color:${titleColor};">${esc(n.label)}</span>`).join('')}
          </div>
        </div>
        <div class="col-span-7 flex items-center justify-center">
          <div class="relative w-full h-[560px] rounded-3xl border overflow-hidden" style="border-color:${pillBorder};background:radial-gradient(circle at 50% 45%, color-mix(in srgb, ${tokens.accent} 18%, ${tokens.surfaceDark}), #050608 82%);box-shadow:0 30px 90px rgba(0,0,0,0.42);">
            <canvas id="art-spatial-3d" width="940" height="560" data-nodes='${JSON.stringify(nodes).replace(/'/g, '&#39;')}' data-accent="${tokens.accent}" data-ghosting="${scene.motionBlur === 'ghosting' || scene.motionBlur === 'auto' ? '1' : '0'}" style="display:block;width:100%;height:100%;"></canvas>
          </div>
        </div>
      </div>`;
    },
    runtimeJs: () => `${buildLabelCollisionRuntimeJs()}
function updateSpatial3D(t) {
  const cv = document.getElementById('art-spatial-3d');
  if (!cv) return;
  const g = cv.getContext('2d');
  if (!g) return;
  const W = cv.width, H = cv.height, cx = W / 2, cy = H / 2;
  const accent = cv.dataset.accent || '#2563EB';
  let nodes = [];
  try { nodes = JSON.parse(cv.dataset.nodes || '[]'); } catch { return; }
  g.clearRect(0, 0, W, H);

  // Subtle orbital ring grid in 3D space
  const rotY = t * 0.42;
  const rotX = 0.28 + Math.sin(t * 0.35) * 0.08;
  const fov = 620;
  function proj(x, y, z) {
    const cy1 = Math.cos(rotY), sy1 = Math.sin(rotY);
    const x1 = x * cy1 - z * sy1;
    const z1 = x * sy1 + z * cy1;
    const cx1 = Math.cos(rotX), sx1 = Math.sin(rotX);
    const y2 = y * cx1 - z1 * sx1;
    const z2 = y * sx1 + z1 * cx1;
    const scale = fov / (fov + z2 + 320);
    return { x: cx + x1 * scale, y: cy + y2 * scale, s: scale, z: z2 };
  }

  // Draw equatorial orbital ellipse
  g.save();
  g.strokeStyle = 'rgba(255,255,255,0.12)';
  g.lineWidth = 1.5;
  g.beginPath();
  for (let a = 0; a <= 64; a++) {
    const ang = (a / 64) * Math.PI * 2;
    const p = proj(Math.cos(ang) * 240, 0, Math.sin(ang) * 240);
    if (a === 0) g.moveTo(p.x, p.y); else g.lineTo(p.x, p.y);
  }
  g.stroke();
  g.restore();

  const pts = nodes.map((n, i) => {
    const p = proj(n.x || 0, (n.y || 0) + Math.sin(t * 1.1 + i) * 10, n.z || 0);
    return { ...n, ...p, idx: i };
  });

  // Edges connecting core (0) to satellites + ring neighbors
  for (let i = 1; i < pts.length; i++) {
    const a = pts[0], b = pts[i];
    g.strokeStyle = 'rgba(255,255,255,0.22)';
    g.lineWidth = 2;
    g.beginPath();
    g.moveTo(a.x, a.y);
    g.lineTo(b.x, b.y);
    g.stroke();
    // Traveling signal dot (+ optional 3-tap ghost trail)
    const u = (t * 0.6 + i * 0.23) % 1;
    if (cv.dataset.ghosting === '1') {
      for (let gh = 3; gh >= 1; gh--) {
        const gu = ((u - gh * 0.045) % 1 + 1) % 1;
        g.save();
        g.globalAlpha = gh === 1 ? 0.42 : gh === 2 ? 0.22 : 0.09;
        g.fillStyle = accent;
        g.beginPath();
        g.arc(a.x + (b.x - a.x) * gu, a.y + (b.y - a.y) * gu, 4.6 - gh * 0.8, 0, Math.PI * 2);
        g.fill();
        g.restore();
      }
    }
    const dx = a.x + (b.x - a.x) * u;
    const dy = a.y + (b.y - a.y) * u;
    g.fillStyle = accent;
    g.beginPath();
    g.arc(dx, dy, 4.5, 0, Math.PI * 2);
    g.fill();
  }

  // Depth-sorted 3D spheres with specular highlight + collision-resolved labels
  pts.sort((a, b) => b.z - a.z);
  const labelBoxes = [];
  for (const p of pts) {
    const r = (p.size || 24) * p.s;
    const col = p.color || accent;
    const grd = g.createRadialGradient(p.x - r * 0.35, p.y - r * 0.35, r * 0.1, p.x, p.y, r * 1.3);
    grd.addColorStop(0, '#FFFFFF');
    grd.addColorStop(0.28, col);
    grd.addColorStop(1, 'rgba(0,0,0,0.65)');
    g.fillStyle = grd;
    g.beginPath();
    g.arc(p.x, p.y, r, 0, Math.PI * 2);
    g.fill();
    const fontSize = Math.max(12, Math.round(15 * p.s));
    g.font = '700 ' + fontSize + 'px "JetBrains Mono", monospace';
    const text = String(p.label || '');
    const tw = Math.max(40, g.measureText(text).width + 14);
    labelBoxes.push({
      text,
      fontSize,
      x: p.x,
      y: p.y + r + 22,
      w: tw,
      h: fontSize + 10,
      anchorX: p.x,
      anchorY: p.y + r + 2,
      moved: false,
    });
  }
  mdeResolveLabelCollisions(labelBoxes, W, H, 10);
  for (const lb of labelBoxes) {
    if (lb.moved) {
      g.strokeStyle = 'rgba(255,255,255,0.28)';
      g.lineWidth = 1;
      g.beginPath();
      g.moveTo(lb.anchorX, lb.anchorY);
      g.lineTo(lb.x, lb.y - lb.h * 0.45);
      g.stroke();
    }
    g.font = '700 ' + lb.fontSize + 'px "JetBrains Mono", monospace';
    g.textAlign = 'center';
    g.fillStyle = 'rgba(8,10,14,0.72)';
    g.beginPath();
    if (typeof g.roundRect === 'function') {
      g.roundRect(lb.x - lb.w * 0.5, lb.y - lb.h * 0.68, lb.w, lb.h, 6);
    } else {
      g.rect(lb.x - lb.w * 0.5, lb.y - lb.h * 0.68, lb.w, lb.h);
    }
    g.fill();
    g.fillStyle = 'rgba(255,255,255,0.96)';
    g.fillText(lb.text, lb.x, lb.y);
  }
}`,
  },
];

for (const def of BUILTINS) registerLayout(def);
