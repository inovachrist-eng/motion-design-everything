import { pathToFileURL } from 'node:url';
import type { ArtistiqueMood } from './types.ts';

export type BackgroundLayerType =
  | 'solid'
  | 'animated-gradient'
  | 'mesh-aurora'
  | 'grid-pulse'
  | 'particles'
  | 'image-kenburns'
  | 'video';

export interface BackgroundLayerSpec {
  type: BackgroundLayerType;
  color?: string;
  colors?: string[];
  src?: string;
  mediaRef?: string;
  opacity?: number;
  scrim?: number;
  speed?: number;
  count?: number;
  zoomFrom?: number;
  zoomTo?: number;
}

export interface BackgroundSequenceItem extends BackgroundLayerSpec {
  startSec: number;
  fadeSec?: number;
}

export type SceneBackgroundSpec =
  | string
  | BackgroundLayerSpec
  | { type: 'sequence'; items: BackgroundSequenceItem[] };

function toSrc(p?: string): string {
  if (!p) return '';
  if (p.startsWith('http://') || p.startsWith('https://') || p.startsWith('file://') || p.startsWith('data:')) {
    return p;
  }
  return pathToFileURL(p).href;
}

export function getDefaultAnimatedBackground(mood: ArtistiqueMood): BackgroundLayerSpec {
  switch (mood) {
    case 'nostalgia-warm':
      return {
        type: 'mesh-aurora',
        color: '#FAF6EE',
        colors: ['rgba(245,158,11,0.20)', 'rgba(234,88,12,0.14)', 'rgba(217,119,6,0.12)'],
        speed: 1,
      };
    case 'oxide-rust':
      return {
        type: 'grid-pulse',
        color: '#090B12',
        colors: ['rgba(56,189,248,0.18)', 'rgba(249,115,22,0.14)'],
        speed: 1.1,
      };
    case 'midnight-blue':
      return {
        type: 'particles',
        color: '#060914',
        colors: ['rgba(59,130,246,0.28)', 'rgba(16,185,129,0.22)'],
        count: 18,
        speed: 1,
      };
    case 'dark-studio':
      return {
        type: 'mesh-aurora',
        color: '#05060A',
        colors: ['rgba(37,99,235,0.22)', 'rgba(16,185,129,0.16)', 'rgba(139,92,246,0.14)'],
        speed: 1,
      };
    case 'light-editorial':
    default:
      return {
        type: 'mesh-aurora',
        color: '#FFFFFF',
        colors: ['rgba(37,99,235,0.13)', 'rgba(16,185,129,0.11)', 'rgba(56,189,248,0.10)'],
        speed: 0.9,
      };
  }
}

function renderSingleLayerHtml(layer: BackgroundLayerSpec, idx: number, initialOpacity: number): string {
  const op = layer.opacity ?? initialOpacity;
  const speed = layer.speed ?? 1;
  const baseAttr = `class="art-bg-layer" data-bg-idx="${idx}" data-bg-type="${layer.type}" data-bg-speed="${speed}" style="position:absolute;inset:0;overflow:hidden;pointer-events:none;opacity:${op};"`;

  if (layer.type === 'solid') {
    return `<div ${baseAttr}><div style="position:absolute;inset:0;background:${layer.color || '#090B12'};"></div></div>`;
  }

  if (layer.type === 'animated-gradient') {
    const c = layer.colors?.length ? layer.colors : ['#0F172A', '#1E3A8A', '#064E3B'];
    return `<div ${baseAttr}>
      <div class="art-bg-grad" style="position:absolute;inset:-25%;background:linear-gradient(125deg, ${c.join(', ')});will-change:transform;"></div>
    </div>`;
  }

  if (layer.type === 'mesh-aurora') {
    const c = layer.colors?.length ? layer.colors : ['rgba(37,99,235,0.2)', 'rgba(16,185,129,0.16)', 'rgba(245,158,11,0.12)'];
    return `<div ${baseAttr}>
      ${layer.color ? `<div style="position:absolute;inset:0;background:${layer.color};"></div>` : ''}
      <div class="art-bg-orb" data-orb="0" style="position:absolute;width:900px;height:900px;top:-220px;right:-160px;background:radial-gradient(circle, ${c[0]} 0%, transparent 68%);will-change:transform;"></div>
      <div class="art-bg-orb" data-orb="1" style="position:absolute;width:820px;height:820px;bottom:-220px;left:-140px;background:radial-gradient(circle, ${c[1] || c[0]} 0%, transparent 68%);will-change:transform;"></div>
      <div class="art-bg-orb" data-orb="2" style="position:absolute;width:680px;height:680px;top:24%;left:38%;background:radial-gradient(circle, ${c[2] || c[0]} 0%, transparent 70%);will-change:transform;"></div>
    </div>`;
  }

  if (layer.type === 'grid-pulse') {
    const accent = layer.colors?.[0] || 'rgba(56,189,248,0.16)';
    const accent2 = layer.colors?.[1] || 'rgba(249,115,22,0.12)';
    return `<div ${baseAttr}>
      ${layer.color ? `<div style="position:absolute;inset:0;background:${layer.color};"></div>` : ''}
      <div style="position:absolute;inset:0;background-image:linear-gradient(to right, rgba(148,163,184,0.08) 1px, transparent 1px), linear-gradient(to bottom, rgba(148,163,184,0.08) 1px, transparent 1px);background-size:72px 72px;"></div>
      <div class="art-bg-sweep" style="position:absolute;inset:-20%;background:radial-gradient(640px circle at 50% 50%, ${accent} 0%, ${accent2} 35%, transparent 70%);will-change:transform;"></div>
    </div>`;
  }

  if (layer.type === 'particles') {
    const count = Math.min(36, Math.max(6, layer.count ?? 16));
    const c0 = layer.colors?.[0] || 'rgba(59,130,246,0.28)';
    const c1 = layer.colors?.[1] || 'rgba(16,185,129,0.22)';
    const dots = Array.from({ length: count }, (_, i) => {
      const left = ((i * 37 + 11) % 94) + 3;
      const top = ((i * 53 + 7) % 90) + 5;
      const size = 8 + ((i * 17) % 24);
      const col = i % 2 === 0 ? c0 : c1;
      return `<div class="art-bg-dot" data-dot="${i}" style="position:absolute;left:${left}%;top:${top}%;width:${size}px;height:${size}px;border-radius:999px;background:${col};"></div>`;
    }).join('');
    return `<div ${baseAttr}>
      ${layer.color ? `<div style="position:absolute;inset:0;background:${layer.color};"></div>` : ''}
      ${dots}
    </div>`;
  }

  if (layer.type === 'image-kenburns') {
    const scrim = layer.scrim ?? 0.55;
    const z0 = layer.zoomFrom ?? 1.02;
    const z1 = layer.zoomTo ?? 1.14;
    return `<div ${baseAttr} data-zoom-from="${z0}" data-zoom-to="${z1}">
      <img class="art-bg-kb" src="${toSrc(layer.src)}" style="width:100%;height:100%;object-fit:cover;will-change:transform;" />
      <div style="position:absolute;inset:0;background:rgba(5,7,14,${scrim});"></div>
    </div>`;
  }

  if (layer.type === 'video') {
    const scrim = layer.scrim ?? 0.5;
    return `<div ${baseAttr}>
      <video class="art-bg-vid" src="${toSrc(layer.src)}" muted playsinline style="width:100%;height:100%;object-fit:cover;"></video>
      <div style="position:absolute;inset:0;background:rgba(5,7,14,${scrim});"></div>
    </div>`;
  }

  return `<div ${baseAttr}></div>`;
}

export function renderDynamicBackgroundHtml(
  bg: SceneBackgroundSpec | undefined,
  mood: ArtistiqueMood,
): { html: string; sequenceMeta: Array<{ startSec: number; fadeSec: number }> } {
  if (!bg) {
    const def = getDefaultAnimatedBackground(mood);
    return {
      html: `<div id="art-bg-root" style="position:absolute;inset:0;z-index:0;overflow:hidden;pointer-events:none;">${renderSingleLayerHtml(def, 0, 1)}</div>`,
      sequenceMeta: [{ startSec: 0, fadeSec: 0 }],
    };
  }
  if (typeof bg === 'string') {
    return {
      html: `<div id="art-bg-root" style="position:absolute;inset:0;z-index:0;overflow:hidden;pointer-events:none;">${renderSingleLayerHtml({ type: 'solid', color: bg }, 0, 1)}</div>`,
      sequenceMeta: [{ startSec: 0, fadeSec: 0 }],
    };
  }
  if (bg.type === 'sequence') {
    const items = bg.items.length ? bg.items : [{ ...getDefaultAnimatedBackground(mood), startSec: 0, fadeSec: 0.6 }];
    const layersHtml = items.map((item, i) => renderSingleLayerHtml(item, i, i === 0 ? 1 : 0)).join('\n');
    return {
      html: `<div id="art-bg-root" style="position:absolute;inset:0;z-index:0;overflow:hidden;pointer-events:none;">${layersHtml}</div>`,
      sequenceMeta: items.map((it) => ({ startSec: it.startSec, fadeSec: it.fadeSec ?? 0.8 })),
    };
  }
  return {
    html: `<div id="art-bg-root" style="position:absolute;inset:0;z-index:0;overflow:hidden;pointer-events:none;">${renderSingleLayerHtml(bg, 0, 1)}</div>`,
    sequenceMeta: [{ startSec: 0, fadeSec: 0 }],
  };
}

export function buildBackgroundRuntimeJs(
  sequenceMeta: Array<{ startSec: number; fadeSec: number }>,
  durationSec: number,
): string {
  return `
const bgSeq = ${JSON.stringify(sequenceMeta)};
const bgDur = ${Math.max(0.1, durationSec).toFixed(4)};
function updateBackground(t) {
  const layers = document.querySelectorAll('#art-bg-root .art-bg-layer');
  layers.forEach((layer, idx) => {
    const meta = bgSeq[idx] || { startSec: 0, fadeSec: 0 };
    if (bgSeq.length > 1) {
      if (idx === 0) {
        layer.style.opacity = '1';
      } else if (t < meta.startSec) {
        layer.style.opacity = '0';
      } else {
        const f = Math.max(0.05, meta.fadeSec || 0.8);
        layer.style.opacity = String(Math.min(1, (t - meta.startSec) / f));
      }
    }
    const type = layer.dataset.bgType;
    const sp = Number(layer.dataset.bgSpeed || 1);
    if (type === 'animated-gradient') {
      const g = layer.querySelector('.art-bg-grad');
      if (g) g.style.transform = 'translate3d(' + (Math.sin(t * 0.45 * sp) * 8).toFixed(2) + '%,' + (Math.cos(t * 0.35 * sp) * 8).toFixed(2) + '%,0)';
    } else if (type === 'mesh-aurora') {
      layer.querySelectorAll('.art-bg-orb').forEach((orb, oi) => {
        const dx = Math.sin(t * (0.4 + oi * 0.15) * sp + oi * 2) * 70;
        const dy = Math.cos(t * (0.35 + oi * 0.12) * sp + oi) * 55;
        orb.style.transform = 'translate3d(' + dx.toFixed(1) + 'px,' + dy.toFixed(1) + 'px,0)';
      });
    } else if (type === 'grid-pulse') {
      const sw = layer.querySelector('.art-bg-sweep');
      if (sw) {
        const px = Math.sin(t * 0.55 * sp) * 26;
        const py = Math.cos(t * 0.4 * sp) * 18;
        sw.style.transform = 'translate3d(' + px.toFixed(1) + '%,' + py.toFixed(1) + '%,0)';
      }
    } else if (type === 'particles') {
      layer.querySelectorAll('.art-bg-dot').forEach((dot, di) => {
        const dx = Math.sin(t * (0.5 + (di % 4) * 0.15) * sp + di) * 32;
        const dy = Math.cos(t * (0.4 + (di % 3) * 0.18) * sp + di * 1.3) * 26;
        dot.style.transform = 'translate3d(' + dx.toFixed(1) + 'px,' + dy.toFixed(1) + 'px,0)';
      });
    } else if (type === 'image-kenburns') {
      const img = layer.querySelector('.art-bg-kb');
      if (img) {
        const z0 = Number(layer.dataset.zoomFrom || 1.02);
        const z1 = Number(layer.dataset.zoomTo || 1.14);
        const p = Math.max(0, Math.min(1, t / bgDur));
        const sc = z0 + (z1 - z0) * p;
        const tx = (p - 0.5) * -24;
        img.style.transform = 'translate3d(' + tx.toFixed(1) + 'px,0,0) scale(' + sc.toFixed(4) + ')';
      }
    } else if (type === 'video') {
      const vid = layer.querySelector('.art-bg-vid');
      if (vid && Number.isFinite(vid.duration) && vid.duration > 0) {
        vid.currentTime = t % vid.duration;
      }
    }
  });
}`;
}
