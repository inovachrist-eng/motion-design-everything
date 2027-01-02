/**
 * MDE UV-Atlas client — unified TypeScript interface matching the native
 * `ms-uv-atlas` Rust contract.
 *
 * Execution order in `generateUvAtlas`:
 * 1. Native Rust binary (`ms-uv-atlas` or `moteur-3d uv-atlas`) in Node when available
 * 2. HTTP endpoint `POST <baseUrl>/api/uv-atlas` when `baseUrl` is configured
 * 3. Pure-TypeScript deterministic fallback (`generateUvAtlasLocal`)
 */

export type UvPreset = 'balanced' | 'fewer-islands' | 'low-stretch' | 'compact';

export type UvVec2 = [number, number];
export type UvVec3 = [number, number, number];

export interface UvMeshInput {
  positions: UvVec3[] | number[];
  indices: number[];
  normals?: UvVec3[] | number[];
  forced_seams?: [number, number][] | number[][];
  face_groups?: number[];
}

export interface UvAtlasConfig {
  preset?: UvPreset;
  margin_px?: number;
  resolution?: number;
  front_axis?: string;
  weld_positions?: boolean;
  compact_output?: boolean;
}

export interface UvChartInfo {
  id: number;
  face_count: number;
  uv_bounds: [number, number, number, number];
  area_fraction: number;
  max_stretch: number;
}

export interface UvAtlasStats {
  chart_count: number;
  fill_rate: number;
  max_stretch: number;
  flipped_triangles: number;
  seam_length: number;
  runtime_ms: number;
  warnings: string[];
}

export interface UvAtlasResult {
  uvs: UvVec2[];
  face_uvs: [number, number, number][];
  atlas_charts: UvChartInfo[];
  atlas_stats: UvAtlasStats;
}

export interface UvBinaryOptions {
  binaryPath?: string;
  args?: string[];
  timeoutMs?: number;
  cwd?: string;
}

export interface UvApiOptions {
  baseUrl: string;
  headers?: Record<string, string>;
  timeoutMs?: number;
  fetchImpl?: typeof fetch;
}

export interface UvClientOptions {
  preferBinary?: boolean;
  binary?: UvBinaryOptions;
  baseUrl?: string;
  api?: Omit<UvApiOptions, 'baseUrl'>;
  allowLocalFallback?: boolean;
}

interface NormalizedMesh {
  positions: UvVec3[];
  indices: number[];
  normals: UvVec3[] | null;
  forcedSeams: Set<string>;
  faceGroups: number[] | null;
}

const PRESET_DEFAULTS: Record<
  UvPreset,
  { dihedralCos: number; marginPx: number; resolution: number }
> = {
  balanced: { dihedralCos: Math.cos((60 * Math.PI) / 180), marginPx: 2, resolution: 1024 },
  'fewer-islands': { dihedralCos: Math.cos((85 * Math.PI) / 180), marginPx: 2, resolution: 1024 },
  'low-stretch': { dihedralCos: Math.cos((40 * Math.PI) / 180), marginPx: 3, resolution: 1024 },
  compact: { dihedralCos: Math.cos((70 * Math.PI) / 180), marginPx: 1, resolution: 1024 },
};

function isVec3Array(input: UvVec3[] | number[]): input is UvVec3[] {
  return input.length === 0 || Array.isArray(input[0]);
}

export function normalizePositions(positions: UvVec3[] | number[]): UvVec3[] {
  if (isVec3Array(positions)) {
    return positions.map((p) => [
      Number.isFinite(p[0]) ? p[0] : 0,
      Number.isFinite(p[1]) ? p[1] : 0,
      Number.isFinite(p[2]) ? p[2] : 0,
    ]);
  }
  const out: UvVec3[] = [];
  for (let i = 0; i + 2 < positions.length; i += 3) {
    const x = positions[i] ?? 0;
    const y = positions[i + 1] ?? 0;
    const z = positions[i + 2] ?? 0;
    out.push([
      Number.isFinite(x) ? x : 0,
      Number.isFinite(y) ? y : 0,
      Number.isFinite(z) ? z : 0,
    ]);
  }
  return out;
}

function edgeKey(a: number, b: number): string {
  return a < b ? `${a}:${b}` : `${b}:${a}`;
}

function sub3(a: UvVec3, b: UvVec3): UvVec3 {
  return [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
}

function add3(a: UvVec3, b: UvVec3): UvVec3 {
  return [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
}

function cross3(a: UvVec3, b: UvVec3): UvVec3 {
  return [
    a[1] * b[2] - a[2] * b[1],
    a[2] * b[0] - a[0] * b[2],
    a[0] * b[1] - a[1] * b[0],
  ];
}

function dot3(a: UvVec3, b: UvVec3): number {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

function len3(v: UvVec3): number {
  return Math.hypot(v[0], v[1], v[2]);
}

function normalize3(v: UvVec3): UvVec3 {
  const l = len3(v);
  if (l < 1e-12) return [0, 0, 1];
  return [v[0] / l, v[1] / l, v[2] / l];
}

function parseFrontAxis(axis?: string): UvVec3 | null {
  if (!axis) return null;
  const s = axis.trim().toLowerCase();
  if (s === '+x' || s === 'x') return [1, 0, 0];
  if (s === '-x') return [-1, 0, 0];
  if (s === '+y' || s === 'y') return [0, 1, 0];
  if (s === '-y') return [0, -1, 0];
  if (s === '+z' || s === 'z') return [0, 0, 1];
  if (s === '-z') return [0, 0, -1];
  return null;
}

function buildTangentBasis(normal: UvVec3, frontAxis?: string): { t: UvVec3; b: UvVec3 } {
  const n = normalize3(normal);
  const preferred = parseFrontAxis(frontAxis);
  let ref: UvVec3 = [0, 1, 0];
  if (preferred && Math.abs(dot3(n, preferred)) < 0.9) {
    ref = preferred;
  } else if (Math.abs(n[1]) > 0.9) {
    ref = [1, 0, 0];
  }
  const t = normalize3(cross3(ref, n));
  const b = normalize3(cross3(n, t));
  return { t, b };
}

function normalizeMesh(input: UvMeshInput, weldPositions: boolean): NormalizedMesh {
  const rawPositions = normalizePositions(input.positions);
  const rawNormals = input.normals ? normalizePositions(input.normals) : null;
  const rawIndices = Array.isArray(input.indices) ? input.indices.slice() : [];

  const forcedSeams = new Set<string>();
  if (Array.isArray(input.forced_seams)) {
    for (const pair of input.forced_seams) {
      const a = pair[0];
      const b = pair[1];
      if (typeof a === 'number' && typeof b === 'number' && a !== b) {
        forcedSeams.add(edgeKey(a, b));
      }
    }
  }

  if (!weldPositions) {
    return {
      positions: rawPositions,
      indices: rawIndices,
      normals: rawNormals,
      forcedSeams,
      faceGroups: input.face_groups ? input.face_groups.slice() : null,
    };
  }

  const keyToNew = new Map<string, number>();
  const oldToNew = new Array<number>(rawPositions.length);
  const weldedPositions: UvVec3[] = [];
  const weldedNormals: UvVec3[] | null = rawNormals ? [] : null;

  for (let i = 0; i < rawPositions.length; i++) {
    const p = rawPositions[i]!;
    const key = `${Math.round(p[0] * 1e6)}:${Math.round(p[1] * 1e6)}:${Math.round(p[2] * 1e6)}`;
    let ni = keyToNew.get(key);
    if (ni === undefined) {
      ni = weldedPositions.length;
      keyToNew.set(key, ni);
      weldedPositions.push(p);
      if (weldedNormals && rawNormals) {
        weldedNormals.push(rawNormals[i] ?? [0, 0, 1]);
      }
    }
    oldToNew[i] = ni;
  }

  const weldedIndices = rawIndices.map((idx) => oldToNew[idx] ?? idx);
  const weldedSeams = new Set<string>();
  if (Array.isArray(input.forced_seams)) {
    for (const pair of input.forced_seams) {
      const a = pair[0];
      const b = pair[1];
      if (typeof a === 'number' && typeof b === 'number') {
        const na = oldToNew[a] ?? a;
        const nb = oldToNew[b] ?? b;
        if (na !== nb) weldedSeams.add(edgeKey(na, nb));
      }
    }
  }

  return {
    positions: weldedPositions,
    indices: weldedIndices,
    normals: weldedNormals,
    forcedSeams: weldedSeams,
    faceGroups: input.face_groups ? input.face_groups.slice() : null,
  };
}

function normalizePayloadForTransport(input: UvMeshInput): {
  positions: UvVec3[];
  indices: number[];
  normals?: UvVec3[];
  forced_seams?: number[][];
  face_groups?: number[];
} {
  return {
    positions: normalizePositions(input.positions),
    indices: input.indices.slice(),
    ...(input.normals ? { normals: normalizePositions(input.normals) } : {}),
    ...(input.forced_seams ? { forced_seams: input.forced_seams.map((p) => p.slice()) } : {}),
    ...(input.face_groups ? { face_groups: input.face_groups.slice() } : {}),
  };
}

function triangleArea2D(a: UvVec2, b: UvVec2, c: UvVec2): number {
  return 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]));
}

function computeEdgeStretch(
  p0: UvVec3,
  p1: UvVec3,
  p2: UvVec3,
  uv0: UvVec2,
  uv1: UvVec2,
  uv2: UvVec2,
): number {
  const e3 = [len3(sub3(p1, p0)), len3(sub3(p2, p1)), len3(sub3(p0, p2))];
  const e2 = [
    Math.hypot(uv1[0] - uv0[0], uv1[1] - uv0[1]),
    Math.hypot(uv2[0] - uv1[0], uv2[1] - uv1[1]),
    Math.hypot(uv0[0] - uv2[0], uv0[1] - uv2[1]),
  ];
  let minR = Infinity;
  let maxR = 0;
  for (let i = 0; i < 3; i++) {
    const l3 = e3[i] ?? 0;
    const l2 = e2[i] ?? 0;
    if (l3 > 1e-8 && l2 > 1e-8) {
      const r = l2 / l3;
      if (r < minR) minR = r;
      if (r > maxR) maxR = r;
    }
  }
  if (!Number.isFinite(minR) || minR <= 1e-8 || maxR <= 0) return 1.0;
  return maxR / minR;
}

interface RawChart {
  id: number;
  faces: number[];
  localUvs: Map<number, UvVec2>;
  minU: number;
  minV: number;
  width: number;
  height: number;
  maxStretch: number;
  flippedCount: number;
}

interface PackedPlacement {
  chart: RawChart;
  x: number;
  y: number;
  w: number;
  h: number;
}

function shelfPack(charts: RawChart[], marginFraction: number): {
  scale: number;
  placements: PackedPlacement[];
} {
  if (charts.length === 0) return { scale: 1, placements: [] };
  const sorted = charts.slice().sort((a, b) => {
    if (b.height !== a.height) return b.height - a.height;
    return a.id - b.id;
  });

  const pad = Math.max(0, Math.min(0.05, marginFraction));
  const tryPack = (scale: number): PackedPlacement[] | null => {
    const placements: PackedPlacement[] = [];
    let cursorX = pad;
    let cursorY = pad;
    let shelfHeight = 0;
    const limit = 1 - pad;

    for (const ch of sorted) {
      const w = Math.max(1e-5, ch.width * scale);
      const h = Math.max(1e-5, ch.height * scale);
      if (w + 2 * pad > 1 || h + 2 * pad > 1) return null;

      if (cursorX + w > limit) {
        cursorX = pad;
        cursorY += shelfHeight + pad;
        shelfHeight = 0;
      }
      if (cursorY + h > limit) return null;

      placements.push({ chart: ch, x: cursorX, y: cursorY, w, h });
      cursorX += w + pad;
      if (h > shelfHeight) shelfHeight = h;
    }
    return placements;
  };

  let totalArea = 0;
  let maxDim = 1e-6;
  for (const ch of sorted) {
    totalArea += Math.max(1e-6, ch.width * ch.height);
    maxDim = Math.max(maxDim, ch.width, ch.height);
  }
  const usable = Math.max(0.2, 1 - pad * Math.ceil(Math.sqrt(sorted.length) + 1));
  let hi = Math.min(usable / maxDim, Math.sqrt((usable * usable) / totalArea) * 1.6);
  if (!Number.isFinite(hi) || hi <= 0) hi = 1 / maxDim;

  // Ensure hi truly fails or grow it slightly
  while (tryPack(hi) !== null && hi < 1e6) {
    hi *= 1.5;
  }

  let lo = hi * 0.01;
  let best = tryPack(lo);
  while (best === null && lo > 1e-9) {
    lo *= 0.5;
    best = tryPack(lo);
  }
  if (best === null) {
    // Emergency normalized grid placement guarantees valid [0,1]^2 output
    const cols = Math.ceil(Math.sqrt(sorted.length));
    const cell = 1 / Math.max(1, cols);
    const inner = Math.max(1e-5, cell * 0.86);
    const offset = (cell - inner) * 0.5;
    const fallback: PackedPlacement[] = sorted.map((ch, idx) => {
      const col = idx % cols;
      const row = Math.floor(idx / cols);
      const localMax = Math.max(ch.width, ch.height, 1e-6);
      const s = inner / localMax;
      return {
        chart: ch,
        x: col * cell + offset,
        y: row * cell + offset,
        w: Math.max(1e-5, ch.width * s),
        h: Math.max(1e-5, ch.height * s),
      };
    });
    return { scale: inner / maxDim, placements: fallback };
  }

  for (let iter = 0; iter < 24; iter++) {
    const mid = (lo + hi) * 0.5;
    const attempt = tryPack(mid);
    if (attempt !== null) {
      best = attempt;
      lo = mid;
    } else {
      hi = mid;
    }
  }
  return { scale: lo, placements: best };
}

/**
 * Pure-TypeScript deterministic UV atlas generator:
 * - Normal-group + dihedral threshold chart segmentation (respecting `forced_seams` & `face_groups`)
 * - Deterministic orthonormal planar projection per chart
 * - Shelf atlas packer with pixel-aware gutter margin inside `[0, 1]²`
 * - Real `fill_rate`, `max_stretch`, `flipped_triangles`, `seam_length`, and per-chart stats
 */
export function generateUvAtlasLocal(
  input: UvMeshInput,
  config: UvAtlasConfig = {},
): UvAtlasResult {
  const startMs = typeof performance !== 'undefined' ? performance.now() : Date.now();
  const preset: UvPreset = config.preset ?? 'balanced';
  const presetDef = PRESET_DEFAULTS[preset] ?? PRESET_DEFAULTS.balanced;
  const resolution = Math.max(64, Math.min(8192, config.resolution ?? presetDef.resolution));
  const marginPx = Math.max(0, Math.min(64, config.margin_px ?? presetDef.marginPx));
  const dihedralCos = presetDef.dihedralCos;
  const warnings: string[] = [];

  const mesh = normalizeMesh(input, config.weld_positions === true);
  const faceCount = Math.floor(mesh.indices.length / 3);

  if (faceCount === 0 || mesh.positions.length === 0) {
    warnings.push('Input mesh has no triangles.');
    return {
      uvs: [],
      face_uvs: [],
      atlas_charts: [],
      atlas_stats: {
        chart_count: 0,
        fill_rate: 0,
        max_stretch: 1,
        flipped_triangles: 0,
        seam_length: 0,
        runtime_ms: Math.max(0, (typeof performance !== 'undefined' ? performance.now() : Date.now()) - startMs),
        warnings,
      },
    };
  }

  // Compute face normals, areas, and edge adjacency
  const faceNormals: UvVec3[] = new Array(faceCount);
  const faceAreas: number[] = new Array(faceCount);
  const faceVerts: [number, number, number][] = new Array(faceCount);
  const edgeToFaces = new Map<string, number[]>();

  let degenerateFaces = 0;
  for (let f = 0; f < faceCount; f++) {
    const i0 = mesh.indices[f * 3] ?? 0;
    const i1 = mesh.indices[f * 3 + 1] ?? 0;
    const i2 = mesh.indices[f * 3 + 2] ?? 0;
    faceVerts[f] = [i0, i1, i2];

    const p0 = mesh.positions[i0] ?? [0, 0, 0];
    const p1 = mesh.positions[i1] ?? [0, 0, 0];
    const p2 = mesh.positions[i2] ?? [0, 0, 0];
    const cr = cross3(sub3(p1, p0), sub3(p2, p0));
    const doubleArea = len3(cr);
    const area = doubleArea * 0.5;
    faceAreas[f] = area;

    if (doubleArea < 1e-10) {
      degenerateFaces++;
      faceNormals[f] = [0, 0, 1];
    } else {
      faceNormals[f] = [cr[0] / doubleArea, cr[1] / doubleArea, cr[2] / doubleArea];
    }

    const edges: [number, number][] = [
      [i0, i1],
      [i1, i2],
      [i2, i0],
    ];
    for (const [ea, eb] of edges) {
      const ek = edgeKey(ea, eb);
      let list = edgeToFaces.get(ek);
      if (!list) {
        list = [];
        edgeToFaces.set(ek, list);
      }
      list.push(f);
    }
  }
  if (degenerateFaces > 0) {
    warnings.push(`Detected ${degenerateFaces} degenerate triangle(s).`);
  }

  // Deterministic BFS chart segmentation
  const faceToChart = new Int32Array(faceCount).fill(-1);
  const chartFacesList: number[][] = [];

  for (let seed = 0; seed < faceCount; seed++) {
    if (faceToChart[seed] !== -1) continue;
    const chartId = chartFacesList.length;
    const queue: number[] = [seed];
    const facesInChart: number[] = [];
    faceToChart[seed] = chartId;

    let sumN: UvVec3 = [0, 0, 0];
    let head = 0;
    while (head < queue.length) {
      const f = queue[head++]!;
      facesInChart.push(f);
      const fn = faceNormals[f]!;
      const fa = Math.max(1e-6, faceAreas[f] ?? 0);
      sumN = add3(sumN, [fn[0] * fa, fn[1] * fa, fn[2] * fa]);
      const avgN = normalize3(sumN);
      const fv = faceVerts[f]!;
      const fg = mesh.faceGroups ? mesh.faceGroups[f] : undefined;

      const edges: [number, number][] = [
        [fv[0], fv[1]],
        [fv[1], fv[2]],
        [fv[2], fv[0]],
      ];
      for (const [ea, eb] of edges) {
        const ek = edgeKey(ea, eb);
        if (mesh.forcedSeams.has(ek)) continue;
        const neighbors = edgeToFaces.get(ek);
        if (!neighbors) continue;
        for (const nb of neighbors) {
          if (nb === f || faceToChart[nb] !== -1) continue;
          if (mesh.faceGroups && mesh.faceGroups[nb] !== fg) continue;
          const nn = faceNormals[nb]!;
          if (dot3(fn, nn) >= dihedralCos && dot3(avgN, nn) >= dihedralCos * 0.85) {
            faceToChart[nb] = chartId;
            queue.push(nb);
          }
        }
      }
    }
    chartFacesList.push(facesInChart);
  }

  // Compute seam length (3D length of boundary edges & inter-chart edges)
  let seamLength = 0;
  for (const [ek, adj] of edgeToFaces.entries()) {
    let isSeam = adj.length === 1 || mesh.forcedSeams.has(ek);
    if (!isSeam && adj.length >= 2) {
      const firstChart = faceToChart[adj[0]!];
      for (let i = 1; i < adj.length; i++) {
        if (faceToChart[adj[i]!] !== firstChart) {
          isSeam = true;
          break;
        }
      }
    }
    if (isSeam) {
      const sep = ek.indexOf(':');
      const a = Number(ek.slice(0, sep));
      const b = Number(ek.slice(sep + 1));
      const pa = mesh.positions[a];
      const pb = mesh.positions[b];
      if (pa && pb) seamLength += len3(sub3(pb, pa));
    }
  }

  // Project each chart onto its area-weighted orthonormal plane
  const rawCharts: RawChart[] = [];
  for (let cid = 0; cid < chartFacesList.length; cid++) {
    const faces = chartFacesList[cid]!;
    let avgN: UvVec3 = [0, 0, 0];
    for (const f of faces) {
      const fn = faceNormals[f]!;
      const fa = Math.max(1e-6, faceAreas[f] ?? 0);
      avgN = add3(avgN, [fn[0] * fa, fn[1] * fa, fn[2] * fa]);
    }
    const { t, b } = buildTangentBasis(avgN, config.front_axis);

    const localUvs = new Map<number, UvVec2>();
    for (const f of faces) {
      const fv = faceVerts[f]!;
      for (const vi of fv) {
        if (!localUvs.has(vi)) {
          const p = mesh.positions[vi] ?? [0, 0, 0];
          localUvs.set(vi, [dot3(p, t), dot3(p, b)]);
        }
      }
    }

    // Ensure positive overall winding for the chart
    let netArea2D = 0;
    for (const f of faces) {
      const fv = faceVerts[f]!;
      netArea2D += triangleArea2D(
        localUvs.get(fv[0])!,
        localUvs.get(fv[1])!,
        localUvs.get(fv[2])!,
      );
    }
    if (netArea2D < 0) {
      for (const [vi, uv] of localUvs.entries()) {
        localUvs.set(vi, [-uv[0], uv[1]]);
      }
    }

    let minU = Infinity;
    let minV = Infinity;
    let maxU = -Infinity;
    let maxV = -Infinity;
    for (const uv of localUvs.values()) {
      if (uv[0] < minU) minU = uv[0];
      if (uv[1] < minV) minV = uv[1];
      if (uv[0] > maxU) maxU = uv[0];
      if (uv[1] > maxV) maxV = uv[1];
    }
    if (!Number.isFinite(minU)) {
      minU = 0;
      minV = 0;
      maxU = 1e-4;
      maxV = 1e-4;
    }

    let maxStretch = 1;
    let flippedCount = 0;
    for (const f of faces) {
      const fv = faceVerts[f]!;
      const uv0 = localUvs.get(fv[0])!;
      const uv1 = localUvs.get(fv[1])!;
      const uv2 = localUvs.get(fv[2])!;
      if (triangleArea2D(uv0, uv1, uv2) < -1e-10) {
        flippedCount++;
      }
      const st = computeEdgeStretch(
        mesh.positions[fv[0]] ?? [0, 0, 0],
        mesh.positions[fv[1]] ?? [0, 0, 0],
        mesh.positions[fv[2]] ?? [0, 0, 0],
        uv0,
        uv1,
        uv2,
      );
      if (st > maxStretch) maxStretch = st;
    }

    rawCharts.push({
      id: cid,
      faces,
      localUvs,
      minU,
      minV,
      width: Math.max(1e-5, maxU - minU),
      height: Math.max(1e-5, maxV - minV),
      maxStretch,
      flippedCount,
    });
  }

  // Shelf-pack all charts into [0, 1]^2
  const { scale, placements } = shelfPack(rawCharts, marginPx / resolution);

  const uvs: UvVec2[] = [];
  const faceUvs: [number, number, number][] = new Array(faceCount);
  const atlasCharts: UvChartInfo[] = [];

  let fillRate = 0;
  let globalMaxStretch = 1;
  let totalFlipped = 0;

  for (const pl of placements) {
    const ch = pl.chart;
    const vertToUvIdx = new Map<number, number>();
    const sU = ch.width > 1e-8 ? pl.w / ch.width : scale;
    const sV = ch.height > 1e-8 ? pl.h / ch.height : scale;

    const entries = Array.from(ch.localUvs.entries()).sort((a, b) => a[0] - b[0]);
    for (const [vi, luv] of entries) {
      const u = Math.max(0, Math.min(1, pl.x + (luv[0] - ch.minU) * sU));
      const v = Math.max(0, Math.min(1, pl.y + (luv[1] - ch.minV) * sV));
      vertToUvIdx.set(vi, uvs.length);
      uvs.push([u, v]);
    }

    for (const f of ch.faces) {
      const fv = faceVerts[f]!;
      faceUvs[f] = [
        vertToUvIdx.get(fv[0]) ?? 0,
        vertToUvIdx.get(fv[1]) ?? 0,
        vertToUvIdx.get(fv[2]) ?? 0,
      ];
    }

    const areaFraction = pl.w * pl.h;
    fillRate += areaFraction;
    if (ch.maxStretch > globalMaxStretch) globalMaxStretch = ch.maxStretch;
    totalFlipped += ch.flippedCount;

    atlasCharts.push({
      id: ch.id,
      face_count: ch.faces.length,
      uv_bounds: [pl.x, pl.y, pl.x + pl.w, pl.y + pl.h],
      area_fraction: areaFraction,
      max_stretch: ch.maxStretch,
    });
  }

  atlasCharts.sort((a, b) => a.id - b.id);

  const endMs = typeof performance !== 'undefined' ? performance.now() : Date.now();
  return {
    uvs,
    face_uvs: faceUvs,
    atlas_charts: atlasCharts,
    atlas_stats: {
      chart_count: atlasCharts.length,
      fill_rate: Math.max(0, Math.min(1, fillRate)),
      max_stretch: globalMaxStretch,
      flipped_triangles: totalFlipped,
      seam_length: seamLength,
      runtime_ms: Math.max(0, endMs - startMs),
      warnings,
    },
  };
}

/**
 * Invokes the native Rust `ms-uv-atlas` (or `moteur-3d uv-atlas`) binary in Node.
 * Sends JSON `{ ...input, config }` on stdin and parses the JSON `UvAtlasResult` from stdout.
 */
export async function generateUvAtlasViaBinary(
  input: UvMeshInput,
  config: UvAtlasConfig = {},
  options: UvBinaryOptions = {},
): Promise<UvAtlasResult> {
  const { execFile } = await import('node:child_process');
  const payload = JSON.stringify({
    ...normalizePayloadForTransport(input),
    config,
  });

  const candidates: Array<{ bin: string; args: string[] }> = options.binaryPath
    ? [{ bin: options.binaryPath, args: options.args ?? [] }]
    : [
        { bin: 'ms-uv-atlas', args: options.args ?? [] },
        { bin: 'moteur-3d', args: options.args ?? ['uv-atlas'] },
      ];

  let lastError: unknown = new Error('No uv-atlas binary candidate found.');
  for (const candidate of candidates) {
    try {
      const stdout = await new Promise<string>((resolve, reject) => {
        const child = execFile(
          candidate.bin,
          candidate.args,
          {
            cwd: options.cwd,
            timeout: options.timeoutMs ?? 30_000,
            maxBuffer: 32 * 1024 * 1024,
            windowsHide: true,
          },
          (err, out, stderr) => {
            if (err) {
              reject(new Error(`uv-atlas binary failed (${candidate.bin}): ${stderr || err.message}`));
              return;
            }
            resolve(String(out));
          },
        );
        if (child.stdin) {
          child.stdin.write(payload);
          child.stdin.end();
        }
      });
      const parsed = JSON.parse(stdout) as UvAtlasResult;
      if (!parsed || !Array.isArray(parsed.uvs) || !Array.isArray(parsed.face_uvs)) {
        throw new Error(`uv-atlas binary returned malformed JSON (${candidate.bin}).`);
      }
      return parsed;
    } catch (err) {
      lastError = err;
    }
  }
  throw lastError instanceof Error ? lastError : new Error(String(lastError));
}

/**
 * Calls the studio HTTP endpoint `POST <baseUrl>/api/uv-atlas`.
 */
export async function generateUvAtlasViaApi(
  input: UvMeshInput,
  config: UvAtlasConfig = {},
  options: UvApiOptions,
): Promise<UvAtlasResult> {
  const fetchFn = options.fetchImpl ?? globalThis.fetch;
  if (typeof fetchFn !== 'function') {
    throw new Error('fetch is not available in this runtime.');
  }
  const url = `${options.baseUrl.replace(/\/+$/, '')}/api/uv-atlas`;
  const controller = new AbortController();
  const timeoutId =
    options.timeoutMs && options.timeoutMs > 0
      ? setTimeout(() => controller.abort(), options.timeoutMs)
      : null;

  try {
    const res = await fetchFn(url, {
      method: 'POST',
      headers: {
        'content-type': 'application/json',
        ...(options.headers ?? {}),
      },
      body: JSON.stringify({
        ...normalizePayloadForTransport(input),
        config,
      }),
      signal: controller.signal,
    });
    if (!res.ok) {
      const body = await res.text().catch(() => '');
      throw new Error(`POST ${url} failed (${res.status}): ${body}`);
    }
    const parsed = (await res.json()) as UvAtlasResult;
    if (!parsed || !Array.isArray(parsed.uvs) || !Array.isArray(parsed.face_uvs)) {
      throw new Error(`POST ${url} returned malformed UvAtlasResult.`);
    }
    return parsed;
  } finally {
    if (timeoutId !== null) clearTimeout(timeoutId);
  }
}

function isNodeRuntime(): boolean {
  return (
    typeof process !== 'undefined' &&
    typeof process.versions === 'object' &&
    typeof process.versions?.node === 'string'
  );
}

/**
 * Unified UV-atlas client.
 * Prefers the native Rust binary (in Node, unless `preferBinary === false`),
 * then `POST <baseUrl>/api/uv-atlas` (when `baseUrl` is provided),
 * and falls back to the pure-TS deterministic generator (unless `allowLocalFallback === false`).
 */
export async function generateUvAtlas(
  input: UvMeshInput,
  config: UvAtlasConfig = {},
  options: UvClientOptions = {},
): Promise<UvAtlasResult> {
  const preferBinary = options.preferBinary !== false;
  const allowLocalFallback = options.allowLocalFallback !== false;

  if (preferBinary && isNodeRuntime()) {
    try {
      return await generateUvAtlasViaBinary(input, config, options.binary);
    } catch (err) {
      if (!options.baseUrl && !allowLocalFallback) throw err;
    }
  }

  if (options.baseUrl) {
    try {
      return await generateUvAtlasViaApi(input, config, {
        baseUrl: options.baseUrl,
        ...(options.api ?? {}),
      });
    } catch (err) {
      if (!allowLocalFallback) throw err;
    }
  }

  if (!allowLocalFallback) {
    throw new Error('No UV-atlas backend succeeded and allowLocalFallback is false.');
  }
  return generateUvAtlasLocal(input, config);
}
