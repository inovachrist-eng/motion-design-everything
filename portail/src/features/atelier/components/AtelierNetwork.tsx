import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { Network } from '@hooks/network-layout';
import { t } from '@locales/fr';
import type { AtelierCard } from '@services/api/types/AtelierCard';
import { iconOf, kinds } from '../data/kinds';

const curve = (a: { x: number; y: number }, b: { x: number; y: number }, bend: number) =>
  `M${a.x} ${a.y}Q${(a.x + b.x) / 2 - (b.y - a.y) * bend} ${(a.y + b.y) / 2 + (b.x - a.x) * bend} ${b.x} ${b.y}`;

const named = (name: string) => (name.length > 24 ? `${name.slice(0, 23).trim()}…` : name);

interface Props {
  cards: AtelierCard[];
  /** Those a search or a filter keeps; all when absent. */
  kept?: Set<string>;
  chosen?: string;
  onChoose: (id?: string) => void;
  /** Width covered by the panel, on the right. */
  covered: number;
}

/**
 * The memory as a living network. A full disc has proved itself in a film, an outline is on trial, dashes are forgotten.
 * The arc around it is its life. Light travels only along what is looked at: at rest, nothing asks the computer to draw.
 */
export function AtelierNetwork({ cards, kept, chosen, onChoose, covered }: Props) {
  const box = useRef<SVGSVGElement>(null);
  const nodes = useRef(new Map<string, SVGGElement>());
  const paths = useRef<(SVGGElement | null)[]>([]);
  const [size, setSize] = useState({ w: 900, h: 600 });
  const [hovered, setHovered] = useState<string>();
  const [seen, setSeen] = useState<{ x: number; y: number; k: number; of: object }>();
  const [moving, setMoving] = useState(false);
  const held = useRef<{ id?: string; x: number; y: number; moved: boolean } | undefined>(undefined);
  const frame = useRef(0);

  const { net, ties, near } = useMemo(() => {
    const here = new Set(cards.map((c) => c.id));
    const ties = cards.flatMap((c) => c.links.filter((l) => here.has(l)).map((to) => ({ from: c.id, to, strong: c.needs.includes(to) })));
    const near = new Map(cards.map((c) => [c.id, new Set([c.id, ...c.links, ...c.linked_by])]));
    const side = (c: AtelierCard) => kinds.findIndex((k) => k.kind === c.kind) / kinds.length;
    return { net: new Network(cards.map((c) => ({ id: c.id, side: side(c), r: Math.min(34, 15 + Math.sqrt(near.get(c.id)!.size - 1) * 4 + Math.sqrt(c.uses) * 2), w: named(c.name).length * 3.9 })), ties), ties, near };
  }, [cards]);

  useLayoutEffect(() => {
    const el = box.current!;
    const measure = () => setSize({ w: el.clientWidth, h: el.clientHeight });
    const watch = new ResizeObserver(measure);
    measure();
    watch.observe(el);
    return () => watch.disconnect();
  }, []);
  useEffect(() => () => cancelAnimationFrame(frame.current), [net]);

  // Everything in sight, or the chosen one in the middle of what the panel leaves.
  const free = Math.max(260, size.w - covered);
  const fit = useMemo(() => {
    const b = net.bounds();
    const k = Math.min(1.25, free / b.w, size.h / b.h);
    // No jump when all of it stays readable.
    const s = chosen && k < 0.75 ? net.spot(chosen) : undefined;
    const zoom = s ? 1 : k;
    const [cx, cy] = s ? [s.x, s.y] : [b.x + b.w / 2, b.y + b.h / 2];
    return { x: free / 2 - cx * zoom, y: size.h / 2 - cy * zoom, k: zoom };
  }, [net, free, size.h, chosen]);
  // Moved by hand, until something else is chosen.
  const view = seen?.of === fit ? seen : undefined;
  const setView = (v: { x: number; y: number; k: number }) => setSeen({ ...v, of: fit });
  const at = view ?? fit;

  const place = () => {
    for (const s of net.spots) nodes.current.get(s.id)?.setAttribute('transform', `translate(${s.x} ${s.y})`);
    ties.forEach((tie, i) => { for (const p of paths.current[i]?.children ?? []) p.setAttribute('d', curve(net.spot(tie.from)!, net.spot(tie.to)!, i % 2 ? 0.12 : -0.12)); });
  };
  /** The neighbours follow what is dragged, then all come to rest. */
  const settle = () => {
    cancelAnimationFrame(frame.current);
    let heat = 0.7;
    const turn = () => {
      heat = held.current?.id ? 0.7 : heat * 0.94;
      net.step(heat, held.current?.id);
      place();
      if (heat > 0.02) frame.current = requestAnimationFrame(turn);
    };
    frame.current = requestAnimationFrame(turn);
  };
  const zoom = (factor: number, x = free / 2, y = size.h / 2) => {
    const k = Math.min(3, Math.max(0.2, at.k * factor));
    setView({ k, x: x - ((x - at.x) / at.k) * k, y: y - ((y - at.y) / at.k) * k });
  };
  // React listens to the wheel without the right to stop the page from scrolling.
  const wheel = useRef(zoom);
  useEffect(() => { wheel.current = zoom; });
  useEffect(() => {
    const el = box.current!;
    const turn = (e: WheelEvent) => { if (!e.ctrlKey && !e.metaKey) return; e.preventDefault(); const r = el.getBoundingClientRect(); wheel.current(Math.exp(-e.deltaY * 0.0022), e.clientX - r.left, e.clientY - r.top); };
    el.addEventListener('wheel', turn, { passive: false });
    return () => el.removeEventListener('wheel', turn);
  }, []);

  const focus = hovered ?? chosen;
  const lit = (id: string) => (focus ? near.get(focus)?.has(id) : !kept || kept.has(id));
  const many = cards.length > 28;

  return (
    <svg
      ref={box} role="group" aria-label={t.atelier.network}
      className={`absolute inset-0 size-full touch-none select-none ${moving ? 'cursor-grabbing' : 'cursor-grab'}`}
      onPointerDown={(e) => { held.current = { x: e.clientX, y: e.clientY, moved: false }; e.currentTarget.setPointerCapture(e.pointerId); }}
      onPointerMove={(e) => {
        const h = held.current;
        if (!h) return;
        const [dx, dy] = [e.clientX - h.x, e.clientY - h.y];
        if (!h.moved && Math.hypot(dx, dy) < 4) return;
        if (!h.moved) { h.moved = true; setMoving(true); if (h.id) settle(); }
        h.x = e.clientX; h.y = e.clientY;
        const s = h.id ? net.spot(h.id) : undefined;
        if (s) { s.x += dx / at.k; s.y += dy / at.k; } else setView({ ...at, x: at.x + dx, y: at.y + dy });
      }}
      onPointerUp={() => { const h = held.current; held.current = undefined; setMoving(false); if (h && !h.moved) onChoose(h.id); }}
      onPointerCancel={() => { held.current = undefined; setMoving(false); }}
    >
      <g className={moving || view ? '' : 'transition-transform duration-700 ease-out'} style={{ transform: `translate(${at.x}px, ${at.y}px) scale(${at.k})` }}>
        {ties.map((tie, i) => {
          const on = focus ? tie.from === focus || tie.to === focus : lit(tie.from) && lit(tie.to);
          const d = curve(net.spot(tie.from)!, net.spot(tie.to)!, i % 2 ? 0.12 : -0.12);
          return (
            <g key={`${tie.from} ${tie.to}`} ref={(el) => { paths.current[i] = el; }} fill="none" strokeLinecap="round" className="transition-opacity duration-300" opacity={on ? 1 : 0.18}>
              <path d={d} className={focus && on ? 'stroke-live/50' : 'stroke-line-strong'} strokeWidth={tie.strong ? 2 : 1.1} />
              {focus && on && <path d={d} pathLength={100} strokeDasharray="7 93" className={`stroke-live ${tie.from === focus ? 'network-out' : 'network-in'}`} strokeWidth={2.6} />}
            </g>
          );
        })}
        {cards.map((c, i) => {
          const s = net.spot(c.id)!;
          const Icon = iconOf[c.kind];
          const on = lit(c.id);
          const is = c.id === focus;
          const proven = c.state === 'valide';
          const lost = c.state === 'archive' || near.get(c.id)!.size === 1;
          const round = 2 * Math.PI * (s.r + 5);
          return (
            <g
              key={c.id} ref={(el) => { if (el) nodes.current.set(c.id, el); else nodes.current.delete(c.id); }} transform={`translate(${s.x} ${s.y})`}
              role="button" tabIndex={0} aria-pressed={c.id === chosen} aria-label={`${c.name}, ${t.atelier.kind[c.kind]}, ${t.atelier.state[c.state]}`} className="group/node cursor-pointer outline-none"
              onPointerDown={(e) => { e.stopPropagation(); held.current = { id: c.id, x: e.clientX, y: e.clientY, moved: false }; box.current!.setPointerCapture(e.pointerId); }}
              onPointerEnter={() => !held.current && setHovered(c.id)} onPointerLeave={() => setHovered(undefined)}
              onKeyDown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onChoose(c.id); } }}
            >
              <g className="network-born" style={{ animationDelay: `${Math.min(i, 40) * 22}ms` }}>
                <g className="transition-opacity duration-300" opacity={on ? 1 : 0.16}>
                  <circle r={s.r + 9} className="fill-transparent group-focus-visible/node:stroke-live" strokeWidth={2} />
                  <circle r={s.r} className={proven ? 'fill-primary' : 'fill-surface stroke-line-strong'} strokeWidth={1.4} strokeDasharray={lost && !proven ? '3 4' : undefined} />
                  <circle r={s.r + 5} fill="none" strokeWidth={2} strokeLinecap="round" transform="rotate(-90)" strokeDasharray={`${round * c.life} ${round}`} className={`transition-[stroke] duration-300 ${is ? 'stroke-live' : 'stroke-ink/45'}`} />
                  <Icon x={-s.r * 0.45} y={-s.r * 0.45} width={s.r * 0.9} height={s.r * 0.9} strokeWidth={1.75} className={proven ? 'text-on-primary' : 'text-ink'} aria-hidden />
                  {(focus ? on : !many || s.r > 24 || (kept && on)) && <text y={s.r + 22} textAnchor="middle" className="fill-ink stroke-page text-[13px] font-semibold [paint-order:stroke]" strokeWidth={4} strokeLinejoin="round">{named(c.name)}</text>}
                </g>
              </g>
            </g>
          );
        })}
      </g>
    </svg>
  );
}
