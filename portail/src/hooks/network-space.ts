export interface Tie { from: string; to: string; strong: boolean }
export interface Star { id: string; x: number; y: number; z: number; r: number }
export interface Seen { x: number; y: number; k: number; depth: number }

/**
 * Places linked things in space: all push each other away, ties pull, and each kind leans toward its own side.
 * The same items always give the same shape: the eye learns where things are.
 */
export function placeInSpace(items: { id: string; side: number; r: number }[], ties: Tie[]): Star[] {
  const reach = 110 + Math.cbrt(items.length) * 72;
  const stars = items.map(({ id, side, r }, i) => {
    const angle = side * Math.PI * 2;
    const own = i * 2.39996; // the golden angle spreads those of one side
    const [ax, ay, az] = [Math.cos(angle) * reach, Math.sin(own * 1.7) * reach * 0.5, Math.sin(angle) * reach];
    return { id, r, ax, ay, az, x: ax + Math.cos(own) * (24 + i), y: ay + Math.sin(own) * (24 + i), z: az + Math.sin(own * 2.1) * (24 + i), vx: 0, vy: 0, vz: 0 };
  });
  const at = new Map(stars.map((s) => [s.id, s]));
  const pulls = ties.flatMap(({ from, to, strong }) => { const [a, b] = [at.get(from), at.get(to)]; return a && b && a !== b ? [{ a, b, strong }] : []; });
  for (let turn = 0; turn < 260; turn++) {
    const heat = 1 - turn / 270;
    for (let i = 0; i < stars.length; i++) {
      const p = stars[i];
      for (let j = i + 1; j < stars.length; j++) {
        const q = stars[j];
        const [dx, dy, dz] = [q.x - p.x || 0.1, q.y - p.y, q.z - p.z];
        const d2 = dx * dx + dy * dy + dz * dz;
        const d = Math.sqrt(d2);
        const push = (9000 / d2 + Math.max(0, p.r + q.r + 46 - d) * 0.5) * heat / d;
        p.vx -= dx * push; p.vy -= dy * push; p.vz -= dz * push; q.vx += dx * push; q.vy += dy * push; q.vz += dz * push;
      }
      p.vx += (p.ax * 0.8 - p.x) * 0.012 * heat; p.vy += (p.ay - p.y) * 0.02 * heat; p.vz += (p.az * 0.8 - p.z) * 0.012 * heat;
    }
    for (const { a, b, strong } of pulls) {
      const [dx, dy, dz] = [b.x - a.x, b.y - a.y, b.z - a.z];
      const d = Math.hypot(dx, dy, dz) || 1;
      const pull = ((d - (strong ? 110 : 150)) / d) * (strong ? 0.06 : 0.03) * heat;
      a.vx += dx * pull; a.vy += dy * pull; a.vz += dz * pull; b.vx -= dx * pull; b.vy -= dy * pull; b.vz -= dz * pull;
    }
    for (const s of stars) { s.vx *= 0.7; s.vy *= 0.7; s.vz *= 0.7; s.x += s.vx; s.y += s.vy; s.z += s.vz; }
  }
  return stars.map(({ id, x, y, z, r }) => ({ id, x, y, z, r }));
}

export interface Camera { yaw: number; pitch: number; far: number; x: number; y: number; z: number }

/** Where a point of space falls on the glass; `k` is its scale there, 0 when it is behind the eye. */
export function project(p: { x: number; y: number; z: number }, c: Camera, w: number, h: number, out: Seen = { x: 0, y: 0, k: 0, depth: 0 }): Seen {
  const [dx, dy, dz] = [p.x - c.x, p.y - c.y, p.z - c.z];
  const [cy, sy, cp, sp] = [Math.cos(c.yaw), Math.sin(c.yaw), Math.cos(c.pitch), Math.sin(c.pitch)];
  const x = dx * cy - dz * sy;
  const zz = dx * sy + dz * cy;
  const depth = dy * sp + zz * cp + c.far;
  out.depth = depth;
  out.k = depth > 40 ? (Math.min(w, h * 1.5) * 0.92) / depth : 0;
  out.x = w / 2 + x * out.k;
  out.y = h / 2 + (dy * cp - zz * sp) * out.k;
  return out;
}
