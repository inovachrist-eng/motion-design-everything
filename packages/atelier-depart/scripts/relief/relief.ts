/** Le peu qu'il faut pour dessiner en vraie 3D lisse dans la page (WebGL2), et une seule carte graphique pour tous. */
export type Gl = WebGL2RenderingContext;
export type M4 = Float32Array;

let gl: Gl | undefined;
/** Une toile 3D partagée, à la taille demandée. On la recopie dans la sienne aussitôt dessinée. */
export function toile3d(l: number, h: number): Gl {
  if (!gl) {
    const c = document.createElement('canvas');
    const g = c.getContext('webgl2', { antialias: true, alpha: true, premultipliedAlpha: true, preserveDrawingBuffer: true });
    if (!g) throw new Error('relief: this browser has no WebGL2');
    gl = g;
  }
  if (gl.canvas.width !== l || gl.canvas.height !== h) { gl.canvas.width = l; gl.canvas.height = h; }
  gl.viewport(0, 0, l, h);
  return gl;
}

export function programme(g: Gl, sommet: string, couleur: string) {
  const p = g.createProgram()!;
  for (const [type, code] of [[g.VERTEX_SHADER, sommet], [g.FRAGMENT_SHADER, couleur]] as const) {
    const s = g.createShader(type)!;
    g.shaderSource(s, `#version 300 es\nprecision highp float;\n${code}`); g.compileShader(s);
    if (!g.getShaderParameter(s, g.COMPILE_STATUS)) throw new Error(`relief: ${g.getShaderInfoLog(s)}`);
    g.attachShader(p, s);
  }
  g.linkProgram(p);
  if (!g.getProgramParameter(p, g.LINK_STATUS)) throw new Error(`relief: ${g.getProgramInfoLog(p)}`);
  const place = new Map<string, WebGLUniformLocation | null>();
  const ou = (n: string) => { if (!place.has(n)) place.set(n, g.getUniformLocation(p, n)); return place.get(n)!; };
  return {
    p, ou,
    /** Un nombre, 2 à 4 nombres, ou une matrice de 16. */
    met(valeurs: Record<string, number | ArrayLike<number>>) {
      g.useProgram(p);
      for (const [n, v] of Object.entries(valeurs)) {
        const u = ou(n);
        if (typeof v === 'number') g.uniform1f(u, v);
        else if (v.length === 16) g.uniformMatrix4fv(u, false, v as Float32Array);
        else if (v.length === 2) g.uniform2f(u, v[0]!, v[1]!);
        else if (v.length === 3) g.uniform3f(u, v[0]!, v[1]!, v[2]!);
        else g.uniform4f(u, v[0]!, v[1]!, v[2]!, v[3]!);
      }
    },
  };
}

/** Une image posée sur la carte graphique, avec ses versions floues (mipmaps) pour les ombres douces. */
export function texture(g: Gl, source: TexImageSource, ancienne?: WebGLTexture | null): WebGLTexture {
  const x = ancienne ?? g.createTexture()!;
  g.bindTexture(g.TEXTURE_2D, x);
  g.pixelStorei(g.UNPACK_FLIP_Y_WEBGL, true); g.pixelStorei(g.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
  g.texImage2D(g.TEXTURE_2D, 0, g.RGBA, g.RGBA, g.UNSIGNED_BYTE, source);
  g.generateMipmap(g.TEXTURE_2D);
  g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, g.LINEAR_MIPMAP_LINEAR);
  g.texParameteri(g.TEXTURE_2D, g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE);
  return x;
}

type V3 = readonly [number, number, number];
export const moins = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const croix = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const unite = (a: V3): V3 => { const n = Math.hypot(...a) || 1; return [a[0] / n, a[1] / n, a[2] / n]; };
const point = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** L'œil et ce qu'il regarde : une matrice pour tout le dessin. `champ` en degrés, en hauteur. */
export function camera(oeil: V3, vers: V3, champ: number, rapport: number, penche = 0): M4 {
  const z = unite(moins(oeil, vers));
  const x0 = unite(croix([Math.sin(penche), Math.cos(penche), 0], z));
  const y0 = croix(z, x0);
  const f = 1 / Math.tan((champ * Math.PI) / 360), [n, l] = [0.05, 100];
  const [a, b] = [(l + n) / (n - l), (2 * l * n) / (n - l)];
  const [tx, ty, tz] = [-point(x0, oeil), -point(y0, oeil), -point(z, oeil)];
  const fx = f / rapport;
  return new Float32Array([
    fx * x0[0], f * y0[0], a * z[0], -z[0], fx * x0[1], f * y0[1], a * z[1], -z[1],
    fx * x0[2], f * y0[2], a * z[2], -z[2], fx * tx, f * ty, a * tz + b, -tz,
  ]);
}
export const couleur3 = (c: string): V3 => { const n = parseInt(c.slice(1, 7), 16); return [(n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255]; };

/** Un chemin lisse qui passe par tous les points. `k` de 0 à 1. */
export function chemin(points: V3[], k: number): V3 {
  const n = points.length - 1;
  const x = Math.min(0.99999, Math.max(0, k)) * n;
  const i = Math.floor(x), u = x - i;
  const p = (j: number) => points[Math.min(n, Math.max(0, j))]!;
  const [a, b, c, d] = [p(i - 1), p(i), p(i + 1), p(i + 2)];
  return [0, 1, 2].map((q) => 0.5 * (2 * b[q]! + (c[q]! - a[q]!) * u + (2 * a[q]! - 5 * b[q]! + 4 * c[q]! - d[q]!) * u * u + (3 * b[q]! - a[q]! - 3 * c[q]! + d[q]!) * u ** 3)) as unknown as V3;
}
