import { pathToFileURL } from 'node:url';
import type { ArtistiqueMood } from './types.ts';

export type BackgroundLayerType =
  | 'solid'
  | 'paper-dot-grid'
  | 'grain-gradient'
  | 'mesh-gradient'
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
  blur?: number;
  grain?: number;
  vignette?: number;
  warp?: number;
  intensity?: number;
  scale?: number;
  seed?: number;
  oklab?: boolean;
  trimStart?: number;
  playbackRate?: number;
  loop?: boolean;
  keepAudio?: boolean;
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
    case 'mapper-editorial':
      return {
        type: 'paper-dot-grid',
        color: '#F5F5F6',
        colors: ['rgba(10,10,11,0.08)'],
        speed: 0.9,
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

  if (layer.type === 'paper-dot-grid') {
    const bg = layer.color || '#FAF7F2';
    const dot = layer.colors?.[0] || 'rgba(20,18,15,0.065)';
    return `<div ${baseAttr}>
      <div style="position:absolute;inset:0;background:${bg};"></div>
      <div class="art-bg-paper-dots" style="position:absolute;inset:-40px;background-image:radial-gradient(${dot} 1.15px, transparent 1.15px);background-size:20px 20px;will-change:transform;"></div>
    </div>`;
  }

  if (layer.type === 'grain-gradient' || layer.type === 'mesh-gradient') {
    const defaultColors =
      layer.type === 'grain-gradient'
        ? ['#12000A', '#E63976', '#FF9770', '#FFECD1']
        : ['#120D31', '#6C4CF1', '#EF5DA8', '#FFD166'];
    const palette = layer.colors?.length ? layer.colors.slice(0, 8) : defaultColors;
    const cfg = {
      mode: layer.type,
      colors: palette,
      scale: layer.scale ?? 1.26,
      intensity: layer.intensity ?? 0.35,
      paramA: 0.28,
      warp: layer.warp ?? 0.12,
      detail: 1.82,
      contrast: layer.type === 'mesh-gradient' ? 1.11 : 1.02,
      brightness: 0,
      saturation: 1.0,
      vignette: layer.vignette ?? 0.18,
      blur: layer.blur ?? 0.004,
      grain: layer.grain ?? 0.042,
      seed: layer.seed ?? (layer.type === 'mesh-gradient' ? 1581 : 2697),
      oklab: layer.oklab ? 1 : 0,
      timeScale: (layer.speed ?? 1) * 0.575,
    };
    const fallbackGrad = `linear-gradient(135deg, ${palette.join(', ')})`;
    return `<div ${baseAttr} data-shader-cfg='${JSON.stringify(cfg).replace(/'/g, '&#39;')}' style="position:absolute;inset:0;overflow:hidden;pointer-events:none;opacity:${op};background:${fallbackGrad};">
      <canvas class="art-bg-shader" width="960" height="540" style="display:block;width:100%;height:100%;"></canvas>
    </div>`;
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
    const ts = layer.trimStart ?? 0;
    const rate = layer.playbackRate ?? 1;
    const doLoop = layer.loop === false ? '0' : '1';
    return `<div ${baseAttr} data-trim-start="${ts}" data-playback-rate="${rate}" data-loop="${doLoop}">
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
    if (type === 'paper-dot-grid') {
      const pd = layer.querySelector('.art-bg-paper-dots');
      if (pd) pd.style.transform = 'translate3d(' + (Math.sin(t * 0.25 * sp) * 14).toFixed(1) + 'px,' + (Math.cos(t * 0.2 * sp) * 10).toFixed(1) + 'px,0)';
    } else if (type === 'grain-gradient' || type === 'mesh-gradient') {
      renderWebglShaderLayer(layer, t);
    } else if (type === 'animated-gradient') {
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
        const ts = Number(layer.dataset.trimStart || 0);
        const rate = Number(layer.dataset.playbackRate || 1);
        const doLoop = layer.dataset.loop !== '0';
        const rawT = ts + t * rate;
        vid.currentTime = doLoop ? (rawT % vid.duration) : Math.min(Math.max(0, vid.duration - 0.04), rawT);
      }
    }
  });
}

// Deterministic Paper Shaders WebGL1 runtime (Apache-2.0) driven by seekTo(t)
const _shaderCache = new WeakMap();
function _hexToRgb(h) {
  const s = String(h || '#000000').replace('#', '');
  const n = parseInt(s.length === 3 ? s.split('').map(c => c + c).join('') : s, 16) || 0;
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}
function renderWebglShaderLayer(layer, t) {
  const canvas = layer.querySelector('canvas.art-bg-shader');
  if (!canvas) return;
  let st = _shaderCache.get(canvas);
  if (st === false) return;
  if (!st) {
    try {
      const cfg = JSON.parse(layer.dataset.shaderCfg || '{}');
      const gl = canvas.getContext('webgl', { antialias: false, preserveDrawingBuffer: true });
      if (!gl) { _shaderCache.set(canvas, false); return; }
      const vert = 'attribute vec2 a_position;void main(){gl_Position=vec4(a_position,0.0,1.0);}';
      const shadeFn = cfg.mode === 'mesh-gradient'
        ? 'vec3 shade(vec2 uv,vec2 p,float t){vec3 color=u_colors[0]*0.16;float weight=0.16;for(int i=0;i<8;i++){if(float(i)>=u_colorCount)break;float fi=float(i);vec2 center=vec2(sin(fi*2.17+t*0.13+u_seed),cos(fi*1.63-t*0.11))*(0.22+u_intensity*0.62);float falloff=mix(12.0,2.4,u_paramA);float inf=exp(-dot(p-center,p-center)*falloff);color+=u_colors[i]*inf;weight+=inf;}return color/weight;}'
        : 'vec3 shade(vec2 uv,vec2 p,float t){vec2 q=p;q.x+=sin(q.y*2.1+t*0.2)*(0.08+u_intensity*0.32);q.y+=cos(q.x*2.7-t*0.17)*(0.06+u_intensity*0.26);float wave=0.5+0.5*sin(q.x*2.8+q.y*1.9+fbm(q*2.0)*3.0);float coarse=hash21(floor((uv+t*0.002)*(90.0+u_paramA*260.0))+u_seed);float grain=(coarse-0.5)*u_paramA*0.42;return palette(clamp(wave+grain,0.0,1.0));}';
      const frag = 'precision mediump float;uniform vec3 u_colors[8];uniform vec4 u_scene;uniform vec4 u_shape;uniform vec4 u_surface;uniform vec4 u_finish;uniform vec4 u_transform;'
        + '#define u_resolution u_scene.xy\\n#define u_time u_scene.z\\n#define u_colorCount u_scene.w\\n#define u_scale u_shape.x\\n#define u_intensity u_shape.y\\n#define u_paramA u_shape.z\\n#define u_warp u_shape.w\\n#define u_detail u_surface.x\\n#define u_contrast u_surface.y\\n#define u_brightness u_surface.z\\n#define u_saturation u_surface.w\\n#define u_vignette u_finish.y\\n#define u_blur u_finish.z\\n#define u_grain u_finish.w\\n#define u_seed mod(u_transform.x,31.0)\\n#define u_blurDir u_transform.yz\\n'
        + 'float hash21(vec2 p){p=mod(p,31.0);p=fract(p*vec2(234.34,435.345));p+=dot(p,p+34.23);return fract(p.x*p.y);}'
        + 'float grainHash(vec2 p){vec3 p3=fract(vec3(p.xyx)*0.1031);p3+=dot(p3,p3.yzx+33.33);return fract((p3.x+p3.y)*p3.z);}'
        + 'float noise(vec2 p){vec2 i=floor(p);vec2 f=fract(p);vec2 u=f*f*(3.0-2.0*f);return mix(mix(hash21(i),hash21(i+vec2(1.0,0.0)),u.x),mix(hash21(i+vec2(0.0,1.0)),hash21(i+vec2(1.0,1.0)),u.x),u.y);}'
        + 'float fbm(vec2 p){float v=0.0;float a=0.5;for(int i=0;i<5;i++){v+=a*noise(p);p=p*2.03+vec2(17.0,9.2);a*=0.5;}return v;}'
        + 'vec3 palette(float x){float n=max(u_colorCount-1.0,1.0);float f=clamp(x,0.0,1.0)*n;vec3 col=u_colors[0];for(int i=0;i<7;i++){if(float(i)<n)col=mix(col,u_colors[i+1],smoothstep(0.0,1.0,clamp(f-float(i),0.0,1.0)));}return col;}'
        + shadeFn
        + 'void main(){vec2 uv=gl_FragCoord.xy/u_resolution.xy;vec2 screenUv=uv;vec2 p=(gl_FragCoord.xy-0.5*u_resolution.xy)/min(u_resolution.x,u_resolution.y);p*=u_scale;if(u_warp>0.0){p+=u_warp*(vec2(fbm(p*u_detail+u_seed),fbm(p*u_detail+vec2(5.2,1.3)))-0.5);}vec3 col;if(length(u_blurDir)>0.0001){vec2 pDir=u_blurDir*u_scale;col=shade(uv,p,u_time)*0.50+shade(uv+u_blurDir,p+pDir,u_time)*0.25+shade(uv-u_blurDir,p-pDir,u_time)*0.25;}else if(u_blur>0.0){float e=u_blur;float pe=e*u_scale;vec2 uvE=vec2(e)*min(u_resolution.x,u_resolution.y)/u_resolution.xy;col=shade(uv,p,u_time)*0.36+shade(uv+vec2(uvE.x,0.0),p+vec2(pe,0.0),u_time)*0.16+shade(uv-vec2(uvE.x,0.0),p-vec2(pe,0.0),u_time)*0.16+shade(uv+vec2(0.0,uvE.y),p+vec2(0.0,pe),u_time)*0.16+shade(uv-vec2(0.0,uvE.y),p-vec2(0.0,pe),u_time)*0.16;}else{col=shade(uv,p,u_time);}col=(col-0.5)*u_contrast+0.5;if(u_vignette>0.0001){float vd=length(screenUv-0.5)*1.41421356;col*=1.0-u_vignette*smoothstep(0.35,1.0,vd);}if(u_grain>0.0001){col+=(grainHash(gl_FragCoord.xy+vec2(u_seed*17.0,u_seed*31.0))-0.5)*u_grain;}gl_FragColor=vec4(clamp(col,0.0,1.0),1.0);}';
      const mk = (ty, sr) => { const s = gl.createShader(ty); gl.shaderSource(s, sr); gl.compileShader(s); return s; };
      const prog = gl.createProgram();
      gl.attachShader(prog, mk(gl.VERTEX_SHADER, vert));
      gl.attachShader(prog, mk(gl.FRAGMENT_SHADER, frag));
      gl.linkProgram(prog);
      gl.useProgram(prog);
      const buf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, buf);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
      const loc = gl.getAttribLocation(prog, 'a_position');
      gl.enableVertexAttribArray(loc);
      gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
      const cols = (cfg.colors || ['#12000A', '#E63976', '#FF9770', '#FFECD1']).map(_hexToRgb);
      while (cols.length < 8) cols.push(cols[cols.length - 1]);
      gl.uniform3fv(gl.getUniformLocation(prog, 'u_colors'), new Float32Array(cols.flat()));
      gl.uniform4f(gl.getUniformLocation(prog, 'u_shape'), cfg.scale || 1.26, cfg.intensity || 0.35, cfg.paramA || 0.28, cfg.warp || 0);
      gl.uniform4f(gl.getUniformLocation(prog, 'u_surface'), cfg.detail || 1.82, cfg.contrast || 1.02, cfg.brightness || 0, cfg.saturation || 1);
      gl.uniform4f(gl.getUniformLocation(prog, 'u_finish'), 0, cfg.vignette || 0, cfg.blur || 0, cfg.grain || 0.042);
      const uTransformLoc = gl.getUniformLocation(prog, 'u_transform');
      const seedVal = cfg.seed || 2697;
      const oklabVal = cfg.oklab || 0;
      gl.uniform4f(uTransformLoc, seedVal, 0, 0, oklabVal);
      st = { gl, uScene: gl.getUniformLocation(prog, 'u_scene'), uTransform: uTransformLoc, seed: seedVal, oklab: oklabVal, colorCount: (cfg.colors || []).length || 4, timeScale: cfg.timeScale || 0.575 };
      _shaderCache.set(canvas, st);
    } catch {
      _shaderCache.set(canvas, false);
      return;
    }
  }
  const { gl, uScene, uTransform, seed, oklab, colorCount, timeScale } = st;
  const bd = (typeof window !== 'undefined' && window.__mdeBlurDir) || [0, 0];
  gl.viewport(0, 0, canvas.width, canvas.height);
  gl.uniform4f(uScene, canvas.width, canvas.height, t * timeScale, colorCount);
  gl.uniform4f(uTransform, seed, bd[0] || 0, bd[1] || 0, oklab);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
}`;
}
