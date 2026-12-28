import { useEffect, useLayoutEffect, useMemo, useRef } from 'react';
import { branchOut, breathe, filmKey, join, type Cell } from '@hooks/living-graph';
import { moves } from '@hooks/useMotion';
import { t } from '@locales/index';
import type { AtelierBond } from '@services/api/types/AtelierBond';
import type { AtelierCard } from '@services/api/types/AtelierCard';
import type { AtelierFilm } from '@services/api/types/AtelierFilm';
import { GREY, posterOf, signOf, tone, type Poster } from '../data/pictures';

/** A path the AI follows: its words, then the items it reached, the closest first. */
export interface Thought { key: string; words: string; items: string[] }
/** Space covered by what floats over the drawing. */
export interface Cover { top: number; right: number; bottom: number; left: number }
interface Props {
  films: AtelierFilm[];
  cards: AtelierCard[];
  bonds: AtelierBond[];
  /** Those a search or a filter keeps; all when absent. */
  kept?: Set<string>;
  chosen?: string;
  thought?: Thought;
  cover: Cover;
  /** Grows when the person asks to see it all again. */
  whole: number;
  onChoose: (id?: string) => void;
  /** Whether the person moved away from the whole view. */
  onAway: (away: boolean) => void;
}

const STEP = 0.5; // seconds between two items of a thought
const TILE = { w: 148, h: 83 };
const FONT = '"Plus Jakarta Sans Variable", sans-serif';
const cut = (name: string, most: number) => (name.length > most ? `${name.slice(0, most - 1).replace(/[\s:,;.]+$/, '')}…` : name);
const ease = (x: number) => { const c = Math.min(1, Math.max(0, x)); return c * c * (3 - 2 * c); };
const shapeOf = (w: number, h: number) => Math.min(2, Math.max(0.5, w / Math.max(1, h)));
const seed = (id: string) => { let n = 7; for (const c of id) n = (n * 31 + c.charCodeAt(0)) | 0; return (Math.abs(n) % 1000) / 1000; };

/**
 * The memory as something that grows. Films are the roots, with their own picture; what each one taught spreads
 * from it in branches of its colour. Everything pushes and pulls: take one, the others follow.
 * When the AI looks for something, threads leave its words and wake what they reach.
 */
export function AtelierNetwork({ films, cards, bonds, kept, chosen, thought, cover, whole, onChoose, onAway }: Props) {
  const glass = useRef<HTMLCanvasElement>(null);
  const cells = useRef(new Map<string, Cell>());
  const posters = useRef(new Map<string, Poster>());
  const world = useMemo(() => {
    const grown = branchOut(films, cards, bonds);
    const near = new Map<string, Set<string>>(grown.cells.map((c) => [c.id, new Set([c.id])]));
    const meet = (a: string, b: string) => { if (near.has(a) && near.has(b)) { near.get(a)!.add(b); near.get(b)!.add(a); } };
    for (const b of grown.bonds) meet(b.from, b.to);
    for (const c of cards) { for (const l of c.links) meet(c.id, l); for (const f of c.films) meet(filmKey(f), c.id); }
    return { grown, near, card: new Map(cards.map((c) => [c.id, c])), film: new Map(films.map((f) => [filmKey(f.id), f])) };
  }, [films, cards, bonds]);

  // What the drawing reads at each picture, without waking React.
  const now = useRef({ kept, chosen, cover, onChoose, onAway });
  useLayoutEffect(() => { now.current = { kept, chosen, cover, onChoose, onAway }; });
  const wake = useRef<() => void>(() => {});
  const gather = useRef<() => void>(() => {});
  const think = useRef<{ of?: Thought; from: number }>({ from: 0 });
  useEffect(() => { think.current = { of: thought, from: performance.now() }; wake.current(); }, [thought]);
  useEffect(() => { wake.current(); }, [kept, chosen, cover]);
  useEffect(() => { gather.current(); }, [whole]);
  const view = useRef({ x: 0, y: 0, k: 0 });
  const shape = useRef(0);

  useEffect(() => {
    const el = glass.current!;
    const g = el.getContext('2d')!;
    let spread = shape.current || 1.6;
    cells.current = join(cells.current, world.grown, spread);
    const all = cells.current;
    const list = [...all.values()];
    const pulls = world.grown.bonds.map((bond) => ({ bond, a: all.get(bond.from)!, b: all.get(bond.to)! }));
    const branches = [...pulls].sort((p, q) => q.a.depth - p.a.depth);
    const phase = new Map(list.map((c) => [c.id, seed(c.id) * 6.28]));
    const layered = [...list].sort((p, q) => Number(p.film) - Number(q.film) || q.depth - p.depth);
    const named = [...list].sort((p, q) => Number(q.film) - Number(p.film) || q.r - p.r);
    const spot = new Map(list.map((c) => [c.id, { x: 0, y: 0, k: 1 }]));
    const signs = new Map<string, HTMLImageElement>();
    const eye = view.current;
    const goal = { ...eye };
    let [w, h, frame, last, touched, visible, heat] = [1, 1, 0, 0, performance.now(), true, 1];
    let away = false;
    let hovered: string | undefined;
    let aimed: string | undefined;
    const pointers = new Map<number, { x: number; y: number }>();
    let held: { cell?: Cell; moved: boolean; x: number; y: number } | undefined;
    const lean = { x: 0, y: 0, tx: 0, ty: 0 };
    let colors = { ink: '', soft: '', page: '', surface: '', dark: false };
    const dress = () => { const s = getComputedStyle(document.documentElement); const v = (n: string) => s.getPropertyValue(n).trim(); colors = { ink: v('--ink'), soft: v('--ink-soft'), page: v('--page'), surface: v('--surface'), dark: document.documentElement.dataset.theme === 'dark' }; };
    dress();
    if (!moves()) { for (const c of list) { c.grown = 1; c.wait = 0; } for (let i = 0; i < 420; i++) breathe(list, pulls, 1 - i / 420); heat = 0; }

    const tintOf = (id: string) => posters.current.get(world.film.has(id) ? id : filmKey(world.card.get(id)?.films[0] ?? ''))?.tint ?? GREY;
    const room = () => { const { cover: c } = now.current; return { x: c.left, y: c.top, w: Math.max(120, w - c.left - c.right), h: Math.max(120, h - c.top - c.bottom) }; };
    /** Where to stand to see these, inside the free part of the page. */
    const frameOf = (some: Cell[], most: number) => {
      let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
      for (const c of some) { const [rx, ry] = c.film ? [TILE.w / 2 + 12, TILE.h / 2 + 34] : [c.r + 30, c.r + 22]; x0 = Math.min(x0, c.x - rx); x1 = Math.max(x1, c.x + rx); y0 = Math.min(y0, c.y - ry); y1 = Math.max(y1, c.y + ry); }
      if (x0 > x1) return { x: 0, y: 0, k: 1 };
      const r = room();
      return { x: (x0 + x1) / 2, y: (y0 + y1) / 2, k: Math.min(most, Math.max(0.3, Math.min(r.w / (x1 - x0), r.h / (y1 - y0)))) };
    };

    const draw = (time: number) => {
      frame = 0;
      const { kept, chosen } = now.current;
      const calm = moves();
      const idle = calm && time - touched > 45_000;
      if (time - last < (idle ? 62 : 30)) { ask(); return; }
      const dt = Math.min(0.08, (time - last) / 1000);
      last = time;

      // Life: birth, then the push and pull of all on all.
      let growing = false;
      for (const c of list) if (c.grown < 1) { growing = true; if (c.wait > 0) c.wait -= dt; else c.grown = Math.min(1, c.grown + dt * 1.6); }
      if (growing || held?.cell) heat = Math.max(heat, 0.7);
      if (heat > 0.004) { breathe(list, pulls, heat, spread); breathe(list, pulls, heat, spread); heat *= 0.985; }

      const th = think.current;
      const thinking = th.of ? (time - th.from) / 1000 : 0;
      const path = th.of?.items.filter((id) => all.has(id)) ?? [];
      const end = 0.4 + path.length * STEP + 3.5;
      const travels = Boolean(th.of) && path.length > 0 && thinking < end;
      const reached = new Set(travels ? path.filter((_, n) => thinking > 0.4 + (n + 1) * STEP) : []);

      // The eye: what the AI wakes, else the chosen one, else everything.
      const aim = travels ? `path ${th.of!.key}` : chosen;
      if (aim !== aimed) { aimed = aim; if (aim) away = false; now.current.onAway(false); }
      if (!away && !held?.moved) {
        const some = travels ? path.flatMap((id) => [all.get(id)!, all.get(all.get(id)!.parent ?? '') ?? all.get(id)!]) : chosen && all.has(chosen) ? [...world.near.get(chosen)!].flatMap((id) => all.get(id) ?? []) : list.filter((c) => c.grown > 0 || c.film);
        Object.assign(goal, frameOf(some, travels || chosen ? 1.2 : 1.1));
      }
      if (!eye.k) Object.assign(eye, goal, { k: goal.k * 1.25 });
      const follow = calm ? 1 - Math.exp(-dt * (held ? 18 : 4)) : 1;
      let left = 0;
      for (const k of ['x', 'y', 'k'] as const) { const d = goal[k] - eye[k]; left += Math.abs(d) * (k === 'k' ? 100 : 1); eye[k] += d * follow; }
      lean.x += (lean.tx - lean.x) * Math.min(1, dt * 4); lean.y += (lean.ty - lean.y) * Math.min(1, dt * 4);

      const free = room();
      const [mx, my] = [free.x + free.w / 2, free.y + free.h / 2];
      const ratio = el.width / w;
      g.setTransform(ratio, 0, 0, ratio, 0, 0);
      g.clearRect(0, 0, w, h);
      // Films stand in front; the farther along a branch, the deeper: leaning the head shifts them apart.
      for (const c of list) {
        const z = c.film ? 0 : -Math.min(4, c.depth) * 0.05;
        const p = phase.get(c.id)!;
        const sway = calm ? (c.film ? 1.4 : 2.4 + Math.min(4, c.depth) * 0.6) : 0;
        const s = spot.get(c.id)!;
        s.k = eye.k * (1 + z);
        s.x = mx + (c.x - eye.x + Math.sin(time / 2300 + p) * sway) * eye.k + lean.x * (z + 0.06) * 150;
        s.y = my + (c.y - eye.y + Math.cos(time / 2900 + p * 1.7) * sway) * eye.k + lean.y * (z + 0.06) * 110;
      }

      const focus = hovered ?? chosen;
      const around = focus ? world.near.get(focus) : undefined;
      const lit = (id: string) => (travels ? reached.has(id) || (world.film.has(id) && path.some((p) => reached.has(p) && world.near.get(id)!.has(p))) : around ? around.has(id) : !kept || kept.has(id) || (world.film.has(id) && [...world.near.get(id)!].some((n) => kept.has(n))));
      const { dark } = colors;

      // The ground of each film takes a little of its colour.
      for (const id of world.film.keys()) {
        const [c, s] = [all.get(id)!, spot.get(id)!];
        const wide = 330 * s.k * ease(c.grown);
        if (wide < 2) continue;
        const pool = g.createRadialGradient(s.x, s.y, 0, s.x, s.y, wide);
        pool.addColorStop(0, tone(tintOf(id), dark, dark ? 0.17 : 0.13)); pool.addColorStop(1, tone(tintOf(id), dark, 0));
        g.globalAlpha = lit(id) ? 1 : 0.4; g.fillStyle = pool; g.fillRect(s.x - wide, s.y - wide, wide * 2, wide * 2);
      }

      for (const { a, b, bond } of branches) {
        const up = ease(b.grown) * Math.min(1, a.grown * 2);
        if (up <= 0) continue;
        const [p, q] = [spot.get(a.id)!, spot.get(b.id)!];
        const [ex, ey] = [p.x + (q.x - p.x) * up, p.y + (q.y - p.y) * up];
        const on = lit(a.id) && lit(b.id) && (!focus || travels || a.id === focus || b.id === focus || world.film.has(focus));
        const bend = (phase.get(b.id)! / 6.28 - 0.5) * 0.42 + (calm ? Math.sin(time / 2600 + phase.get(b.id)!) * 0.03 : 0);
        const [dx, dy] = [ex - p.x, ey - p.y];
        const [cx, cy] = [(p.x + ex) / 2 - dy * bend, (p.y + ey) / 2 + dx * bend];
        g.globalAlpha = on ? (bond.branch ? 0.9 : 0.5) : 0.13;
        if (bond.branch) {
          // Thick where it leaves, thin where it ends, like anything that grows.
          const long = Math.hypot(dx, dy) || 1;
          const [nx, ny] = [-dy / long, dx / long];
          const thick = (a.film ? 4.6 : 2.6) * bond.force * eye.k + 0.5;
          const thin = 0.55 + 0.35 * eye.k;
          const mid = thick * 0.42 + thin * 0.4;
          g.fillStyle = tone(world.film.has(a.id) ? tintOf(a.id) : tintOf(b.id), dark, 1, dark ? -14 : 8);
          g.beginPath(); g.moveTo(p.x + nx * thick, p.y + ny * thick); g.quadraticCurveTo(cx + nx * mid, cy + ny * mid, ex + nx * thin, ey + ny * thin); g.lineTo(ex - nx * thin, ey - ny * thin); g.quadraticCurveTo(cx - nx * mid, cy - ny * mid, p.x - nx * thick, p.y - ny * thick); g.fill();
        } else { g.strokeStyle = colors.soft; g.lineWidth = 0.6 + bond.force * 2 * eye.k; g.beginPath(); g.moveTo(p.x, p.y); g.quadraticCurveTo(cx, cy, ex, ey); g.stroke(); }
        // What is awake sends something along its branches.
        const flows = calm && b.grown === 1 && ((focus && !travels && on) || (travels && (reached.has(a.id) || reached.has(b.id))));
        if (flows) { const v = (time / 1700 + phase.get(b.id)!) % 1; const u = 1 - v; g.globalAlpha = Math.sin(v * Math.PI); g.fillStyle = colors.ink; g.beginPath(); g.arc(u * u * p.x + 2 * u * v * cx + v * v * ex, u * u * p.y + 2 * u * v * cy + v * v * ey, Math.max(1.5, 2.1 * eye.k), 0, 7); g.fill(); }
      }

      // The threads of a thought, from its words to each thing it reaches.
      if (travels) {
        const fade = 1 - ease((thinking - end + 0.8) / 0.8);
        const [ox, oy] = [mx, free.y + free.h + 6];
        g.lineWidth = 1.6; g.strokeStyle = colors.ink; g.lineCap = 'round';
        for (const [n, id] of path.entries()) {
          const s = spot.get(id)!;
          const part = calm ? ease((thinking - 0.4 - n * STEP) / STEP) : 1;
          if (part <= 0) break;
          const [cx, cy] = [ox + (s.x - ox) * 0.18, oy + (s.y - oy) * 0.72];
          g.globalAlpha = 0.6 * fade; g.beginPath(); g.moveTo(ox, oy);
          let tip = { x: ox, y: oy };
          for (let v = 0.04; v <= part + 0.001; v += 0.04) { const u = 1 - v; tip = { x: u * u * ox + 2 * u * v * cx + v * v * s.x, y: u * u * oy + 2 * u * v * cy + v * v * s.y }; g.lineTo(tip.x, tip.y); }
          g.stroke();
          if (part < 1) { g.globalAlpha = 1; g.fillStyle = colors.ink; g.beginPath(); g.arc(tip.x, tip.y, 4, 0, 7); g.fill(); }
        }
      }

      for (const c of layered) {
        const s = spot.get(c.id)!;
        const grown = ease(c.grown);
        if (grown <= 0) continue;
        const on = lit(c.id);
        const over = c.id === hovered ? 1.07 : 1;
        if (c.film) {
          const [tw, th2] = [TILE.w * s.k * grown * over, TILE.h * s.k * grown * over];
          const [x, y, r] = [s.x - tw / 2, s.y - th2 / 2, 9 * s.k];
          const poster = posters.current.get(c.id);
          g.globalAlpha = on ? 1 : 0.35;
          g.save(); g.shadowColor = dark ? 'rgb(0 0 0 / 65%)' : 'rgb(10 10 11 / 28%)'; g.shadowBlur = 26 * s.k * ratio; g.shadowOffsetY = 10 * s.k * ratio; g.fillStyle = colors.surface; g.beginPath(); g.roundRect(x, y, tw, th2, r); g.fill(); g.restore();
          if (poster?.image) { const { naturalWidth: iw, naturalHeight: ih } = poster.image; const fit = Math.max(tw / iw, th2 / ih); g.save(); g.beginPath(); g.roundRect(x, y, tw, th2, r); g.clip(); g.drawImage(poster.image, s.x - (iw * fit) / 2, s.y - (ih * fit) / 2, iw * fit, ih * fit); g.restore(); }
          else {
            // No picture yet: its title is its picture.
            g.fillStyle = tone(tintOf(c.id), dark, 0.16); g.beginPath(); g.roundRect(x, y, tw, th2, r); g.fill();
            const px = 17 * s.k * grown;
            g.fillStyle = colors.ink; g.font = `650 ${px}px "Bricolage Grotesque Variable", ${FONT}`; g.textAlign = 'center';
            const lines: string[] = [];
            for (const word of world.film.get(c.id)!.title.split(/\s+/)) { const longer = lines.length ? `${lines.at(-1)} ${word}` : word; if (lines.length && g.measureText(longer).width < tw - 20 * s.k) lines[lines.length - 1] = longer; else lines.push(word); }
            const some = lines.length > 3 ? [...lines.slice(0, 2), `${lines[2]}…`] : lines;
            some.forEach((l, i) => g.fillText(l, s.x, s.y + (i - (some.length - 1) / 2) * px * 1.12 + px * 0.34, tw - 12 * s.k));
          }
          if (c.id === chosen) { g.strokeStyle = colors.ink; g.lineWidth = 2.5; g.beginPath(); g.roundRect(x - 4, y - 4, tw + 8, th2 + 8, r + 4); g.stroke(); }
          continue;
        }
        const card = world.card.get(c.id)!;
        const place = path.indexOf(c.id);
        const flare = travels && reached.has(c.id) ? Math.max(0, 1 - (thinking - 0.4 - (place + 1) * STEP) / 1.1) : 0;
        const r = c.r * s.k * grown * over * (1 + flare * 0.35);
        g.globalAlpha = (on ? 1 : 0.2) * (card.state === 'archive' ? 0.4 : 1);
        if (flare > 0) { g.save(); g.globalAlpha = flare; g.strokeStyle = colors.ink; g.lineWidth = 2; g.beginPath(); g.arc(s.x, s.y, r + (1 - flare) * 34, 0, 7); g.stroke(); g.restore(); }
        // Full: learnt here. Hollow: lent by the library of the program.
        const mine = tone(tintOf(c.id), dark, 1, dark ? 4 : 0);
        g.beginPath(); g.arc(s.x, s.y, r, 0, 7); g.fillStyle = card.given ? colors.page : mine; g.fill();
        if (card.given) { g.strokeStyle = mine; g.lineWidth = Math.max(1.2, 1.7 * s.k); g.stroke(); }
        if ((!card.given && card.state !== 'candidat') || c.id === chosen) { g.strokeStyle = c.id === chosen ? colors.ink : mine; g.lineWidth = 1.5; g.beginPath(); g.arc(s.x, s.y, r + 3.5, 0, 7); g.stroke(); }
        const sign = signs.get(`${card.kind} ${card.given ? 'ink' : 'page'}`);
        if (sign && r > 7.5) { const d = r * 1.08; g.drawImage(sign, s.x - d / 2, s.y - d / 2, d, d); }
      }

      // Names: the films first, then the liveliest, never one over another.
      const taken: [number, number, number, number][] = named.filter((c) => c.film).map((c) => { const s = spot.get(c.id)!; return [s.x - (TILE.w / 2) * s.k, s.y - (TILE.h / 2) * s.k, s.x + (TILE.w / 2) * s.k, s.y + (TILE.h / 2) * s.k]; });
      g.textAlign = 'center'; g.lineJoin = 'round';
      for (const c of [...named].sort((p, q) => Number(q.id === focus) - Number(p.id === focus) || Number(q.film) - Number(p.film) || Number(lit(q.id)) - Number(lit(p.id)))) {
        const s = spot.get(c.id)!;
        const on = lit(c.id);
        if (c.grown < 0.6 || (!on && !c.film) || (c.film && !posters.current.get(c.id)?.image)) continue;
        const px = c.film ? Math.max(12.5, Math.min(19, 15 * s.k)) : Math.max(11.5, Math.min(14, 12 * s.k));
        g.font = `${c.film ? 700 : 550} ${px}px ${FONT}`;
        const name = cut(c.film ? world.film.get(c.id)!.title : world.card.get(c.id)!.name, c.id === focus ? 40 : c.film && s.k > 0.75 ? 40 : 24);
        const half = g.measureText(name).width / 2 + 4;
        const y = c.film ? s.y + (TILE.h / 2) * s.k + px + 7 : s.y + c.r * s.k + px + 4;
        const box: [number, number, number, number] = [s.x - half, y - px, s.x + half, y + 4];
        if (c.id !== focus && taken.some((b) => b[0] < box[2] && box[0] < b[2] && b[1] < box[3] && box[1] < b[3])) continue;
        taken.push(box);
        g.globalAlpha = (c.grown - 0.6) * 2.5 * (on ? 1 : 0.4); g.lineWidth = 4; g.strokeStyle = colors.page; g.strokeText(name, s.x, y); g.fillStyle = c.film || c.id === focus ? colors.ink : colors.soft; g.fillText(name, s.x, y);
      }
      g.globalAlpha = 1;
      if (visible && (calm || held || growing || travels || heat > 0.004 || left > 0.05)) ask();
    };
    const ask = () => { frame ||= requestAnimationFrame(draw); };
    wake.current = () => { touched = performance.now(); ask(); };
    gather.current = () => { away = false; now.current.onAway(false); wake.current(); };

    const measure = () => {
      w = el.clientWidth; h = el.clientHeight;
      // The page has its size, or took another one: the whole takes its proportions.
      const r = room();
      const by = Math.sqrt(shapeOf(r.w, r.h) / spread);
      if (Math.abs(by - 1) > 0.05) { for (const c of list) { c.x *= by; c.y /= by; } heat = 1; }
      shape.current = spread = shapeOf(r.w, r.h);
      const ratio = Math.min(1.75, devicePixelRatio); el.width = Math.round(w * ratio); el.height = Math.round(h * ratio); last = 0; ask();
    };
    const size = new ResizeObserver(measure);
    size.observe(el);
    const shown = new IntersectionObserver(([e]) => { visible = e.isIntersecting; if (visible) ask(); });
    shown.observe(el);
    let gone = false;
    const paint = () => { for (const kind of new Set(cards.map((c) => c.kind))) for (const [name, color] of [['ink', colors.ink], ['page', colors.page]]) signOf(kind, color).then((s) => { if (!gone) { signs.set(`${kind} ${name}`, s); ask(); } }, () => {}); };
    paint();
    const theme = new MutationObserver(() => { dress(); paint(); wake.current(); });
    theme.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-motion'] });
    for (const f of films) if (!posters.current.has(filmKey(f.id))) posterOf(f).then((p) => { posters.current.set(filmKey(f.id), p); if (!gone) ask(); }, () => {});

    const spotOf = (e: { clientX: number; clientY: number }) => { const r = el.getBoundingClientRect(); return { x: e.clientX - r.x, y: e.clientY - r.y }; };
    const under = (at: { x: number; y: number }) => [...layered].reverse().filter((c) => c.grown > 0.5).find((c) => { const s = spot.get(c.id)!; return c.film ? Math.abs(at.x - s.x) < (TILE.w / 2) * s.k && Math.abs(at.y - s.y) < (TILE.h / 2) * s.k : Math.hypot(at.x - s.x, at.y - s.y) < Math.max(14, c.r * s.k + 5); });
    const leave = () => { if (!away) { away = true; Object.assign(goal, eye); now.current.onAway(true); } };
    const zoom = (by: number, at: { x: number; y: number }) => {
      leave();
      const k = Math.min(3, Math.max(0.25, goal.k * by));
      const free = room();
      const [dx, dy] = [at.x - free.x - free.w / 2, at.y - free.y - free.h / 2];
      goal.x += dx / goal.k - dx / k; goal.y += dy / goal.k - dy / k; goal.k = k;
      wake.current();
    };
    const down = (e: PointerEvent) => {
      const at = spotOf(e);
      pointers.set(e.pointerId, at); el.setPointerCapture(e.pointerId);
      if (pointers.size === 1) held = { cell: under(at), moved: false, ...at }; else if (held) { if (held.cell) held.cell.held = false; held = { moved: true, ...at }; }
      wake.current();
    };
    const move = (e: PointerEvent) => {
      const at = spotOf(e);
      lean.tx = (at.x / w - 0.5) * 2; lean.ty = (at.y / h - 0.5) * 2;
      const was = pointers.get(e.pointerId);
      if (!held || !was) { const id = under(at)?.id; if (id !== hovered) { hovered = id; el.style.cursor = id ? 'pointer' : ''; } wake.current(); return; }
      if (pointers.size > 1) {
        const other = [...pointers].find(([id]) => id !== e.pointerId)![1];
        const [before, after] = [Math.hypot(was.x - other.x, was.y - other.y), Math.hypot(at.x - other.x, at.y - other.y)];
        pointers.set(e.pointerId, at);
        zoom(after / Math.max(1, before), { x: (at.x + other.x) / 2, y: (at.y + other.y) / 2 });
        return;
      }
      if (!held.moved && Math.hypot(at.x - held.x, at.y - held.y) < 5) return;
      held.moved = true; leave();
      const [dx, dy] = [(at.x - was.x) / eye.k, (at.y - was.y) / eye.k];
      pointers.set(e.pointerId, at);
      if (held.cell) { held.cell.held = true; held.cell.x += dx; held.cell.y += dy; } else { goal.x -= dx; goal.y -= dy; }
      wake.current();
    };
    const up = (e: PointerEvent) => {
      pointers.delete(e.pointerId);
      if (pointers.size) return;
      const was = held; held = undefined;
      if (was?.cell) was.cell.held = false;
      if (was && !was.moved && e.type === 'pointerup') now.current.onChoose(was.cell?.id);
      wake.current();
    };
    const out = () => { hovered = undefined; lean.tx = lean.ty = 0; wake.current(); };
    const wheel = (e: WheelEvent) => { e.preventDefault(); zoom(Math.exp(-e.deltaY * 0.0012), spotOf(e)); };
    const key = (e: KeyboardEvent) => {
      const go = { ArrowLeft: [-80, 0], ArrowRight: [80, 0], ArrowUp: [0, -80], ArrowDown: [0, 80] }[e.key];
      if (go) { e.preventDefault(); leave(); goal.x += go[0] / goal.k; goal.y += go[1] / goal.k; wake.current(); } else if (e.key === '+' || e.key === '-') zoom(e.key === '+' ? 1.25 : 0.8, { x: w / 2, y: h / 2 }); else if (e.key === '0') gather.current();
    };
    el.addEventListener('pointerdown', down); el.addEventListener('pointermove', move); el.addEventListener('pointerup', up); el.addEventListener('pointercancel', up); el.addEventListener('pointerleave', out); el.addEventListener('wheel', wheel, { passive: false }); el.addEventListener('keydown', key);
    return () => { gone = true; cancelAnimationFrame(frame); size.disconnect(); shown.disconnect(); theme.disconnect(); el.removeEventListener('pointerdown', down); el.removeEventListener('pointermove', move); el.removeEventListener('pointerup', up); el.removeEventListener('pointercancel', up); el.removeEventListener('pointerleave', out); el.removeEventListener('wheel', wheel); el.removeEventListener('keydown', key); };
  }, [world, films, cards]);

  return (
    <>
      <canvas ref={glass} tabIndex={0} role="img" aria-label={t.atelier.network} style={{ maskImage: 'linear-gradient(transparent 24px, #000 124px, #000 calc(100% - 96px), transparent calc(100% - 28px))' }} className="absolute inset-0 size-full cursor-grab touch-none -outline-offset-4 select-none active:cursor-grabbing" />
      {/* The same things for whoever goes by keyboard or by ear. */}
      <ul className="sr-only">
        {films.map((f) => <li key={f.id}><button type="button" aria-pressed={filmKey(f.id) === chosen} onClick={() => onChoose(filmKey(f.id))}>{f.title}</button></li>)}
        {cards.map((c) => <li key={c.id}><button type="button" aria-pressed={c.id === chosen} onClick={() => onChoose(c.id)}>{`${c.name}, ${t.atelier.kind[c.kind]}, ${t.atelier.state[c.state]}`}</button></li>)}
      </ul>
    </>
  );
}
