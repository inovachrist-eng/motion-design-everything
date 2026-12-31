/**
 * Pure-Rust 0.7.6 renderer for `benchmarks/carre-new/film.mdsl` (60 s, 1920x1080, 30 fps, 1 800 frames).
 * Uses ONLY the newly integrated 0.7.6 tools:
 *   - `target/release/mde-lang.exe`    (English MDSL compiler)
 *   - `target/release/moteur-3d.exe`   (persistent `--sert` wgpu 3D/HDR engine)
 *   - `target/release/ms-2d.exe`       (vello_cpu + harfrust `--stdin` 2D/image/overlay engine, 0 Chromium)
 *   - `target/release/ms-audio.exe`    (pure-Rust loudness/true-peak mastering + analyze + fft)
 *   - Real CC0 Openverse WAVs from `./sons/` (ZERO atelier sounds)
 */
import crypto from 'node:crypto';
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../..');
const MDE_LANG = path.join(ROOT, 'target/release/mde-lang.exe');
const MOTEUR_3D = path.join(ROOT, 'target/release/moteur-3d.exe');
const MS_2D = path.join(ROOT, 'target/release/ms-2d.exe');
const MS_AUDIO = path.join(ROOT, 'target/release/ms-audio.exe');

const args = process.argv.slice(2);
const opt = (name, def = '') => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};

const SPEC = path.resolve(opt('spec', path.join(HERE, 'film.mdsl')));
const OUT = path.resolve(opt('out', path.join(ROOT, 'benchmarks/new_carre.mp4')));
const CACHE_DIR = path.resolve(opt('cache-dir', path.join(ROOT, 'tmp/bench-cache-new')));
const METRICS_OUT = opt('metrics-out', '');
const W = 1920;
const H = 1080;
const FPS = 30;

const ACCENT = '#1f3dff';
const INK = '#14151a';
const PAPER = '#e4e4e2';
const DARK_BG = '#0b0d14';

fs.mkdirSync(CACHE_DIR, { recursive: true });
fs.mkdirSync(path.dirname(OUT), { recursive: true });

const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const mix = (a, b, k) => a + (b - a) * k;
const smooth = (k) => { const x = clamp(k); return x * x * (3 - 2 * x); };
const out4 = (k) => 1 - (1 - clamp(k)) ** 4;
const win = (t, a, d) => clamp((t - a) / d);
const typed = (t, start, step, n) => {
  let i = 0;
  let at = start;
  while (i < n && t >= at) {
    i++;
    at += step * (0.75 + 0.5 * Math.abs((Math.sin(i * 12.9898) * 43758.5453) % 1));
  }
  return i;
};

const tAll0 = performance.now();
const phaseMs = {};
const sceneStats = [];

// 1. Compile film.mdsl via mde-lang.exe
const tComp0 = performance.now();
const compRes = spawnSync(MDE_LANG, ['compile', SPEC], { encoding: 'utf8', maxBuffer: 50e6 });
if (compRes.status !== 0) {
  throw new Error(`mde-lang failed:\n${compRes.stderr}`);
}
const compiled = JSON.parse(compRes.stdout);
phaseMs.compile = Number((performance.now() - tComp0).toFixed(2));
console.log(`[0.7.6] compiled ${compiled.scenes.length} scenes in ${phaseMs.compile} ms`);

const mesurePath = path.join(HERE, 'donnees/mesure.json');
const mesure = JSON.parse(fs.readFileSync(mesurePath, 'utf8'));
const fauteLabel = String(mesure.faute || 'film.mdsl:42:36').replace('.typo.tmp.mdsl', '');

// Extract real MDSL snippets from film.mdsl for legend overlays
const mdslRaw = fs.readFileSync(SPEC, 'utf8');
const extractSnippet = (marker) => {
  const re = new RegExp(`//:\\s*${marker}\\r?\\n([\\s\\S]*?)//:`, 'm');
  const m = re.exec(mdslRaw);
  return m ? m[1].trim() : '';
};
const SNIPPETS = {
  fall: extractSnippet('fall'),
  loop: extractSnippet('loop'),
  light: extractSnippet('light'),
  places: extractSnippet('places'),
};

const FIFER_FOND = path.join(HERE, 'medias/fifre/fond.png');
const FIFER_SUJET = path.join(HERE, 'medias/fifre/sujet.png');
const FIFER_TRAITS = path.join(HERE, 'medias/fifre/traits.png');

// Helper: build 2D scenes for pure-Rust ms-2d
function textLayer(content, x, y, size, color, opts = {}) {
  return {
    kind: 'text',
    content,
    x,
    y,
    size,
    color,
    font: opts.mono ? 'mono' : 'sans',
    align: opts.align || 'left',
    opacity: opts.opacity ?? 1,
    scale: opts.scale ?? 1,
    rotate: opts.rotate ?? 0,
    ...(opts.maxWidth ? { max_width: opts.maxWidth } : {}),
  };
}

function rectLayer(x, y, width, height, fill, opts = {}) {
  return {
    kind: 'shape',
    shape: 'rect',
    x,
    y,
    width,
    height,
    radius: opts.radius ?? 0,
    fill,
    opacity: opts.opacity ?? 1,
    rotate: opts.rotate ?? 0,
    scale: opts.scale ?? 1,
    ...(opts.stroke ? { stroke: opts.stroke, stroke_width: opts.strokeWidth ?? 2 } : {}),
  };
}

function imgLayer(p, x, y, width, height, opts = {}) {
  return {
    kind: 'image',
    path: p,
    x,
    y,
    width,
    height,
    opacity: opts.opacity ?? 1,
    rotate: opts.rotate ?? 0,
    scale: opts.scale ?? 1,
    flip_x: Boolean(opts.flipX),
  };
}

function build2dFrame(sceneId, t) {
  if (sceneId === 'write') {
    const str = 'Write one line.';
    const n = typed(t, 2.2, 0.082, str.length);
    const px = 212;
    const estW = str.length * px * 0.49;
    const x0 = 960 - estW / 2;
    const curXBase = x0 + n * px * 0.49 + (n ? 20 : 0);
    const va = out4(win(t, 1.92, 0.24));
    const h = mix(660, 220, va);
    const w = mix(132, 34, va);
    let x = mix(960, curXBase, va);
    let y = mix(540, 540, va);
    const shown = t < 0.5 || (t > 0.95 && t < 1.45) || (t > 1.75 && t < 3.75) || t > 4.05;
    const back = smooth(win(t, 4.45, 0.35));
    const drop = win(t, 4.85, 0.75);
    const follow = smooth(win(t, 4.95, 0.72));
    const angle = -9 * back * (1 - drop) + 9 * drop * (1 - follow);
    y += 760 * drop * drop * (1 - follow) - 14 * back * (1 - drop);
    x = mix(x, 960, follow);
    const sc = mix(1, 660 / 220, follow);
    const textShiftY = -1250 * follow * follow;
    y = mix(y, 540, follow) + 1250 * win(t, 5.7, 0.3) ** 2;
    const layers = [
      ...(n > 0 ? [textLayer(str.slice(0, n), x0, 420 + textShiftY, px, INK)] : []),
      ...(shown ? [rectLayer(x - w / 2, y - h / 2, w, h, ACCENT, { rotate: angle, scale: sc })] : []),
    ];
    return { width: W, height: H, background: PAPER, layers };
  }

  if (sceneId === 'picture') {
    const L = 2100;
    const Himg = (L * 2184) / 1280;
    const rise = smooth(win(t, 0, 4.4));
    const push = smooth(win(t, 2.6, 4.4));
    const ox = -430;
    const oy = mix(-1240, -262, rise);
    const wipe = mix(-160, 2080, smooth(win(t, 0.7, 2.0)));
    const ret = out4(win(t, 3.0, 0.7));
    const cx = t < 3.0 ? wipe : mix(2080, 905, ret);
    const sway = Math.sin(t * 1.5) * 5;
    const fgScale = 1 + 0.075 * push;
    const bgScale = 1 + 0.02 * push;
    const traitsRevealH = H * out4(win(t, 0, 0.9));
    const clipW = clamp(t < 3 ? wipe : 2100, 0, W);
    const bar = rectLayer(cx - 66, 90, 132, 900, ACCENT);
    const titleLines = ['Wake', 'a still', 'picture.'];
    let rem = typed(t, 3.6, 0.06, titleLines.join('').length);
    const titleLayers = titleLines.map((ln, i) => {
      const k = Math.min(ln.length, Math.max(0, rem));
      rem -= ln.length;
      return k > 0 ? textLayer(ln.slice(0, k), 1140, 190 + i * 184, 176, INK) : null;
    }).filter(Boolean);
    const layers = [
      {
        kind: 'mask', shape: 'rect', x: 0, y: 0, width: W, height: traitsRevealH, radius: 0,
        children: [imgLayer(FIFER_TRAITS, ox + sway, oy, L, Himg, { scale: fgScale })],
      },
      ...(clipW > 0 ? [{
        kind: 'mask', shape: 'rect', x: 0, y: 0, width: clipW, height: H, radius: 0,
        children: [
          imgLayer(FIFER_FOND, ox - sway * 0.6, oy * 0.94 - 60, L, Himg, { scale: bgScale }),
          imgLayer(FIFER_FOND, ox + L - 2 - sway * 0.6, oy * 0.94 - 60, L, Himg, { scale: bgScale, flipX: true }),
          ...(t >= 3 ? [bar] : []),
          imgLayer(FIFER_SUJET, ox + sway, oy, L, Himg, { scale: fgScale }),
        ],
      }] : []),
      ...(t < 3 ? [bar] : []),
      ...titleLayers,
      ...(t >= 4.6 ? [textLayer('Édouard Manet, The Fifer, 1866. Public domain.', 1824, 986, 28, INK, { align: 'right', opacity: win(t, 4.6, 0.4) })] : []),
    ];
    return { width: W, height: H, background: DARK_BG, layers };
  }

  if (sceneId === 'mistake') {
    const before = 'color $acent';
    const after = 'color $accent';
    const px = 172;
    const x0 = 104;
    const y0 = 560;
    const charW = px * 0.6;
    const n = typed(t, 0.15, 0.06, before.length);
    const hole = [...before].findIndex((c, i) => c !== after[i]);
    const gap = out4(win(t, 4.0, 0.16));
    const fixed = t >= 4.0;
    const jump = smooth(win(t, 3.2, 0.42));
    const flee = smooth(win(t, 4.55, 0.35));
    const curX = mix(x0 + n * charW, x0 + hole * charW, jump) + (fixed ? charW * gap : 0) + 12 + (before.length - hole) * charW * flee;
    const curCol = t < 1.15 || t > 4.06 ? ACCENT : '#9a9a98';
    const shown = t < 1.3 || (t > 3.1 && t < 5.15) || (t > 5.4 && t < 5.8) || (t % 0.5) < 0.3;
    const wave = out4(win(t, 1.3, 0.35)) * (1 - win(t, 4.0, 0.2));
    const dollar = before.indexOf('$');
    const waveW = (before.length - dollar) * charW * wave;
    const pts = [];
    for (let x = 0; x <= waveW; x += 22) {
      pts.push([x0 + dollar * charW + x, y0 + 195 + (((Math.round(x / 22)) % 2) ? 0 : 22)]);
    }
    const l0 = 'Miss a letter?';
    const l1 = 'It says where.';
    const n0 = typed(t, 0.9, 0.045, l0.length);
    const n1 = typed(t, 2.0, 0.05, l1.length);
    const layers = [
      ...(n0 > 0 ? [textLayer(l0.slice(0, n0), 96, 86, 152, INK)] : []),
      ...(n1 > 0 ? [textLayer(l1.slice(0, n1), 96, 240, 152, INK)] : []),
      ...[...before].slice(0, n).map((ch, i) =>
        textLayer(ch, x0 + i * charW + (i >= hole ? charW * gap : 0), y0, px, i >= dollar && t > 4.06 ? ACCENT : INK, { mono: true })
      ),
      ...(fixed ? [textLayer(after[hole], x0 + hole * charW, y0, px, ACCENT, { mono: true, opacity: gap })] : []),
      ...(pts.length >= 2 ? [{ kind: 'shape', shape: 'path', x: 0, y: 0, width: 0, height: 0, radius: 0, stroke: INK, stroke_width: 8, opacity: 1, points: pts }] : []),
      ...(shown ? [rectLayer(curX - 14, y0 - 6, 28, 198, curCol)] : []),
      ...(t >= 1.7 ? [textLayer(fauteLabel, 104, 940, 48, INK, { mono: true, opacity: win(t, 1.7, 0.15) })] : []),
      ...(t >= 2.6 ? [textLayer(mesure.conseil || 'did you mean $accent?', 980, 940, 48, ACCENT, { mono: true, opacity: win(t, 2.6, 0.15) })] : []),
    ];
    return { width: W, height: H, background: PAPER, layers };
  }

  if (sceneId === 'less') {
    const tall = 2300;
    const baseBottom = 990;
    const shortH = Math.max(64, (tall * mesure.mdsl) / Math.max(1, mesure.json));
    const grow = smooth(win(t, 0, 1.9));
    const pull = smooth(win(t, 2.1, 1.0));
    const sc = mix(1, 880 / tall, pull);
    const h1 = tall * grow * sc;
    const h2 = shortH * sc * out4(win(t, 2.9, 0.4));
    const wCol = mix(470, 330, pull);
    const leave = smooth(win(t, 6.1, 0.8));
    const wordOp = 1 - win(t, 6.0, 0.3);
    const dropOut = 1100 * win(t, 6.0, 0.6) ** 2;
    const pctNum = Math.round((mesure.moins || 86) * out4(win(t, 3.2, 1.1)));
    const phrase = 'less to write.';
    const pk = typed(t, 3.9, 0.05, phrase.length);
    const fmt = (x) => Math.round(x).toLocaleString('en-US');

    const bx = mix(96 + wCol + 60, 1316, leave);
    const by = mix(baseBottom - h2, 197, leave);
    const bw = mix(330, 152, leave);
    const bh = mix(h2, 748, leave);

    const jsonLines = String(mesure.texteJson || '').slice(0, 2600).match(/.{1,42}/g) || [];
    const mdslLines = String(mesure.texteMdsl || '').split(/\r?\n/).slice(0, 10);
    const scrollOff = Math.floor(Math.max(0, t - 0.5) * 8);

    const layers = [
      {
        kind: 'mask', shape: 'rect', x: 96, y: baseBottom - h1 + dropOut, width: wCol, height: h1, radius: 0,
        children: [
          rectLayer(96, baseBottom - h1 + dropOut, wCol, h1, INK),
          ...jsonLines.slice(scrollOff % Math.max(1, jsonLines.length - 40), (scrollOff % Math.max(1, jsonLines.length - 40)) + 44)
            .map((ln, idx) => textLayer(ln, 106, baseBottom - h1 + dropOut + 8 + idx * 20, 13, '#d4d4d8', { mono: true, opacity: 0.85 })),
        ],
      },
      textLayer(`film.json\n${fmt(mesure.json * grow)} characters`, mix(640, 96 + 330 + 60, pull), 110, 48, INK, { mono: true, opacity: wordOp }),
      ...(t >= 3.1 ? [textLayer(`film.mdsl\n${fmt(mesure.mdsl)} characters`, 96 + 330 + 60 + 330 + 48, baseBottom - 130, 48, ACCENT, { mono: true, opacity: win(t, 3.1, 0.2) * wordOp })] : []),
      ...(t >= 3.2 ? [textLayer(`${pctNum}%`, 860, 250, 340, ACCENT, { opacity: wordOp })] : []),
      ...(pk > 0 ? [textLayer(phrase.slice(0, pk), 860, 620, 132, INK, { opacity: wordOp })] : []),
      {
        kind: 'mask', shape: 'rect', x: bx, y: by, width: bw, height: bh, radius: 0,
        children: [
          rectLayer(bx, by, bw, bh, ACCENT),
          ...mdslLines.map((ln, idx) => textLayer(ln.slice(0, 38), bx + 10, by + 8 + idx * 18, 12, '#ffffff', { mono: true, opacity: wordOp * 0.9 })),
        ],
      },
    ];
    return { width: W, height: H, background: PAPER, layers };
  }

  // sceneId === 'name'
  const nom = 'Motion Studio';
  const phrase = 'Your AI writes it. The engine draws it.';
  const px = 228;
  const estW = nom.length * px * 0.50;
  const x0 = 960 - estW / 2 - 16;
  const top = 330;
  const ret = smooth(win(t, 5.35, 0.5));
  const va = out4(win(t, 0.92, 0.22)) * (1 - ret);
  const n = typed(t, 1.1, 0.06, nom.length);
  const keep = t < 5.3 ? n : Math.max(0, Math.ceil(nom.length * (1 - win(t, 5.2, 0.25))));
  const h = mix(660, 240, va);
  const w = mix(132, 38, va);
  const x = mix(960, x0 + keep * px * 0.50 + 26, va);
  const y = mix(540, top + 120, va);
  const shown = t < 2.2 || t > 5 || (t % 1) < 0.5;
  const p = typed(t, 2.4, 0.034, phrase.length);
  const outOp = 1 - win(t, 5.1, 0.2);
  const layers = [
    ...(keep > 0 ? [textLayer(nom.slice(0, keep), x0, top, px, INK)] : []),
    ...(p > 0 ? [textLayer(phrase.slice(0, p), x0 + 10, 640, 72, INK, { opacity: outOp })] : []),
    ...(t >= 3.8 ? [textLayer('film.mdsl', x0 + 12, 920, 48, ACCENT, { mono: true, opacity: win(t, 3.8, 0.2) * outOp })] : []),
    ...(shown ? [rectLayer(x - w / 2, y - h / 2, w, h, ACCENT)] : []),
  ];
  return { width: W, height: H, background: PAPER, layers };
}

function buildLegendOverlay(sceneId, t) {
  let lines = [];
  let color = INK;
  let debut = 0.5;
  let taille = 152;
  let code = '';
  let codeSize = 30;
  let codeDur = 1.6;
  if (sceneId === 'fall') {
    lines = ['It becomes', 'a thing.'];
    debut = 1.0;
    code = SNIPPETS.fall;
  } else if (sceneId === 'loop') {
    lines = ['Say it once.', 'Get eighty.'];
    debut = 0.4;
    taille = 132;
    code = SNIPPETS.loop;
  } else if (sceneId === 'light') {
    lines = ['Or two hundred', 'thousand.'];
    color = '#f2f4ff';
    debut = 0.9;
    code = SNIPPETS.light;
    codeDur = 1.4;
  } else if (sceneId.startsWith('in-')) {
    const place = sceneId.slice(3);
    lines = ['Take it', 'anywhere.'];
    color = '#ffffff';
    debut = 0;
    code = `location ${place}`;
    codeSize = 56;
    codeDur = 0.3;
  }
  const allLen = lines.join('').length;
  let rem = debut <= 0 ? allLen : typed(t, debut, 0.045, allLen);
  const layers = [];
  lines.forEach((ln, i) => {
    const k = Math.min(ln.length, Math.max(0, rem));
    rem -= ln.length;
    if (k > 0) {
      if (color === '#ffffff' || color === '#f2f4ff') {
        layers.push(textLayer(ln.slice(0, k), 98, 94 + i * taille * 0.96, taille, '#000000', { opacity: 0.45 }));
      }
      layers.push(textLayer(ln.slice(0, k), 96, 92 + i * taille * 0.96, taille, color));
    }
  });
  if (code) {
    const m = Math.floor(code.length * clamp((t - debut - (debut <= 0 ? 0 : 0.5)) / codeDur));
    if (m > 0) {
      const codeLines = code.slice(0, m).split('\n');
      const startY = H - 88 - codeLines.length * codeSize * 1.32;
      codeLines.forEach((ln, idx) => {
        if (color === '#ffffff' || color === '#f2f4ff') {
          layers.push(textLayer(ln, 102, startY + 2 + idx * codeSize * 1.32, codeSize, '#000000', { mono: true, opacity: 0.5 }));
        }
        layers.push(textLayer(ln, 100, startY + idx * codeSize * 1.32, codeSize, color, { mono: true }));
      });
    }
  }
  return { width: W, height: H, background: null, layers };
}

async function render2dSegment(sceneId, durSec, segPath) {
  const frames = Math.round(durSec * FPS);
  const t0 = performance.now();
  await new Promise((resolve, reject) => {
    const child = spawn(MS_2D, ['--stdin', '--out', segPath, '--fps', String(FPS), '--width', String(W), '--height', String(H)], {
      stdio: ['pipe', 'pipe', 'pipe'],
      windowsHide: true,
    });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (d) => { stdout += d.toString(); });
    child.stderr.on('data', (d) => { stderr += d.toString(); });
    child.on('error', reject);
    child.on('close', (code) => {
      if (code !== 0) return reject(new Error(`ms-2d failed (${sceneId}): ${stderr}`));
      let stats = null;
      try { stats = JSON.parse(stdout.trim()); } catch { /* ignore */ }
      sceneStats.push({ id: sceneId, engine: 'ms-2d', frames, durSec, wallMs: Math.round(performance.now() - t0), stats });
      resolve();
    });
    for (let i = 0; i < frames; i++) {
      const payload = JSON.stringify(build2dFrame(sceneId, i / FPS)) + '\n';
      child.stdin.write(payload);
    }
    child.stdin.end();
  });
}

// Persistent moteur-3d --sert client
class Engine3D {
  constructor() {
    this.child = spawn(MOTEUR_3D, ['--sert'], { stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true });
    this.waiters = [];
    this.buf = '';
    this.err = '';
    this.child.stderr.on('data', (d) => { this.err = (this.err + d.toString()).slice(-1000); });
    this.child.stdout.setEncoding('utf8').on('data', (d) => {
      this.buf += d;
      const lines = this.buf.split('\n');
      this.buf = lines.pop() || '';
      for (const line of lines) {
        if (!line.trim()) continue;
        const msg = JSON.parse(line);
        const w = this.waiters.shift();
        if (w) {
          if (msg.erreur) w.reject(new Error(msg.erreur));
          else w.resolve(msg);
        }
      }
    });
    this.child.on('close', (code) => {
      for (const w of this.waiters.splice(0)) w.reject(new Error(`moteur-3d exited (${code}): ${this.err}`));
    });
  }
  ready() { return new Promise((resolve, reject) => this.waiters.push({ resolve, reject })); }
  ask(obj) {
    return new Promise((resolve, reject) => {
      this.waiters.push({ resolve, reject });
      this.child.stdin.write(JSON.stringify(obj) + '\n');
    });
  }
  stop() {
    try { this.child.stdin.end(); } catch { /* ignore */ }
  }
}

let engine3d = null;
async function render3dSegment(sceneId, layerSpec, durSec, segPath) {
  if (!engine3d) {
    engine3d = new Engine3D();
    await engine3d.ready();
  }
  const frames = Math.round(durSec * FPS);
  const raw3dPath = segPath + '.3d.mp4';
  const t0 = performance.now();
  await engine3d.ask({
    ouvre: {
      scene: layerSpec,
      dossier: HERE,
      largeur: W,
      hauteur: H,
      duree: durSec,
      ips: FPS,
      ffmpeg: [
        'ffmpeg', '-y', '-v', 'error',
        '-f', 'rawvideo', '-pix_fmt', 'nv12', '-s', `${W}x${H}`, '-r', String(FPS), '-i', '-',
        '-c:v', 'libx264', '-preset', 'fast', '-crf', '17', '-pix_fmt', 'yuv420p', raw3dPath,
      ],
    },
  });
  for (let i = 0; i < frames; i++) {
    await engine3d.ask({ image: i / FPS });
  }
  const closed = await engine3d.ask('ferme');
  const t3d = Math.round(performance.now() - t0);

  // Render pure-Rust ms-2d transparent legend overlay (lossless PNG-in-MOV) and composite over 3D video (0 Chromium!)
  const ovMovPath = segPath + '.ov.mov';
  await new Promise((resolve, reject) => {
    const child = spawn(MS_2D, ['--stdin', '--out', ovMovPath, '--fps', String(FPS), '--width', String(W), '--height', String(H)], {
      stdio: ['pipe', 'pipe', 'pipe'],
      windowsHide: true,
    });
    let stderr = '';
    child.stderr.on('data', (d) => { stderr += d.toString(); });
    child.on('error', reject);
    child.on('close', (code) => (code === 0 ? resolve() : reject(new Error(`ms-2d overlay failed (${sceneId}): ${stderr}`))));
    for (let i = 0; i < frames; i++) {
      child.stdin.write(JSON.stringify(buildLegendOverlay(sceneId, i / FPS)) + '\n');
    }
    child.stdin.end();
  });

  const ff = spawnSync('ffmpeg', [
    '-y', '-v', 'error',
    '-i', raw3dPath, '-i', ovMovPath,
    '-filter_complex', '[0:v][1:v]overlay=0:0:shortest=1[v]',
    '-map', '[v]', '-c:v', 'libx264', '-preset', 'fast', '-crf', '17', '-pix_fmt', 'yuv420p', segPath,
  ], { encoding: 'utf8', maxBuffer: 20e6 });
  fs.rmSync(raw3dPath, { force: true });
  fs.rmSync(ovMovPath, { force: true });
  if (ff.status !== 0) throw new Error(`composite failed (${sceneId}): ${ff.stderr}`);
  sceneStats.push({
    id: sceneId,
    engine: 'moteur-3d+ms-2d',
    frames,
    durSec,
    wallMs: Math.round(performance.now() - t0),
    render3dMs: t3d,
    stats: closed.ferme || closed,
  });
}

// 2. Render all 16 scenes with SHA-256 caching
const tRender0 = performance.now();
const segPaths = [];
let cacheHits = 0;
let cursorSec = 0;
const sceneStarts = {};

for (const sc of compiled.scenes) {
  const durSec = Number(sc.durationSec || sc.minDuration || 1);
  sceneStarts[sc.id] = cursorSec;
  cursorSec += durSec;
  const layer3d = (sc.layers || []).find((l) => l.use === 'scene-3d' || l.use === 'scene-hdr');
  const spec3d = layer3d
    ? (layer3d.use === 'scene-hdr' ? { sol: 'aucun', lieu: 'vide', moment: 'nuit', ...(layer3d.props || {}) } : (layer3d.props || {}))
    : null;
  const hash = crypto.createHash('sha256').update(JSON.stringify({ id: sc.id, durSec, spec3d, v: '0.7.6-r1' })).digest('hex').slice(0, 16);
  const segPath = path.join(CACHE_DIR, `seg-${sc.id}-${hash}.mp4`);
  if (fs.existsSync(segPath) && fs.statSync(segPath).size > 0) {
    cacheHits++;
    sceneStats.push({ id: sc.id, engine: 'cache', frames: Math.round(durSec * FPS), durSec, wallMs: 0 });
    console.log(`[cache] ${sc.id} (${durSec}s)`);
  } else {
    console.log(`[render] ${sc.id} (${durSec}s) -> ${spec3d ? 'moteur-3d+ms-2d' : 'ms-2d'}`);
    if (spec3d) {
      await render3dSegment(sc.id, spec3d, durSec, segPath);
    } else {
      await render2dSegment(sc.id, durSec, segPath);
    }
  }
  segPaths.push(segPath);
}
if (engine3d) engine3d.stop();
phaseMs.render = Number((performance.now() - tRender0).toFixed(2));

// 3. Build audio track using ONLY real downloaded CC0 Openverse WAVs (ZERO atelier sounds!) + Caret musique.wav
const tAudio0 = performance.now();
const SONS = path.join(HERE, 'sons');
const cues = [];
const pushCue = (file, atSec, gain = 0.55) => {
  const full = path.join(SONS, file);
  if (fs.existsSync(full)) cues.push({ file: full, atSec, gain });
};
// Typing clicks for "Write one line." (write scene)
for (let i = 0; i < 12; i++) pushCue('keyboard-click.wav', 2.2 + i * 0.095, 0.28);
// Monolith drop
pushCue('whoosh-impact.wav', sceneStarts.fall + 0.45, 0.72);
// Domino cascade clicks
for (let i = 0; i < 16; i++) pushCue('domino-clatter.wav', sceneStarts.loop + 2.55 + i * 0.24, 0.35);
// 200k galaxy synth pad
pushCue('space-synth.wav', sceneStarts.light + 0.0, 0.55);
// The Fifer wipe + flute note
pushCue('whoosh-impact.wav', sceneStarts.picture + 0.7, 0.6);
pushCue('flute-fife.wav', sceneStarts.picture + 2.8, 0.55);
// Typo & fix blips
pushCue('keyboard-click.wav', sceneStarts.mistake + 0.2, 0.3);
pushCue('ui-blip.wav', sceneStarts.mistake + 4.0, 0.65);
// Counter & zoom
pushCue('ui-blip.wav', sceneStarts.less + 3.1, 0.55);
pushCue('whoosh-impact.wav', sceneStarts.less + 6.0, 0.6);
// 8 match-cuts
for (const place of ['desert', 'city', 'sea', 'forest', 'temple', 'statue', 'village', 'pyramids']) {
  const st = sceneStarts[`in-${place}`];
  if (st !== undefined) pushCue('whoosh-impact.wav', st, 0.48);
}
// Outro typing + chord
for (let i = 0; i < 8; i++) pushCue('keyboard-click.wav', sceneStarts.name + 1.1 + i * 0.08, 0.25);
pushCue('ui-blip.wav', sceneStarts.name + 3.8, 0.5);

const rawMixWav = path.join(CACHE_DIR, 'mix-raw.wav');
const masterWav = path.join(CACHE_DIR, 'mix-master.wav');
const totalDur = cursorSec;
const musiquePath = path.join(HERE, 'voix/musique.wav');
const hasMusique = fs.existsSync(musiquePath);

const ffIn = hasMusique ? ['-i', musiquePath] : ['-f', 'lavfi', '-t', String(totalDur), '-i', 'anullsrc=r=48000:cl=stereo'];
const fc = [hasMusique ? `[0:a]atrim=0:${totalDur},volume=0.85[bed]` : `[0:a]atrim=0:${totalDur}[bed]`];
const mixInputs = ['[bed]'];
cues.forEach((c, idx) => {
  ffIn.push('-i', c.file);
  const dMs = Math.max(0, Math.round(c.atSec * 1000));
  fc.push(`[${idx + 1}:a]volume=${c.gain},adelay=${dMs}|${dMs}[c${idx}]`);
  mixInputs.push(`[c${idx}]`);
});
fc.push(`${mixInputs.join('')}amix=inputs=${mixInputs.length}:duration=first:normalize=0,atrim=0:${totalDur}[aout]`);
const mixRes = spawnSync('ffmpeg', ['-y', '-v', 'error', ...ffIn, '-filter_complex', fc.join(';'), '-map', '[aout]', '-ac', '2', '-ar', '48000', '-c:a', 'pcm_s16le', rawMixWav], { encoding: 'utf8', maxBuffer: 20e6 });
if (mixRes.status !== 0) throw new Error(`audio mix failed: ${mixRes.stderr}`);

const masterRes = spawnSync(MS_AUDIO, ['master', rawMixWav, masterWav, '--lufs', '-16', '--tp', '-1.5', '--fade-out', '0.5'], { encoding: 'utf8', timeout: 60_000 });
if (masterRes.status !== 0) throw new Error(`ms-audio master failed: ${masterRes.stderr}`);
const analyzeRes = spawnSync(MS_AUDIO, ['analyze', masterWav], { encoding: 'utf8', timeout: 30_000 });
let audioReport = null;
try { audioReport = JSON.parse(analyzeRes.stdout.trim()); } catch { /* ignore */ }
phaseMs.audio = Number((performance.now() - tAudio0).toFixed(2));

// 4. Concat segments with `-c copy` and mux mastered AAC audio
const tMux0 = performance.now();
const listFile = path.join(CACHE_DIR, 'concat.txt');
fs.writeFileSync(listFile, segPaths.map((p) => `file '${p.replace(/\\/g, '/').replace(/'/g, "'\\''")}'`).join('\n') + '\n', 'utf8');
const muxRes = spawnSync('ffmpeg', [
  '-y', '-v', 'error',
  '-f', 'concat', '-safe', '0', '-i', listFile,
  '-i', masterWav,
  '-c:v', 'copy',
  '-c:a', 'aac', '-b:a', '192k', '-ar', '48000', '-ac', '2',
  '-shortest', '-movflags', '+faststart',
  OUT,
], { encoding: 'utf8', maxBuffer: 20e6 });
if (muxRes.status !== 0) throw new Error(`final mux failed: ${muxRes.stderr}`);
phaseMs.mux = Number((performance.now() - tMux0).toFixed(2));
phaseMs.total = Number((performance.now() - tAll0).toFixed(2));

const summary = {
  out: OUT,
  cacheHits,
  totalScenes: compiled.scenes.length,
  totalDurSec: totalDur,
  cueCount: cues.length,
  atelierSoundsUsed: 0,
  phaseMs,
  audioReport,
  scenes: sceneStats,
};
if (METRICS_OUT) {
  fs.mkdirSync(path.dirname(METRICS_OUT), { recursive: true });
  fs.writeFileSync(METRICS_OUT, JSON.stringify(summary, null, 2) + '\n', 'utf8');
}
console.log(JSON.stringify({ out: OUT, cacheHits, totalDurSec: totalDur, phaseMs, cueCount: cues.length, atelierSoundsUsed: 0 }));
