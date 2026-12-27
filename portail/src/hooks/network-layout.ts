export interface Tie { from: string; to: string; strong: boolean }
/** `w`: half the width it needs, its name included. */
export interface Spot { id: string; x: number; y: number; r: number; w: number }
/** Room under a disc for its name. */
const NAME = 34;
interface Moving extends Spot { vx: number; vy: number; ax: number; ay: number }

/**
 * Places linked things by force: all push each other away, ties pull, and each kind leans toward its own side.
 * The same items always give the same drawing: the eye learns where things are.
 */
export class Network {
  readonly spots: Moving[];
  private readonly ties: { a: Moving; b: Moving; strong: boolean }[];
  private readonly at: Map<string, Moving>;

  constructor(items: { id: string; side: number; r: number; w?: number }[], ties: Tie[]) {
    const reach = 90 + Math.sqrt(items.length) * 62;
    this.spots = items.map(({ id, side, r, w = r }, i) => {
      const angle = side * Math.PI * 2 - Math.PI / 2;
      // The golden angle spreads those that start on the same side.
      const own = i * 2.39996;
      const [ax, ay] = [Math.cos(angle) * reach * 1.35, Math.sin(angle) * reach * 0.62];
      return { id, r, w: Math.max(r + 8, w + 6), ax, ay, x: ax + Math.cos(own) * (20 + i * 3), y: ay + Math.sin(own) * (20 + i * 3), vx: 0, vy: 0 };
    });
    this.at = new Map(this.spots.map((s) => [s.id, s]));
    this.ties = ties.flatMap(({ from, to, strong }) => {
      const [a, b] = [this.at.get(from), this.at.get(to)];
      return a && b ? [{ a, b, strong }] : [];
    });
    for (let i = 0; i < 320; i++) this.step(1 - i / 330);
    for (let i = 0; i < 200 && this.part(1); i++);
  }

  step(heat: number, held?: string) {
    const { spots } = this;
    for (let i = 0; i < spots.length; i++) {
      const p = spots[i];
      for (let j = i + 1; j < spots.length; j++) {
        const q = spots[j];
        let [dx, dy] = [q.x - p.x, q.y - p.y];
        if (!dx && !dy) [dx, dy] = [0.1, 0.1 * (i + 1)];
        const d = Math.hypot(dx, dy);
        const push = (5200 / (d * d)) * heat;
        // The frame is wide: things spread sideways more than up and down.
        const [fx, fy] = [(dx / d) * push * 2.2, (dy / d) * push * 0.6];
        p.vx -= fx; p.vy -= fy; q.vx += fx; q.vy += fy;
      }
      p.vx += (p.ax * 0.7 - p.x) * 0.004 * heat;
      p.vy += (p.ay * 0.7 - p.y) * 0.03 * heat;
    }
    for (const { a, b, strong } of this.ties) {
      const [dx, dy] = [b.x - a.x, b.y - a.y];
      const d = Math.hypot(dx, dy) || 1;
      const pull = ((d - (strong ? 150 : 210)) / d) * (strong ? 0.04 : 0.018) * heat;
      a.vx += dx * pull; a.vy += dy * pull; b.vx -= dx * pull; b.vy -= dy * pull;
    }
    for (const p of spots) {
      p.vx *= 0.72; p.vy *= 0.72;
      if (p.id !== held) { p.x += p.vx; p.y += p.vy; }
    }
    this.part(0.5, held);
  }

  /** Nothing covers anything, names included. Says whether something had to move. */
  private part(share: number, held?: string) {
    let moved = false;
    for (let i = 0; i < this.spots.length; i++) {
      const p = this.spots[i];
      for (let j = i + 1; j < this.spots.length; j++) {
        const q = this.spots[j];
        const [dx, dy] = [q.x - p.x, q.y - p.y];
        const overX = p.w + q.w + 14 - Math.abs(dx);
        const overY = p.r + q.r + NAME - Math.abs(dy);
        if (overX <= 0.5 || overY <= 0.5) continue;
        moved = true;
        const [a, b] = p.id === held ? [0, 1] : q.id === held ? [1, 0] : [0.5, 0.5];
        if (overX < overY * 2.2) { const by = overX * share * (dx < 0 ? -1 : 1); p.x -= by * a; q.x += by * b; }
        else { const by = overY * share * (dy < 0 ? -1 : 1); p.y -= by * a; q.y += by * b; }
      }
    }
    return moved;
  }

  spot = (id: string) => this.at.get(id);

  /** What the drawing covers, with room for the names. */
  bounds() {
    if (!this.spots.length) return { x: -200, y: -150, w: 400, h: 300 };
    const x = Math.min(...this.spots.map((s) => s.x - s.w)) - 30;
    const y = Math.min(...this.spots.map((s) => s.y - s.r)) - 30;
    return { x, y, w: Math.max(...this.spots.map((s) => s.x + s.w)) + 30 - x, h: Math.max(...this.spots.map((s) => s.y + s.r)) + 84 - y };
  }
}
