/** Runs inside the page: everything here must stand alone, without imports or outer variables. */
export interface SeenText { obj: string | null; id: string; part: string | null; x: number; y: number; w: number; h: number; px: number; opacity: number; color: string; hiddenBy: string | null }
export interface SeenObject { key: string; shown: boolean; opacity: number; box: { x: number; y: number; w: number; h: number } | null; upscale: number; mediaSpread: number | null; thumb: number[] | null }
export interface Seen { texts: SeenText[]; objects: SeenObject[]; strays: string[]; travelling: boolean }

export function look(): Seen {
  const opacityOf = (e: Element) => { let o = 1; for (let x: Element | null = e; x; x = x.parentElement) o *= Number(getComputedStyle(x).opacity); return o; };
  const ownerOf = (e: Element) => e.closest<HTMLElement>('[data-obj]')?.dataset.obj ?? null;
  const visible = (e: HTMLElement) => e.getClientRects().length > 0 && getComputedStyle(e).visibility !== 'hidden';

  const texts = [...document.querySelectorAll<HTMLElement>('[data-text],[data-credit]')].filter(visible).map((e) => {
    const r = e.getBoundingClientRect();
    let hiddenBy: string | null = null;
    for (const f of [0.1, 0.3, 0.5, 0.7, 0.9]) {
      const [x, y] = [r.x + r.width * f, r.y + r.height / 2];
      if (x < 0 || y < 0 || x >= innerWidth || y >= innerHeight) continue;
      for (const top of document.elementsFromPoint(x, y)) {
        if (top === e || top.contains(e)) break;
        if (top.closest('[data-text],[data-credit],[data-banner]')) continue;
        const s = getComputedStyle(top);
        const paints = top instanceof HTMLImageElement || (top instanceof SVGElement && s.fill !== 'none' && top.tagName !== 'svg') || s.backgroundImage !== 'none' || !/^(transparent|rgba\(.*, 0\))$/.test(s.backgroundColor);
        if (paints && opacityOf(top) > 0.1) { hiddenBy = ownerOf(top) ?? top.tagName.toLowerCase(); break; }
      }
      if (hiddenBy) break;
    }
    const id = e.dataset.text ?? 'credit';
    const s = getComputedStyle(e);
    return { obj: ownerOf(e), id, part: id.includes('.') ? id.split('.')[0]! : null, x: r.x, y: r.y, w: r.width, h: r.height, px: (parseFloat(s.fontSize) * r.height) / Math.max(1, e.offsetHeight), opacity: opacityOf(e), color: s.color, hiddenBy };
  });

  const objects = [...document.querySelectorAll<HTMLElement>('[data-obj]')].map((root) => {
    const img = root.querySelector('img');
    const shown = visible(root) || [...root.querySelectorAll<HTMLElement>('[data-text],img')].some(visible) || [...root.querySelectorAll('svg *')].some((x) => x.getClientRects().length > 0);
    const parts = [...root.querySelectorAll('[data-text],svg *'), ...(img ? [img.parentElement!] : [])].map((x) => x.getBoundingClientRect()).filter((r) => r.width + r.height > 0);
    const [x, y] = [Math.min(...parts.map((r) => r.left)), Math.min(...parts.map((r) => r.top))];
    const box = parts.length ? { x, y, w: Math.max(...parts.map((r) => r.right)) - x, h: Math.max(...parts.map((r) => r.bottom)) - y } : null;
    let [upscale, mediaSpread, thumb] = [0, null, null] as [number, number | null, number[] | null];
    if (img && shown && img.naturalWidth) {
      const r = img.getBoundingClientRect();
      upscale = Math.max(r.width / img.naturalWidth, r.height / img.naturalHeight);
      const c = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!;
      c.canvas.width = 48; c.canvas.height = 27;
      c.drawImage(img, 0, 0, 48, 27);
      const d = c.getImageData(0, 0, 48, 27).data;
      thumb = Array.from({ length: 48 * 27 }, (_, i) => 0.2126 * d[i * 4]! + 0.7152 * d[i * 4 + 1]! + 0.0722 * d[i * 4 + 2]!);
      const mean = thumb.reduce((a, b) => a + b, 0) / thumb.length;
      mediaSpread = Math.sqrt(thumb.reduce((a, b) => a + (b - mean) ** 2, 0) / thumb.length);
    }
    return { key: root.dataset.obj!, shown, opacity: opacityOf(root.querySelector('[data-motion]') ?? root), box, upscale, mediaSpread, thumb };
  });

  const world = document.querySelector<HTMLElement>('[data-world]')!;
  const strays = [...world.children, ...(world.nextElementSibling?.children ?? [])].filter((e): e is HTMLElement => e instanceof HTMLElement && !('obj' in e.dataset || 'move' in e.dataset || 'credit' in e.dataset || 'station' in e.dataset || 'bar' in e.dataset) && e.getClientRects().length > 0).map((e) => (e.textContent || e.tagName).slice(0, 40));
  const travelling = [...document.querySelectorAll<HTMLElement>('[data-move]')].some((e) => e.style.display !== 'none');
  return { texts, objects, strays, travelling };
}

/** Real contrast: each text colour against the pixels it is drawn on (picture taken without the texts). */
export async function contrasts(a: { png: string; items: { x: number; y: number; w: number; h: number; color: string }[] }): Promise<number[]> {
  const bitmap = await createImageBitmap(new Blob([Uint8Array.from(atob(a.png), (c) => c.charCodeAt(0))], { type: 'image/png' }));
  const c = new OffscreenCanvas(bitmap.width, bitmap.height).getContext('2d', { willReadFrequently: true })!;
  c.drawImage(bitmap, 0, 0);
  const lin = (v: number) => { const s = v / 255; return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4; };
  const lum = (r: number, g: number, b: number) => 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
  return a.items.map((t) => {
    const [x, y] = [Math.max(0, Math.floor(t.x)), Math.max(0, Math.floor(t.y))];
    const [w, h] = [Math.min(bitmap.width - x, Math.ceil(t.w)), Math.min(bitmap.height - y, Math.ceil(t.h))];
    if (w < 1 || h < 1) return 21;
    const ink = lum(...(t.color.match(/[\d.]+/g)!.slice(0, 3).map(Number) as [number, number, number]));
    const d = c.getImageData(x, y, w, h).data;
    const all: number[] = [];
    for (let i = 0; i < d.length; i += 16) { const l = lum(d[i]!, d[i + 1]!, d[i + 2]!); all.push((Math.max(l, ink) + 0.05) / (Math.min(l, ink) + 0.05)); }
    // The worst tenth decides: a text is unreadable as soon as a few letters are.
    return all.sort((p, q) => p - q)[Math.floor(all.length / 10)]!;
  });
}

/** Share of the picture that differs from an empty stage. Also keeps a thumbnail for the contact sheet. */
export async function picture(a: { png: string; label: string | null; reference: boolean }): Promise<number> {
  const w = window as unknown as { __qa: { empty?: Uint8ClampedArray; thumbs: OffscreenCanvas[] } };
  w.__qa ??= { thumbs: [] };
  const bitmap = await createImageBitmap(new Blob([Uint8Array.from(atob(a.png), (c) => c.charCodeAt(0))], { type: 'image/png' }));
  const c = new OffscreenCanvas(480, 300).getContext('2d', { willReadFrequently: true })!;
  c.imageSmoothingQuality = 'high';
  c.drawImage(bitmap, 0, 0, 480, 270);
  const d = c.getImageData(0, 0, 480, 270).data;
  if (a.reference) { w.__qa.empty = d; return 0; }
  if (a.label !== null) {
    c.fillStyle = '#fff'; c.fillRect(0, 270, 480, 30);
    c.fillStyle = '#111'; c.font = '18px "MDE Text"'; c.fillText(a.label, 8, 291, 464);
    w.__qa.thumbs.push(c.canvas);
  }
  const e = w.__qa.empty!;
  let n = 0;
  for (let i = 0; i < d.length; i += 4) if (Math.max(Math.abs(d[i]! - e[i]!), Math.abs(d[i + 1]! - e[i + 1]!), Math.abs(d[i + 2]! - e[i + 2]!)) > 40) n++;
  return n / (d.length / 4);
}

export async function sheet(from: number): Promise<string | null> {
  const list = (window as unknown as { __qa: { thumbs: OffscreenCanvas[] } }).__qa.thumbs.slice(from, from + 40);
  if (!list.length) return null;
  const c = new OffscreenCanvas(4 * 490, Math.ceil(list.length / 4) * 310);
  const g = c.getContext('2d')!;
  g.fillStyle = '#ddd'; g.fillRect(0, 0, c.width, c.height);
  list.forEach((t, i) => g.drawImage(t, (i % 4) * 490 + 5, Math.floor(i / 4) * 310 + 5));
  const bytes = new Uint8Array(await (await c.convertToBlob({ type: 'image/png' })).arrayBuffer());
  let s = '';
  for (let i = 0; i < bytes.length; i += 8192) s += String.fromCharCode(...bytes.subarray(i, i + 8192));
  return btoa(s);
}
