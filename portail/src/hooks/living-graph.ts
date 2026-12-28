/** A film, or one thing the memory holds. `x`, `y` in the plane of the memory; `depth` steps away from its film. */
export interface Cell { id: string; film: boolean; r: number; depth: number; parent?: string; x: number; y: number; vx: number; vy: number; /** From 0, not born, to 1. */ grown: number; /** Seconds before it starts to grow. */ wait: number; held?: boolean }
/** `branch` goes from a film outwards; `tie` joins two things that serve together or speak of each other. */
export interface Bond { from: string; to: string; force: number; branch: boolean }
export interface Grown { cells: Omit<Cell, 'x' | 'y' | 'vx' | 'vy' | 'grown' | 'wait'>[]; bonds: Bond[] }
interface Thing { id: string; links: string[]; films: string[]; life: number; uses: number; given: boolean }

export const filmKey = (id: string) => `film:${id}`;

/**
 * Each film is a root. What it holds hangs from what calls it, not from the film itself: this gives true branches
 * instead of a star. One thing in two films hangs from both, and joins them.
 */
export function branchOut(films: { id: string }[], things: Thing[], together: { a: string; b: string; force: number }[]): Grown {
  const cells: Grown['cells'] = films.map((f) => ({ id: filmKey(f.id), film: true, r: 74, depth: 0 }));
  const bonds: Bond[] = [];
  const placed = new Map<string, { depth: number; parent?: string }>();
  for (const f of films) {
    const mine = things.filter((c) => c.films.includes(f.id)).sort((a, b) => b.life - a.life || a.id.localeCompare(b.id));
    const called = new Set(mine.flatMap((c) => c.links.filter((l) => l !== c.id)));
    const left = new Map(mine.map((c) => [c.id, c]));
    // Those nothing calls start a branch; a ring of things calling each other starts by its liveliest.
    let turn = mine.filter((c) => !called.has(c.id)).map((c) => ({ c, from: filmKey(f.id), depth: 1 }));
    while (left.size) {
      if (!turn.length) turn = [{ c: left.values().next().value!, from: filmKey(f.id), depth: 1 }];
      const next: typeof turn = [];
      for (const { c, from, depth } of turn) {
        if (!left.delete(c.id)) continue;
        bonds.push({ from, to: c.id, force: 0.4 + 0.6 * c.life, branch: true });
        if (!placed.has(c.id)) placed.set(c.id, { depth, parent: from });
        for (const l of c.links) { const to = left.get(l); if (to) next.push({ c: to, from: c.id, depth: depth + 1 }); }
      }
      turn = next;
    }
  }
  const here = new Set(things.map((c) => c.id));
  const known = new Set(bonds.flatMap((b) => [`${b.from} ${b.to}`, `${b.to} ${b.from}`]));
  const tie = (from: string, to: string, force: number) => { if (from === to || !here.has(to) || !here.has(from) || known.has(`${from} ${to}`)) return; known.add(`${from} ${to}`).add(`${to} ${from}`); bonds.push({ from, to, force, branch: false }); };
  // Once together is chance; from the second film on it is a habit.
  for (const { a, b, force } of together) if (force >= 0.3) tie(a, b, force);
  for (const c of things) if (!c.films.length) for (const l of c.links) tie(c.id, l, 0.25);
  for (const c of things) cells.push({ id: c.id, film: false, r: Math.min(22, (c.given ? 9 : 12.5) + c.life * 4 + Math.sqrt(c.uses) * 2), depth: placed.get(c.id)?.depth ?? 3, parent: placed.get(c.id)?.parent });
  return { cells, bonds };
}

/** Puts a newly read memory over the one on screen: what was there stays where it is, what is new is born from its parent. */
export function join(old: Map<string, Cell>, next: Grown, shape = 1.6): Map<string, Cell> {
  const long = Math.sqrt(shape);
  const first = old.size === 0;
  const all = new Map<string, Cell>();
  let [roots, born] = [0, 0];
  for (const c of [...next.cells].sort((a, b) => a.depth - b.depth)) {
    const was = old.get(c.id);
    if (was) { all.set(c.id, Object.assign(was, c, { parent: c.parent })); if (c.film) roots++; continue; }
    const from = c.parent ? all.get(c.parent) : undefined;
    const n = c.film ? roots++ : born++;
    const angle = n * 2.39996;
    const far = c.film ? 210 * Math.sqrt(n) : from ? 20 : 330 + (n % 5) * 16;
    all.set(c.id, { ...c, x: (from?.x ?? 0) + Math.cos(angle) * far * (from ? 1 : long), y: (from?.y ?? 0) + (Math.sin(angle) * far) / (from ? 1 : long), vx: 0, vy: 0, grown: 0, wait: !first ? 0 : c.film ? n * 0.12 : 0.25 + c.depth * 0.28 + (n % 9) * 0.05 });
  }
  return all;
}

/** One small step of time: all push each other away, bonds pull, the middle holds everything in the `shape` of the page (width over height). */
export function breathe(cells: Cell[], bonds: { a: Cell; b: Cell; bond: Bond }[], heat: number, shape = 1.6) {
  const [holdX, holdY] = [0.0064 / (1 + shape * shape), (0.0064 * shape * shape) / (1 + shape * shape)];
  for (let i = 0; i < cells.length; i++) {
    const p = cells[i];
    for (let j = i + 1; j < cells.length; j++) {
      const q = cells[j];
      const [dx, dy] = [q.x - p.x || 0.1, q.y - p.y || 0.1];
      const d2 = dx * dx + dy * dy;
      if (d2 > 490_000) continue;
      const d = Math.sqrt(d2);
      const both = p.film && q.film;
      const apart = p.r + q.r + (both ? 140 : p.film || q.film ? 34 : 24);
      const push = (((both ? 16_000 : p.film || q.film ? 3800 : 1500) / Math.max(400, d2)) + Math.max(0, apart - d) * 0.16) * p.grown * q.grown * heat / d;
      const [mp, mq] = [p.film ? 0.35 : 1, q.film ? 0.35 : 1];
      p.vx -= dx * push * mp; p.vy -= dy * push * mp; q.vx += dx * push * mq; q.vy += dy * push * mq;
    }
    p.vx -= p.x * holdX * heat; p.vy -= p.y * holdY * heat;
  }
  for (const { a, b, bond } of bonds) {
    const [dx, dy] = [b.x - a.x, b.y - a.y];
    const d = Math.hypot(dx, dy) || 1;
    const rest = a.r + b.r + (bond.branch ? (a.film ? 46 : 34) : 90);
    const pull = ((d - rest) / d) * (bond.branch ? 0.07 : 0.012) * Math.min(a.grown, b.grown) * heat;
    const [ma, mb] = [a.film ? 0.25 : 1, b.film ? 0.25 : 1];
    a.vx += dx * pull * ma; a.vy += dy * pull * ma; b.vx -= dx * pull * mb; b.vy -= dy * pull * mb;
  }
  for (const c of cells) {
    c.vx *= 0.8; c.vy *= 0.8;
    if (c.held) { c.vx = c.vy = 0; continue; }
    c.x += c.vx; c.y += c.vy;
  }
}
