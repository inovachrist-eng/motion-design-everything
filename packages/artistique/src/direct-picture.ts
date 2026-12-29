/**
 * The pictures of a page, taken without photographing it.
 *
 * `Page.captureScreenshot` packs every picture as a JPEG on one processor core: 115 ms out of 165 for a 1080p picture on a small PC,
 * measured. Here the page is drawn into a canvas by the graphics card, turned there into the colours of a video, and its raw bytes
 * are sent to the local server: nothing is packed, nothing is lost on the way.
 *
 * Needs a browser that knows how to draw an element into a canvas (`DIRECT_FLAG`). Without it, or when the picture is not the one
 * a photo gives, `open` says why and the render takes photos as before.
 */

export const DIRECT_FLAG = '--enable-blink-features=CanvasDrawElement';
/** After so many pictures, the browser is asked to free what they left: 2.7 GB after 200 of them without it, 0.6 GB with it. */
export const TIDY_EVERY = 20;

/** How far a direct picture may be from a photo, on 255: on the whole picture, and in its worst tile. */
export const ALIKE = { mean: 1.5, tile: 6 };

/** Full-range BT.601, as in a JPEG: what the encoder already receives. Four bytes of NV12 in each point drawn. */
const TO_NV12 = `#version 300 es
precision highp float; precision highp int;
uniform sampler2D P; uniform ivec2 T; out vec4 o;
vec3 at(ivec2 p) { return texelFetch(P, clamp(p, ivec2(0), T - 1), 0).rgb; }
float y(ivec2 p) { return dot(at(p), vec3(.299, .587, .114)); }
vec2 uv(ivec2 p) { vec3 c = (at(p) + at(p + ivec2(1, 0)) + at(p + ivec2(0, 1)) + at(p + ivec2(1, 1))) * .25;
  return vec2(dot(c, vec3(-.168736, -.331264, .5)), dot(c, vec3(.5, -.418688, -.081312))) + 128. / 255.; }
void main() {
  ivec2 q = ivec2(gl_FragCoord.xy); int x = q.x * 4;
  if (q.y < T.y) { o = vec4(y(ivec2(x, q.y)), y(ivec2(x + 1, q.y)), y(ivec2(x + 2, q.y)), y(ivec2(x + 3, q.y))); }
  else { int l = (q.y - T.y) * 2; o = vec4(uv(ivec2(x, l)), uv(ivec2(x + 2, l))); }
}`;

/** Run in the page. Everything it needs is inside: it is sent as text. */
/* c8 ignore start */
function inPage(L: number, H: number, address: string, shader: string, over: boolean) {
  const w = window as unknown as { seekTo(t: number): unknown; __direct: unknown };
  type Drawer = CanvasRenderingContext2D & { drawElementImage(e: Element, x: number, y: number): void };
  type Painted = HTMLCanvasElement & { onpaint: (() => void) | null; requestPaint(): void };
  const size = `position:absolute;left:0;top:0;width:${L}px;height:${H}px;`;
  const sheet = document.createElement('canvas') as Painted;
  if (typeof sheet.requestPaint !== 'function' || !('drawElementImage' in CanvasRenderingContext2D.prototype)) throw new Error('this browser cannot draw an element');
  if (L % 4 || H % 2) throw new Error('this size does not fit');
  sheet.width = L; sheet.height = H; sheet.style.cssText = `${size}display:block`;
  sheet.setAttribute('layoutsubtree', ''); sheet.setAttribute('content', 'drawable');
  const all = document.createElement('div');
  all.setAttribute('drawable', '');
  all.className = document.body.className;
  all.style.cssText = `${document.body.style.cssText};${size}margin:0;overflow:hidden;background:${getComputedStyle(document.body).background}`;
  const moved = [...document.body.children].filter((e) => !['SCRIPT', 'STYLE', 'LINK'].includes(e.tagName));
  const before = document.body.firstChild;
  all.append(...moved); sheet.append(all); document.body.insertBefore(sheet, before);

  const flat = sheet.getContext('2d', { alpha: over }) as Drawer;
  const g = new OffscreenCanvas(1, 1).getContext('webgl2', { antialias: false, alpha: true, powerPreference: 'high-performance' })!;
  if (!g) throw new Error('no WebGL 2');
  // Laid over a 3D picture: the four bytes of each point, its transparency included.
  const wide = over ? L : L / 4, high = over ? H : H * 1.5, bytes = wide * high * 4;
  const program = g.createProgram()!;
  for (const [kind, code] of [[g.VERTEX_SHADER, '#version 300 es\nvoid main() { vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2. - 1., 0., 1.); }'], [g.FRAGMENT_SHADER, shader]] as const) {
    const s = g.createShader(kind)!; g.shaderSource(s, code); g.compileShader(s);
    if (!g.getShaderParameter(s, g.COMPILE_STATUS)) throw new Error(g.getShaderInfoLog(s) ?? 'shader');
    g.attachShader(program, s);
  }
  g.linkProgram(program); g.useProgram(program);
  g.uniform2i(g.getUniformLocation(program, 'T'), L, H);
  const texture = () => { const t = g.createTexture(); g.bindTexture(g.TEXTURE_2D, t); for (const k of [g.TEXTURE_MIN_FILTER, g.TEXTURE_MAG_FILTER]) g.texParameteri(g.TEXTURE_2D, k, g.NEAREST); return t; };
  const target = texture(); g.texStorage2D(g.TEXTURE_2D, 1, g.RGBA8, wide, high);
  g.bindFramebuffer(g.FRAMEBUFFER, g.createFramebuffer());
  g.viewport(0, 0, wide, high);
  const drawn = texture(); g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, L, H, 0, g.RGBA, g.UNSIGNED_BYTE, null);
  g.framebufferTexture2D(g.FRAMEBUFFER, g.COLOR_ATTACHMENT0, g.TEXTURE_2D, over ? drawn : target, 0);
  // Three pictures under way: one being drawn, one coming back from the card, one on the road.
  const slots = [0, 1, 2].map(() => { const b = g.createBuffer(); g.bindBuffer(g.PIXEL_PACK_BUFFER, b); g.bufferData(g.PIXEL_PACK_BUFFER, bytes, g.STREAM_READ); return { b, bytes: new Uint8Array(bytes), fence: null as WebGLSync | null, sent: Promise.resolve() as Promise<unknown> }; });
  const waiting: typeof slots = [];
  let turn = 0, road: Promise<unknown> = Promise.resolve();

  const paint = async (t: number) => {
    const work = w.seekTo(t); if (work) await work;
    await new Promise<void>((ok, ko) => {
      const late = setTimeout(() => ko(new Error('the page did not draw in 30 s')), 30_000);
      sheet.onpaint = () => { sheet.onpaint = null; clearTimeout(late); try { if (over) flat.clearRect(0, 0, L, H); flat.drawElementImage(all, 0, 0); ok(); } catch (e) { ko(e); } };
      sheet.requestPaint();
    });
  };
  const collect = async () => {
    const s = waiting.shift(); if (!s) return;
    while (g.clientWaitSync(s.fence!, g.SYNC_FLUSH_COMMANDS_BIT, 0) === g.TIMEOUT_EXPIRED) await new Promise((r) => setTimeout(r, 1));
    // A card that lost its memory gives black pictures without a word.
    if (g.isContextLost()) throw new Error('the graphics card stopped');
    g.deleteSync(s.fence!); s.fence = null;
    g.bindBuffer(g.PIXEL_PACK_BUFFER, s.b); g.getBufferSubData(g.PIXEL_PACK_BUFFER, 0, s.bytes);
    // One after the other: the pictures arrive in their order.
    s.sent = road = road.then(async () => { const r = await fetch(address, { method: 'POST', body: s.bytes }); if (!r.ok) throw new Error(`picture refused: ${await r.text()}`); });
    s.sent.catch(() => {});
  };
  w.__direct = {
    async take(t: number) {
      const s = slots[turn++ % slots.length]!;
      await s.sent;
      await paint(t);
      g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, sheet);
      if (!over) g.drawArrays(g.TRIANGLES, 0, 3);
      g.bindBuffer(g.PIXEL_PACK_BUFFER, s.b); g.readPixels(0, 0, wide, high, g.RGBA, g.UNSIGNED_BYTE, 0);
      s.fence = g.fenceSync(g.SYNC_GPU_COMMANDS_COMPLETE, 0); g.flush();
      waiting.push(s);
      if (waiting.length > 1) await collect();
    },
    async end() { while (waiting.length) await collect(); await road; },
    /** A small copy of what is drawn at `t`, to compare it with a photo. */
    async look(t: number, photo?: string) {
      const l = 320, h = 180, small = (from: CanvasImageSource) => { const c = new OffscreenCanvas(l, h).getContext('2d', { willReadFrequently: true })!; c.imageSmoothingQuality = 'high'; c.fillStyle = '#808080'; c.fillRect(0, 0, l, h); c.drawImage(from, 0, 0, l, h); return c.getImageData(0, 0, l, h).data; };
      if (!photo) { await paint(t); return undefined; }
      const image = new Image(); image.src = photo; await image.decode();
      const [a, b] = [small(sheet), small(image)];
      const tiles = new Float64Array(16 * 9); let sum = 0;
      for (let i = 0; i < a.length; i += 4) {
        const d = (Math.abs(a[i]! - b[i]!) + Math.abs(a[i + 1]! - b[i + 1]!) + Math.abs(a[i + 2]! - b[i + 2]!)) / 3, p = i / 4;
        sum += d; tiles[Math.floor(p / l / 20) * 16 + Math.floor((p % l) / 20)]! += d / 400;
      }
      return { mean: sum / (l * h), tile: Math.max(...tiles) };
    },
    /** The page as it was: the render takes photos. */
    undo() { for (const e of moved) document.body.insertBefore(e, sheet); sheet.remove(); delete w.__direct; },
  };
}
/* c8 ignore stop */

/** What the page runs to be ready to give its pictures to `address`; `over` for what is laid over a 3D picture. */
export const directScript = (width: number, height: number, address: string, over = false): string =>
  `(() => { const __name = (f) => f; (${inPage.toString()})(${width}, ${height}, ${JSON.stringify(address)}, ${JSON.stringify(TO_NV12)}, ${over}); return true; })()`;

/** What FFmpeg is told of these pictures. */
export const directInput = (width: number, height: number): string[] => ['-f', 'rawvideo', '-pix_fmt', 'nv12', '-color_range', 'pc', '-colorspace', 'bt470bg', '-s', `${width}x${height}`];
export const alike = (gap: { mean: number; tile: number }): boolean => gap.mean <= ALIKE.mean && gap.tile <= ALIKE.tile;
