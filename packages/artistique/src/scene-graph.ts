import { pathToFileURL } from 'node:url';
import {
  buildBackgroundRuntimeJs,
  renderDynamicBackgroundHtml,
  type SceneBackgroundSpec,
} from './backgrounds.ts';
import { buildCameraRuntimeJs } from './camera.ts';
import {
  resolveConstraints,
  resolveRelativeAnchors,
  type ConstraintLayoutSpec,
} from './constraints.ts';
import { highlightCodeLine } from './syntax.ts';
import {
  buildBrowserTimelineRuntimeJs,
  compileAudioEventsToTracks,
  type TimelineSpec,
} from './timeline.ts';
import type { ArtistiqueSceneSpec, MdeProjectSpec, SceneTimingMetadata } from './types.ts';

export type SceneNodeType =
  | 'group'
  | 'shape'
  | 'svg-path'
  | 'text'
  | 'image'
  | 'video'
  | 'code'
  | 'chart'
  | 'browser'
  | 'badge'
  | 'card'
  | 'caption';

export interface SceneNodeTransform {
  x?: number;
  y?: number;
  width?: number | string;
  height?: number | string;
  scale?: number;
  rotate?: number;
  rotateX?: number;
  rotateY?: number;
  opacity?: number;
  zIndex?: number;
}

export interface SceneNodeAnchor {
  relation: 'above' | 'below' | 'left-of' | 'right-of' | 'pin';
  target?: string;
  position?: 'top-left' | 'top-right' | 'bottom-left' | 'bottom-right' | 'center';
  gap?: number;
  safeZone?: boolean;
}

export interface SceneNode {
  key?: string;
  id: string;
  type: SceneNodeType;
  visible?: boolean;
  content?: string;
  source?: string;
  transform?: SceneNodeTransform;
  anchor?: SceneNodeAnchor;
  style?: Record<string, string | number>;
  props?: Record<string, unknown>;
  children?: SceneNode[];
}

export interface SceneComposition {
  width?: number;
  height?: number;
  background?: SceneBackgroundSpec;
  layout?: ConstraintLayoutSpec;
  elements: SceneNode[];
}

export function findElementById(elements: SceneNode[], elementId: string): SceneNode | undefined {
  for (const el of elements) {
    if (el.id === elementId) return el;
    if (el.children?.length) {
      const found = findElementById(el.children, elementId);
      if (found) return found;
    }
  }
  return undefined;
}

export function patchSceneElement(
  rawSpec: MdeProjectSpec,
  sceneId: string,
  elementId: string,
  patch: Partial<SceneNode>,
): { spec: MdeProjectSpec; sceneId: string; elementId: string } {
  const spec = structuredClone(rawSpec);
  const scene = spec.scenes.find((s) => s.id === sceneId);
  if (!scene) throw new Error(`Scene "${sceneId}" not found.`);
  if (!scene.composition?.elements) {
    throw new Error(`Scene "${sceneId}" has no composition.elements Scene Graph.`);
  }
  const el = findElementById(scene.composition.elements, elementId);
  if (!el) throw new Error(`Element "${elementId}" not found in scene "${sceneId}".`);

  const mergedTransform =
    patch.transform ? { ...(el.transform || {}), ...patch.transform } : el.transform;
  const mergedStyle = patch.style ? { ...(el.style || {}), ...patch.style } : el.style;
  const mergedProps = patch.props ? { ...(el.props || {}), ...patch.props } : el.props;

  Object.assign(el, patch, {
    id: el.id,
    transform: mergedTransform,
    style: mergedStyle,
    props: mergedProps,
  });

  return { spec, sceneId, elementId };
}

/**
 * Translates any legacy layout-based scene into a unified SceneComposition Scene Graph.
 */
export function layoutToSceneGraph(
  scene: ArtistiqueSceneSpec,
  dims: { width: number; height: number } = { width: 1920, height: 1080 },
): SceneComposition {
  if (scene.composition?.elements?.length) {
    return {
      width: scene.composition.width ?? dims.width,
      height: scene.composition.height ?? dims.height,
      background: scene.composition.background,
      elements: structuredClone(scene.composition.elements),
    };
  }

  const elements: SceneNode[] = [];
  if (scene.badge) {
    elements.push({
      id: `${scene.id}-badge`,
      type: 'badge',
      content: scene.badge.text,
      transform: { x: 96, y: 120, zIndex: 10 },
      props: { icon: scene.badge.icon },
    });
  }
  elements.push({
    id: `${scene.id}-title`,
    type: 'text',
    content: scene.title,
    transform: { x: 96, y: 200, width: dims.width - 192, zIndex: 10 },
    props: { variant: 'h1', highlight: scene.highlight },
  });
  if (scene.subtitle) {
    elements.push({
      id: `${scene.id}-subtitle`,
      type: 'text',
      content: scene.subtitle,
      transform: { x: 96, y: 360, width: dims.width - 240, zIndex: 10 },
      props: { variant: 'subtitle' },
    });
  }
  if (scene.imagePath || scene.mediaRef) {
    elements.push({
      id: `${scene.id}-media`,
      type: scene.layout === 'browser-tour' ? 'browser' : 'image',
      source: scene.imagePath || scene.mediaRef,
      transform: { x: 920, y: 220, width: 900, height: 560, zIndex: 5 },
      props: { url: scene.browserUrl, waypoints: scene.browserWaypoints },
    });
  }
  if (scene.code) {
    elements.push({
      id: `${scene.id}-code`,
      type: 'code',
      transform: { x: 96, y: 460, width: dims.width - 192, zIndex: 10 },
      props: { filename: scene.code.filename, lines: scene.code.lines },
    });
  }
  if (scene.chart) {
    elements.push({
      id: `${scene.id}-chart`,
      type: 'chart',
      transform: { x: 96, y: 460, width: dims.width - 192, zIndex: 10 },
      props: { chart: scene.chart },
    });
  }

  return {
    width: dims.width,
    height: dims.height,
    background: scene.mood === 'dark-studio' || scene.mood === 'oxide-rust' ? '#090B12' : '#FFFFFF',
    elements,
  };
}

function esc(s: string | undefined): string {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function toSrc(p?: string): string {
  if (!p) return '';
  if (p.startsWith('http://') || p.startsWith('https://') || p.startsWith('file://') || p.startsWith('data:')) {
    return p;
  }
  return pathToFileURL(p).href;
}

function styleObjToCss(style?: Record<string, string | number>): string {
  if (!style) return '';
  return Object.entries(style)
    .map(([k, v]) => `${k.replace(/[A-Z]/g, (m) => `-${m.toLowerCase()}`)}:${v}`)
    .join(';');
}

function renderNodeHtml(node: SceneNode): string {
  const tr = node.transform || {};
  const x = tr.x ?? 0;
  const y = tr.y ?? 0;
  const sc = tr.scale ?? 1;
  const rot = tr.rotate ?? 0;
  const rx = tr.rotateX ?? 0;
  const ry = tr.rotateY ?? 0;
  const opacity = tr.opacity ?? 1;
  const zIndex = tr.zIndex ?? 1;
  const w = tr.width !== undefined ? (typeof tr.width === 'number' ? `${tr.width}px` : tr.width) : 'auto';
  const h = tr.height !== undefined ? (typeof tr.height === 'number' ? `${tr.height}px` : tr.height) : 'auto';
  const vis = node.visible === false ? 'hidden' : 'visible';

  const baseCss = [
    'position:absolute',
    'left:0',
    'top:0',
    `width:${w}`,
    `height:${h}`,
    `opacity:${opacity}`,
    `z-index:${zIndex}`,
    `visibility:${vis}`,
    `transform:translate3d(${x}px,${y}px,0) scale(${sc}) rotate(${rot}deg) rotateX(${rx}deg) rotateY(${ry}deg)`,
    styleObjToCss(node.style),
  ]
    .filter(Boolean)
    .join(';');

  const dataAttrs = `data-node-id="${esc(node.id)}" data-cue-target="${esc(node.key || node.id)}" data-base-x="${x}" data-base-y="${y}" data-base-scale="${sc}" data-base-rotate="${rot}" data-base-rotate-x="${rx}" data-base-rotate-y="${ry}"`;

  const childrenHtml = (node.children || []).map(renderNodeHtml).join('');

  switch (node.type) {
    case 'svg-path': {
      const d = String(node.props?.d || node.content || '');
      const vb = String(node.props?.viewBox || '0 0 400 200');
      const stroke = String(node.props?.stroke || 'var(--art-accent,#E85D22)');
      const fill = String(node.props?.fill || 'none');
      const sw = Number(node.props?.strokeWidth ?? 4);
      return `<svg ${dataAttrs} viewBox="${esc(vb)}" style="${baseCss};overflow:visible;"><path d="${esc(d)}" fill="${esc(fill)}" stroke="${esc(stroke)}" stroke-width="${sw}" stroke-linecap="round" stroke-linejoin="round" /></svg>`;
    }
    case 'text':
      return `<div ${dataAttrs} style="${baseCss};font-weight:700;line-height:1.15;text-wrap:balance;">${esc(node.content)}${childrenHtml}</div>`;
    case 'shape':
      return `<div ${dataAttrs} style="${baseCss};">${childrenHtml}</div>`;
    case 'image':
      return `<img ${dataAttrs} src="${toSrc(node.source)}" style="${baseCss};object-fit:cover;" />`;
    case 'video':
      return `<video ${dataAttrs} src="${toSrc(node.source)}" muted playsinline style="${baseCss};object-fit:cover;"></video>`;
    case 'code': {
      const lines = (node.props?.lines as string[] | undefined) || (node.content ? node.content.split('\n') : []);
      return `<div ${dataAttrs} style="${baseCss};background:#0D1117;color:#E5E7EB;padding:24px;border-radius:18px;font-family:'JetBrains Mono',Consolas,monospace;font-size:20px;">${lines
        .map((l, i) => `<div style="display:flex;gap:14px;"><span style="color:#64748B;">${i + 1}</span><span>${highlightCodeLine(l)}</span></div>`)
        .join('')}</div>`;
    }
    case 'badge':
      return `<div ${dataAttrs} style="${baseCss};display:inline-flex;align-items:center;padding:8px 18px;border-radius:999px;font-weight:600;">${esc(node.content)}</div>`;
    case 'group':
    default:
      return `<div ${dataAttrs} style="${baseCss};">${esc(node.content || '')}${childrenHtml}</div>`;
  }
}

/**
 * Compiles a free-form Scene Graph composition + deterministic Timeline into self-contained HTML.
 */
export function compileCompositionHtml(
  scene: ArtistiqueSceneSpec,
  composition: SceneComposition,
  opts: {
    durationSec: number;
    tailwindCss?: string;
    timing?: SceneTimingMetadata;
    captions?: boolean;
    palette?: { canvas?: string; cardLight?: string; cardDark?: string; ink?: string; muted?: string; accent?: string; inkOnDark?: string };
  },
): string {
  const baseComp = composition.layout ? resolveConstraints(composition, composition.layout) : composition;
  const hasAnchors = baseComp.elements.some((el) => Boolean(el.anchor));
  const resolvedComp = hasAnchors ? resolveRelativeAnchors(baseComp) : baseComp;
  const width = resolvedComp.width ?? 1920;
  const height = resolvedComp.height ?? 1080;
  const bgCanvas = opts.palette?.canvas || '#090B12';
  const fgInk = opts.palette?.ink || '#F8FAFC';
  const accent = opts.palette?.accent || '#E85D22';
  const bgRendered = renderDynamicBackgroundHtml(
    scene.background ?? resolvedComp.background,
    scene.mood || 'dark-studio',
  );
  const bgRuntimeJs = buildBackgroundRuntimeJs(bgRendered.sequenceMeta, opts.durationSec);
  const camRuntimeJs = buildCameraRuntimeJs(scene.camera, opts.durationSec);

  const audioCompiled = compileAudioEventsToTracks(scene.audio);
  const mergedTimeline: TimelineSpec = {
    duration: scene.timeline?.duration ?? opts.durationSec,
    fps: scene.timeline?.fps ?? 30,
    tracks: [...(scene.timeline?.tracks || []), ...audioCompiled.tracks],
    markers: [...(scene.timeline?.markers || []), ...audioCompiled.markers],
  };

  const nodesHtml = resolvedComp.elements.map(renderNodeHtml).join('\n');
  const cues = opts.timing?.sentences || [];
  const showCaptions = opts.captions !== false && cues.length > 0;

  return `<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="UTF-8" />
  <style>:root{--art-canvas:${bgCanvas};--art-ink:${fgInk};--art-accent:${accent};--art-surface:${opts.palette?.cardLight || '#141B29'};--art-dark:${opts.palette?.cardDark || '#090B12'};--art-muted:${opts.palette?.muted || '#94A3B8'};}${opts.tailwindCss || ''}</style>
</head>
<body style="margin:0;padding:0;overflow:hidden;width:${width}px;height:${height}px;background:${bgCanvas};color:${fgInk};font-family:'Inter','Segoe UI',system-ui,sans-serif;">
  <div id="mde-stage" style="position:relative;width:${width}px;height:${height}px;overflow:hidden;perspective:1600px;">
    ${bgRendered.html}
    <div id="mde-camera" style="position:absolute;inset:0;transform-style:preserve-3d;will-change:transform;">
      ${nodesHtml}
    </div>
    ${
      showCaptions
        ? `<div style="position:absolute;left:96px;right:96px;bottom:48px;z-index:999;display:flex;justify-content:center;pointer-events:none;">
             <div id="art-caption" style="padding:10px 24px;border-radius:14px;background:rgba(10,12,20,0.88);color:#fff;font-size:22px;opacity:0;"></div>
           </div>`
        : ''
    }
  </div>
  <script>
    const timeline = ${JSON.stringify(mergedTimeline)};
    const cues = ${JSON.stringify(cues)};
    ${buildBrowserTimelineRuntimeJs()}
    ${bgRuntimeJs}
    ${camRuntimeJs}
    const captionEl = document.getElementById('art-caption');
    window.seekTo = (t) => {
      applyTimelineToDom(timeline, t);
      updateBackground(t);
      updateCamera(t);
      if (captionEl && cues.length) {
        const active = cues.find((c) => t >= c.startSec && t <= c.endSec + 0.15);
        captionEl.textContent = active ? active.text : '';
        captionEl.style.opacity = active ? '1' : '0';
      }
    };
    window.seekTo(0);
  </script>
</body>
</html>`;
}
