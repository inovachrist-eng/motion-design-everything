/**
 * Deterministic 2D Character Kinematics Engine (MDE v6.5).
 * Replaces rigid pure Math.sin() oscillations with:
 * - Analytical 2-Bone Inverse Kinematics (law of cosines) for arms & legs
 * - Anticipation / overshoot easing curves for pose & speech transitions
 * - Damped spring follow-through for head, hair & accessories (overlapping action)
 */

export interface TwoBoneIKResult {
  jointX: number;
  jointY: number;
  endX: number;
  endY: number;
  angle1Deg: number;
  angle2Deg: number;
}

/**
 * Analytical 2-Bone IK solver using the law of cosines.
 * `bendDir`: 1 or -1 selects elbow/knee bend side.
 */
export function solve2BoneIK(
  rootX: number,
  rootY: number,
  targetX: number,
  targetY: number,
  len1: number,
  len2: number,
  bendDir: 1 | -1 = 1,
): TwoBoneIKResult {
  const dx = targetX - rootX;
  const dy = targetY - rootY;
  const rawDist = Math.hypot(dx, dy) || 0.0001;
  const maxReach = Math.max(0.001, len1 + len2 - 0.001);
  const minReach = Math.max(0.001, Math.abs(len1 - len2) + 0.001);
  const d = Math.max(minReach, Math.min(maxReach, rawDist));

  const baseAngle = Math.atan2(dy, dx);
  const cosAngle1 = Math.max(-1, Math.min(1, (len1 * len1 + d * d - len2 * len2) / (2 * len1 * d)));
  const a1 = baseAngle + bendDir * Math.acos(cosAngle1);

  const jointX = rootX + Math.cos(a1) * len1;
  const jointY = rootY + Math.sin(a1) * len1;

  const endX = rootX + (dx / rawDist) * d;
  const endY = rootY + (dy / rawDist) * d;
  const a2 = Math.atan2(endY - jointY, endX - jointX);

  return {
    jointX: Number(jointX.toFixed(3)),
    jointY: Number(jointY.toFixed(3)),
    endX: Number(endX.toFixed(3)),
    endY: Number(endY.toFixed(3)),
    angle1Deg: Number(((a1 * 180) / Math.PI).toFixed(2)),
    angle2Deg: Number(((a2 * 180) / Math.PI).toFixed(2)),
  };
}

/**
 * Anticipation + damped overshoot curve on normalized progress [0, 1].
 * Brief counter-movement (-12%) during [0, 0.18], snappy cubic launch, soft settle.
 */
export function anticipationCurve(progress: number): number {
  const p = Math.max(0, Math.min(1, progress));
  if (p < 0.18) {
    const u = p / 0.18;
    return -0.12 * Math.sin(u * Math.PI);
  }
  const u = Math.max(0, Math.min(1, (p - 0.18) / 0.82));
  const easeOut = 1 - Math.pow(1 - u, 3);
  const overshoot = Math.sin(u * Math.PI) * Math.pow(Math.max(0, 1 - u), 1.8) * 0.14;
  return easeOut + overshoot;
}

/**
 * Deterministic spring-lagged follow-through sampler (stateless: works at arbitrary seekTo(t)).
 * Evaluates a weighted causal kernel over past target values so frame order never matters.
 */
export function evaluateSpringFollowThrough(
  t: number,
  targetFn: (timeSec: number) => number,
  lagSec = 0.14,
  damping = 0.65,
): number {
  const samples = [
    { dt: 0, w: 0.42 },
    { dt: lagSec * 0.45, w: 0.30 * (1 + (1 - damping) * 0.2) },
    { dt: lagSec, w: 0.19 },
    { dt: lagSec * 1.7, w: 0.09 },
  ];
  let sumW = 0;
  let acc = 0;
  for (const s of samples) {
    acc += targetFn(Math.max(0, t - s.dt)) * s.w;
    sumW += s.w;
  }
  return acc / (sumW || 1);
}

/**
 * Inline browser-ready deterministic kinematics helpers injected into `character-stage`.
 */
export function buildKinematics2DRuntimeJs(): string {
  return `
function mdeSolve2BoneIK(rx, ry, tx, ty, l1, l2, bendDir) {
  const dx = tx - rx, dy = ty - ry;
  const raw = Math.hypot(dx, dy) || 0.0001;
  const d = Math.max(Math.abs(l1 - l2) + 0.001, Math.min(l1 + l2 - 0.001, raw));
  const base = Math.atan2(dy, dx);
  const cos1 = Math.max(-1, Math.min(1, (l1 * l1 + d * d - l2 * l2) / (2 * l1 * d)));
  const a1 = base + (bendDir || 1) * Math.acos(cos1);
  const jx = rx + Math.cos(a1) * l1;
  const jy = ry + Math.sin(a1) * l1;
  const ex = rx + (dx / raw) * d;
  const ey = ry + (dy / raw) * d;
  const a2 = Math.atan2(ey - jy, ex - jx);
  return { jx, jy, ex, ey, a1Deg: (a1 * 180) / Math.PI, a2Deg: (a2 * 180) / Math.PI };
}
function mdeAnticipation(p) {
  const c = Math.max(0, Math.min(1, p));
  if (c < 0.18) return -0.12 * Math.sin((c / 0.18) * Math.PI);
  const u = Math.max(0, Math.min(1, (c - 0.18) / 0.82));
  return (1 - Math.pow(1 - u, 3)) + Math.sin(u * Math.PI) * Math.pow(Math.max(0, 1 - u), 1.8) * 0.14;
}
function mdeSpringLag(t, fn, lag) {
  const L = lag || 0.14;
  return (
    fn(Math.max(0, t)) * 0.42 +
    fn(Math.max(0, t - L * 0.45)) * 0.30 +
    fn(Math.max(0, t - L)) * 0.19 +
    fn(Math.max(0, t - L * 1.7)) * 0.09
  );
}`;
}
