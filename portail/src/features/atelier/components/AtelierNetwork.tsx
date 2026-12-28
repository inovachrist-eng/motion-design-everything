import { useEffect, useLayoutEffect, useMemo, useRef } from 'react';
import { moves } from '@hooks/useMotion';
import { placeInSpace, project, type Camera, type Seen, type Star } from '@hooks/network-space';
import { t } from '@locales/index';
import type { AtelierCard } from '@services/api/types/AtelierCard';
import { colorOf, kinds } from '../data/kinds';
import { paint, type Sprites } from '../data/sprites';

/** A path the AI follows: its words, then the items it reached, the closest first. */
export interface Thought { key: string; words: string; items: string[] }
interface Props {
  cards: AtelierCard[];
  /** Those a search or a filter keeps; all when absent. */
  kept?: Set<string>;
  chosen?: string;
  thought?: Thought;
  onChoose: (id?: string) => void;
  /** Width covered by the panel, on the right. */
  covered: number;
}

const STEP = 0.55; // seconds between two items of a thought
const REST = 34; // milliseconds between two pictures: 30 a second is enough
const named = (name: string) => (name.length > 26 ? `${name.slice(0, 25).trim()}…` : name);
const ease = (x: number) => { const c = Math.min(1, Math.max(0, x)); return c * c * (3 - 2 * c); };

/**
 * The memory as a sky one turns around. Balls are painted once, then laid down from the farthest to the nearest:
 * far ones are out of focus and fade, near ones hide them. A full ball has proved itself, a dark one is on trial.
 * When the AI looks for something, light leaves its words and goes from one item to the next.
 */
export function AtelierNetwork({ cards, kept, chosen, thought, onChoose, covered }: Props) {
  const glass = useRef<HTMLCanvasElement>(null);
  const world = useMemo(() => {
    const here = new Map(cards.map((c) => [c.id, c]));
    const ties = cards.flatMap((c) => c.links.filter((l) => here.has(l)).map((to) => ({ from: c.id, to, strong: c.needs.includes(to) })));
    const near = new Map(cards.map((c) => [c.id, new Set([c.id, ...c.links, ...c.linked_by])]));
    const stars = placeInSpace(cards.map((c) => ({ id: c.id, side: kinds.findIndex((k) => k.kind === c.kind) / kinds.length, r: Math.min(30, 13 + Math.sqrt(near.get(c.id)!.size) * 3 + Math.sqrt(c.uses) * 2.2) })), ties);
    const at = new Map(stars.map((s) => [s.id, s]));
    const wide = Math.max(200, ...stars.map((s) => Math.hypot(s.x, s.y, s.z)));
    return { here, ties, near, stars, at, wide };
  }, [cards]);

  // What the drawing reads at each picture, without waking React.
  const now = useRef({ kept, chosen, covered, onChoose });
  useLayoutEffect(() => { now.current = { kept, chosen, covered, onChoose }; });
  const wake = useRef<() => void>(() => {});
  const think = useRef<{ of?: Thought; from: number }>({ from: 0 });
  useEffect(() => { think.current = { of: thought, from: performance.now() }; wake.current(); }, [thought]);
  useEffect(() => { wake.current(); }, [kept, chosen, covered]);

  useEffect(() => {
    const el = glass.current!;
    const g = el.getContext('2d')!;
    const { stars, at, ties, near, here, wide } = world;
    const home = (): Camera => ({ yaw: 0.5, pitch: 0.28, far: wide * 2.1, x: 0, y: 0, z: 0 });
    const eye = home();
    const goal = home();
    const sprites = new Map<string, Sprites>();
    const dust = Array.from({ length: 90 }, (_, i) => { const a = i * 2.39996; const h = 1 - (2 * (i + 0.5)) / 90; const s = Math.sqrt(1 - h * h) * wide * 1.9; return { x: Math.cos(a) * s, y: h * wide * 1.5, z: Math.sin(a) * s }; });
    const seen = new Map<string, Seen>(stars.map((s) => [s.id, { x: 0, y: 0, k: 0, depth: 0 }]));
    const spare: Seen = { x: 0, y: 0, k: 0, depth: 0 };
    let [w, h, frame, last, touched, visible] = [1, 1, 0, 0, performance.now(), true];
    let hovered: string | undefined;
    let aimed: string | undefined;
    let held: { x: number; y: number; moved: boolean; id?: string } | undefined;
    let [spinX, spinY] = [0, 0];

    const styles = getComputedStyle(document.documentElement);
    const dark = () => document.documentElement.dataset.theme === 'dark';

    const draw = (time: number) => {
      frame = 0;
      if (time - last < REST) { ask(); return; }
      const dt = Math.min(0.1, (time - last) / 1000);
      last = time;
      const { kept, chosen } = now.current;
      const th = think.current;
      const thinking = th.of ? (time - th.from) / 1000 : 0;
      const path = th.of?.items.filter((id) => at.has(id)) ?? [];
      const reached = Math.min(path.length, Math.floor((thinking - 0.5) / STEP) + 1);
      const travels = Boolean(th.of) && thinking < 0.5 + path.length * STEP + 1.2;

      // The eye goes where something happens: the item reached, or the chosen one.
      const aim = travels && reached > 0 ? path[reached - 1] : chosen;
      if (aim !== aimed) {
        aimed = aim;
        const s: Star | undefined = aim ? at.get(aim) : undefined;
        if (s) Object.assign(goal, { x: s.x * 0.85, y: s.y * 0.85, z: s.z * 0.85, far: travels ? wide * 1.55 : Math.max(330, wide * 0.95) });
        else Object.assign(goal, { x: 0, y: 0, z: 0, far: wide * 2.1 });
      }
      const calm = moves();
      const follow = calm ? 1 - Math.exp(-dt * 3.4) : 1;
      if (!held) { goal.yaw += spinX; goal.pitch += spinY; spinX *= 0.92; spinY *= 0.92; }
      const idle = calm && !held && !chosen && time - touched < 60_000;
      if (idle) goal.yaw += dt * 0.045;
      goal.pitch = Math.min(1.2, Math.max(-1.2, goal.pitch));
      let left = Math.abs(spinX) + Math.abs(spinY);
      for (const k of ['yaw', 'pitch', 'far', 'x', 'y', 'z'] as const) { const d = goal[k] - eye[k]; left += Math.abs(d) * (k === 'yaw' || k === 'pitch' ? 1 : 0.004); eye[k] += d * follow; }

      const night = dark();
      const ink = styles.getPropertyValue('--ink').trim();
      const page = styles.getPropertyValue('--page').trim();
      // Drawn for the part left free by the panel.
      const room = Math.max(320, w - now.current.covered);
      const ratio = el.width / w;
      g.setTransform(ratio, 0, 0, ratio, 0, 0);
      g.clearRect(0, 0, w, h);
      for (const d of dust) { project(d, eye, room, h, spare); if (!spare.k) continue; g.globalAlpha = Math.min(0.5, spare.k * 0.32); g.fillStyle = ink; g.beginPath(); g.arc(spare.x, spare.y, Math.max(0.6, spare.k * 1.5), 0, 7); g.fill(); }
      for (const s of stars) project(s, eye, room, h, seen.get(s.id)!);

      const focus = hovered ?? chosen;
      const onPath = new Set(path.slice(0, Math.max(0, reached)));
      const lit = (id: string) => (travels ? onPath.has(id) : focus ? near.get(focus)?.has(id) : !kept || kept.has(id));
      const fog = (depth: number) => Math.min(1, Math.max(0.12, 1.5 - (depth - eye.far * 0.6) / (eye.far * 0.9)));

      g.lineCap = 'round';
      for (const [i, tie] of ties.entries()) {
        const [a, b] = [seen.get(tie.from)!, seen.get(tie.to)!];
        if (!a.k || !b.k) continue;
        const on = travels ? onPath.has(tie.from) && onPath.has(tie.to) : focus ? tie.from === focus || tie.to === focus : lit(tie.from) && lit(tie.to);
        const bend = i % 2 ? 0.14 : -0.14;
        const [mx, my] = [(a.x + b.x) / 2 - (b.y - a.y) * bend, (a.y + b.y) / 2 + (b.x - a.x) * bend];
        g.globalAlpha = fog((a.depth + b.depth) / 2) * (on ? (focus ? 0.95 : 0.42) : 0.09);
        g.strokeStyle = focus && on ? colorOf[here.get(focus)!.kind] : ink;
        g.lineWidth = Math.max(0.5, ((a.k + b.k) / 2) * (tie.strong ? 2 : 1.15));
        g.beginPath(); g.moveTo(a.x, a.y); g.quadraticCurveTo(mx, my, b.x, b.y); g.stroke();
        if (focus && on && calm) { const p = ((time / 1500 + i * 0.37) % 1); const q = tie.from === focus ? p : 1 - p; const u = 1 - q; g.fillStyle = night ? '#fff' : ink; g.beginPath(); g.arc(u * u * a.x + 2 * u * q * mx + q * q * b.x, u * u * a.y + 2 * u * q * my + q * q * b.y, Math.max(1.6, a.k * 2.6), 0, 7); g.fill(); }
      }

      // The path of a thought, from its words to each item in turn.
      if (th.of && path.length && (travels || !focus)) {
        const fade = travels ? 1 : Math.max(0, 1 - (thinking - (0.5 + path.length * STEP + 1.2)) / 14);
        let from = { x: 0, y: 34 };
        from.x = room / 2;
        for (const [n, id] of path.entries()) {
          const to = seen.get(id)!;
          const part = calm ? ease((thinking - 0.5 - (n - 1) * STEP) / STEP) : 1;
          if (part <= 0 || !to.k) break;
          const [cx, cy] = [(from.x + to.x) / 2 + (to.y - from.y) * 0.18, (from.y + to.y) / 2 - (to.x - from.x) * 0.18];
          g.strokeStyle = colorOf[here.get(id)!.kind]; g.lineWidth = 2.6; g.globalAlpha = 0.9 * fade;
          g.beginPath(); g.moveTo(from.x, from.y);
          let end = { x: from.x, y: from.y };
          for (let q = 0.05; q <= part + 0.001; q += 0.05) { const u = 1 - q; end = { x: u * u * from.x + 2 * u * q * cx + q * q * to.x, y: u * u * from.y + 2 * u * q * cy + q * q * to.y }; g.lineTo(end.x, end.y); }
          g.stroke();
          if (part < 1) { g.fillStyle = '#fff'; g.globalAlpha = 1; g.beginPath(); g.arc(end.x, end.y, 5, 0, 7); g.fill(); }
          from = { x: to.x, y: to.y };
        }
        if (fade > 0 && fade < 1) left += 1;
      }

      const order = [...stars].sort((a, b) => seen.get(b.id)!.depth - seen.get(a.id)!.depth);
      for (const s of order) {
        const p = seen.get(s.id)!;
        if (!p.k) continue;
        const c = here.get(s.id)!;
        const sprite = sprites.get(`${c.kind} ${c.state === 'valide'}`);
        const on = lit(s.id);
        const place = path.indexOf(s.id);
        const flare = travels && place >= 0 && place < reached ? Math.max(0.35, 1 - (thinking - 0.5 - place * STEP) * 0.7) : 0;
        const size = s.r * p.k * 2.5 * (s.id === hovered ? 1.14 : 1) * (1 + flare * 0.22);
        const alpha = fog(p.depth) * (on ? 1 : 0.16) * (c.state === 'archive' ? 0.45 : 1);
        if (sprite && (flare || s.id === focus)) { g.globalAlpha = Math.max(flare, 0.55) * alpha; g.drawImage(sprite.glow, p.x - size * 1.3, p.y - size * 1.3, size * 2.6, size * 2.6); }
        g.globalAlpha = alpha;
        if (sprite) g.drawImage(p.depth > eye.far * 1.22 ? sprite.soft : sprite.sharp, p.x - size / 2, p.y - size / 2, size, size);
        else { g.fillStyle = colorOf[c.kind]; g.beginPath(); g.arc(p.x, p.y, size * 0.4, 0, 7); g.fill(); }
        if (c.life > 0.1 && on) { g.lineWidth = Math.max(1, p.k * 2); g.strokeStyle = colorOf[c.kind]; g.beginPath(); g.arc(p.x, p.y, size * 0.47, -Math.PI / 2, -Math.PI / 2 + c.life * Math.PI * 2); g.stroke(); }
      }

      // Names, the nearest first, never one over another.
      const taken: [number, number, number, number][] = [];
      g.textAlign = 'center'; g.lineJoin = 'round';
      for (const s of [...order].reverse().sort((a, b) => Number(b.id === focus) - Number(a.id === focus) || Number(lit(b.id)) - Number(lit(a.id)))) {
        const p = seen.get(s.id)!;
        if (!lit(s.id) || p.k < 0.45 || (!focus && !kept && !travels && fog(p.depth) < 0.72)) continue;
        const px = Math.round(Math.min(17, Math.max(11, 13.5 * p.k)));
        g.font = `600 ${px}px "Plus Jakarta Sans Variable", sans-serif`;
        const name = named(here.get(s.id)!.name);
        const half = g.measureText(name).width / 2 + 5;
        const y = p.y + s.r * p.k * 1.25 + px + 2;
        const box: [number, number, number, number] = [p.x - half, y - px, p.x + half, y + 4];
        if (taken.some((b) => b[0] < box[2] && box[0] < b[2] && b[1] < box[3] && box[1] < b[3])) continue;
        taken.push(box);
        g.globalAlpha = fog(p.depth); g.lineWidth = 4; g.strokeStyle = page; g.strokeText(name, p.x, y); g.fillStyle = ink; g.fillText(name, p.x, y);
      }
      g.globalAlpha = 1;
      if (visible && (held || idle || travels || left > 0.002 || (focus && calm))) ask();
    };
    const ask = () => { frame ||= requestAnimationFrame(draw); };
    wake.current = () => { touched = performance.now(); ask(); };

    const measure = () => { w = el.clientWidth; h = el.clientHeight; const ratio = Math.min(1.75, devicePixelRatio); el.width = Math.round(w * ratio); el.height = Math.round(h * ratio); last = 0; ask(); };
    const size = new ResizeObserver(measure);
    size.observe(el);
    const shown = new IntersectionObserver(([e]) => { visible = e.isIntersecting; if (visible) ask(); });
    shown.observe(el);
    const theme = new MutationObserver(() => wake.current());
    theme.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-motion'] });
    let gone = false;
    for (const { kind } of kinds) for (const proven of [true, false]) if (cards.some((c) => c.kind === kind && (c.state === 'valide') === proven)) paint(kind, proven).then((s) => { if (!gone) { sprites.set(`${kind} ${proven}`, s); ask(); } }, () => {});

    /** The nearest ball under the pointer. */
    const under = (e: PointerEvent) => {
      const r = el.getBoundingClientRect();
      const [x, y] = [e.clientX - r.x, e.clientY - r.y];
      return stars.filter((s) => { const p = seen.get(s.id)!; return p.k > 0 && Math.hypot(p.x - x, p.y - y) < Math.max(12, s.r * p.k * 1.15); }).sort((a, b) => seen.get(a.id)!.depth - seen.get(b.id)!.depth)[0]?.id;
    };
    const down = (e: PointerEvent) => { held = { x: e.clientX, y: e.clientY, moved: false, id: under(e) }; spinX = spinY = 0; el.setPointerCapture(e.pointerId); wake.current(); };
    const move = (e: PointerEvent) => {
      if (!held) { const id = under(e); if (id !== hovered) { hovered = id; el.style.cursor = id ? 'pointer' : ''; wake.current(); } return; }
      const [dx, dy] = [e.clientX - held.x, e.clientY - held.y];
      if (!held.moved && Math.hypot(dx, dy) < 4) return;
      held.moved = true; held.x = e.clientX; held.y = e.clientY;
      spinX = -dx * 0.0045; spinY = dy * 0.0035; goal.yaw += spinX; goal.pitch += spinY;
      wake.current();
    };
    const up = () => { const was = held; held = undefined; if (was && !was.moved) now.current.onChoose(was.id); wake.current(); };
    const out = () => { hovered = undefined; wake.current(); };
    const wheel = (e: WheelEvent) => { e.preventDefault(); goal.far = Math.min(wide * 4, Math.max(220, goal.far * Math.exp(e.deltaY * 0.0011))); wake.current(); };
    const key = (e: KeyboardEvent) => {
      const turn = { ArrowLeft: [-0.25, 0], ArrowRight: [0.25, 0], ArrowUp: [0, -0.18], ArrowDown: [0, 0.18] }[e.key];
      if (turn) { e.preventDefault(); goal.yaw += turn[0]; goal.pitch += turn[1]; } else if (e.key === '+' || e.key === '-') goal.far = Math.min(wide * 4, Math.max(220, goal.far * (e.key === '+' ? 0.8 : 1.25))); else return;
      wake.current();
    };
    el.addEventListener('pointerdown', down); el.addEventListener('pointermove', move); el.addEventListener('pointerup', up); el.addEventListener('pointercancel', up); el.addEventListener('pointerleave', out); el.addEventListener('wheel', wheel, { passive: false }); el.addEventListener('keydown', key);
    return () => { gone = true; cancelAnimationFrame(frame); size.disconnect(); shown.disconnect(); theme.disconnect(); el.removeEventListener('pointerdown', down); el.removeEventListener('pointermove', move); el.removeEventListener('pointerup', up); el.removeEventListener('pointercancel', up); el.removeEventListener('pointerleave', out); el.removeEventListener('wheel', wheel); el.removeEventListener('keydown', key); };
  }, [world, cards]);

  return (
    <>
      <canvas ref={glass} tabIndex={0} role="img" aria-label={t.atelier.network} className="absolute inset-0 size-full cursor-grab touch-none select-none active:cursor-grabbing" />
      {/* The same items for whoever goes by keyboard or by ear. */}
      <ul className="sr-only">{cards.map((c) => <li key={c.id}><button type="button" aria-pressed={c.id === chosen} onClick={() => onChoose(c.id)}>{`${c.name}, ${t.atelier.kind[c.kind]}, ${t.atelier.state[c.state]}`}</button></li>)}</ul>
    </>
  );
}
