/**
 * Structural Three.js-compatible UV-atlas geometry adapter.
 * Zero dependency on `three` — operates on any `BufferGeometry`-shaped object.
 */

import {
  generateUvAtlas,
  generateUvAtlasLocal,
  type UvAtlasConfig,
  type UvAtlasResult,
  type UvAtlasStats,
  type UvClientOptions,
} from './uv-atlas-client.ts';

export type UvChannelName = 'uv' | 'uv1' | 'uv2' | 'uv3';

export interface BufferAttributeLike {
  array: ArrayLike<number>;
  itemSize: number;
  count: number;
  normalized?: boolean;
}

export interface ThreeBufferGeometryLike {
  attributes: Record<string, BufferAttributeLike>;
  index?: BufferAttributeLike | null;
}

export interface ApplyUvAtlasOptions {
  channel?: UvChannelName;
}

export interface ApplyUvAtlasOutput<T extends ThreeBufferGeometryLike> {
  geometry: T;
  stats: UvAtlasStats;
  generated: boolean;
  splitVertexCount: number;
  channel: UvChannelName;
}

export interface EnsureUvAtlasOptions extends UvAtlasConfig {
  channel?: UvChannelName;
  force?: boolean;
  client?: UvClientOptions;
}

function makeBufferAttribute(
  array: Float32Array | Uint16Array | Uint32Array,
  itemSize: number,
): BufferAttributeLike {
  return {
    array,
    itemSize,
    count: Math.floor(array.length / itemSize),
  };
}

function getIndices(geometry: ThreeBufferGeometryLike): number[] {
  if (geometry.index && geometry.index.array.length > 0) {
    const out = new Array<number>(geometry.index.array.length);
    for (let i = 0; i < geometry.index.array.length; i++) {
      out[i] = geometry.index.array[i] ?? 0;
    }
    return out;
  }
  const pos = geometry.attributes.position;
  if (!pos) return [];
  const count = pos.count || Math.floor(pos.array.length / pos.itemSize);
  const out = new Array<number>(count);
  for (let i = 0; i < count; i++) out[i] = i;
  return out;
}

function extractVec3Array(attr: BufferAttributeLike | undefined): number[] {
  if (!attr || attr.itemSize < 3) return [];
  const count = attr.count || Math.floor(attr.array.length / attr.itemSize);
  const out = new Array<number>(count * 3);
  for (let i = 0; i < count; i++) {
    out[i * 3] = attr.array[i * attr.itemSize] ?? 0;
    out[i * 3 + 1] = attr.array[i * attr.itemSize + 1] ?? 0;
    out[i * 3 + 2] = attr.array[i * attr.itemSize + 2] ?? 0;
  }
  return out;
}

/**
 * Checks whether a geometry already has valid, non-degenerate UVs on `channel`.
 * Detects missing attributes, wrong `itemSize`, NaN/Infinity values, and collapsed
 * zero-area UV layouts (e.g. all `[0, 0]`).
 */
export function hasUsableUvs(
  geometry: ThreeBufferGeometryLike,
  channel: UvChannelName = 'uv',
): boolean {
  const attr = geometry.attributes[channel];
  if (!attr || attr.itemSize !== 2) return false;
  const vertCount = attr.count || Math.floor(attr.array.length / 2);
  const pos = geometry.attributes.position;
  const posCount = pos ? pos.count || Math.floor(pos.array.length / pos.itemSize) : 0;
  if (vertCount === 0 || (posCount > 0 && vertCount < posCount)) return false;

  for (let i = 0; i < vertCount * 2; i++) {
    const v = attr.array[i];
    if (typeof v !== 'number' || !Number.isFinite(v)) return false;
  }

  const indices = getIndices(geometry);
  if (indices.length < 3) return false;

  let totalArea = 0;
  for (let i = 0; i + 2 < indices.length; i += 3) {
    const a = indices[i] ?? 0;
    const b = indices[i + 1] ?? 0;
    const c = indices[i + 2] ?? 0;
    if (a >= vertCount || b >= vertCount || c >= vertCount) return false;
    const ax = attr.array[a * 2] ?? 0;
    const ay = attr.array[a * 2 + 1] ?? 0;
    const bx = attr.array[b * 2] ?? 0;
    const by = attr.array[b * 2 + 1] ?? 0;
    const cx = attr.array[c * 2] ?? 0;
    const cy = attr.array[c * 2 + 1] ?? 0;
    totalArea += Math.abs((bx - ax) * (cy - ay) - (cx - ax) * (by - ay)) * 0.5;
  }

  return totalArea > 1e-8;
}

/**
 * Applies a `UvAtlasResult` to a geometry, splitting vertices **only** at UV seam
 * boundaries while preserving `position`, `normal`, `color`, and any custom attributes.
 */
export function applyUvAtlasToGeometry<T extends ThreeBufferGeometryLike>(
  geometry: T,
  atlas: UvAtlasResult,
  options: ApplyUvAtlasOptions = {},
): ApplyUvAtlasOutput<T> {
  const channel: UvChannelName = options.channel ?? 'uv';
  const indices = getIndices(geometry);
  const posAttr = geometry.attributes.position;
  const origVertCount = posAttr
    ? posAttr.count || Math.floor(posAttr.array.length / posAttr.itemSize)
    : 0;
  const faceCount = Math.min(Math.floor(indices.length / 3), atlas.face_uvs.length);

  // Pair key "(origVertIndex:uvIndex)" -> new vertex index
  const pairToNewIdx = new Map<string, number>();
  const newToOrigVert: number[] = [];
  const newToUvIdx: number[] = [];
  const newIndices: number[] = new Array(faceCount * 3);

  for (let f = 0; f < faceCount; f++) {
    const faceUv = atlas.face_uvs[f]!;
    for (let k = 0; k < 3; k++) {
      const origV = indices[f * 3 + k] ?? 0;
      const uvIdx = faceUv[k] ?? 0;
      const key = `${origV}:${uvIdx}`;
      let ni = pairToNewIdx.get(key);
      if (ni === undefined) {
        ni = newToOrigVert.length;
        pairToNewIdx.set(key, ni);
        newToOrigVert.push(origV);
        newToUvIdx.push(uvIdx);
      }
      newIndices[f * 3 + k] = ni;
    }
  }

  const finalVertCount = newToOrigVert.length;
  const newAttributes: Record<string, BufferAttributeLike> = {};

  for (const [name, attr] of Object.entries(geometry.attributes)) {
    if (name === channel) continue;
    const itemSize = attr.itemSize;
    const dst = new Float32Array(finalVertCount * itemSize);
    for (let ni = 0; ni < finalVertCount; ni++) {
      const origV = newToOrigVert[ni]!;
      const srcBase = origV * itemSize;
      const dstBase = ni * itemSize;
      for (let c = 0; c < itemSize; c++) {
        dst[dstBase + c] = attr.array[srcBase + c] ?? 0;
      }
    }
    const copy: BufferAttributeLike = makeBufferAttribute(dst, itemSize);
    if (attr.normalized !== undefined) copy.normalized = attr.normalized;
    newAttributes[name] = copy;
  }

  const uvArray = new Float32Array(finalVertCount * 2);
  for (let ni = 0; ni < finalVertCount; ni++) {
    const uvIdx = newToUvIdx[ni]!;
    const uv = atlas.uvs[uvIdx] ?? [0, 0];
    uvArray[ni * 2] = uv[0];
    uvArray[ni * 2 + 1] = uv[1];
  }
  newAttributes[channel] = makeBufferAttribute(uvArray, 2);

  const indexArray =
    finalVertCount > 65535 ? new Uint32Array(newIndices) : new Uint16Array(newIndices);

  const nextGeometry: T = {
    ...geometry,
    attributes: newAttributes,
    index: makeBufferAttribute(indexArray, 1),
  };

  return {
    geometry: nextGeometry,
    stats: atlas.atlas_stats,
    generated: true,
    splitVertexCount: Math.max(0, finalVertCount - origVertCount),
    channel,
  };
}

/**
 * Synchronous helper that checks `hasUsableUvs` and generates a UV atlas using
 * the pure-TS local pipeline when missing/degenerate or when `force: true`.
 */
export function ensureGeometryUvAtlasLocal<T extends ThreeBufferGeometryLike>(
  geometry: T,
  options: Omit<EnsureUvAtlasOptions, 'client'> = {},
): ApplyUvAtlasOutput<T> & { stats: UvAtlasStats | null } {
  const channel: UvChannelName = options.channel ?? 'uv';
  if (!options.force && hasUsableUvs(geometry, channel)) {
    return {
      geometry,
      stats: {
        chart_count: 0,
        fill_rate: 0,
        max_stretch: 1,
        flipped_triangles: 0,
        seam_length: 0,
        runtime_ms: 0,
        warnings: [],
      },
      generated: false,
      splitVertexCount: 0,
      channel,
    };
  }

  const positions = extractVec3Array(geometry.attributes.position);
  const normals = extractVec3Array(geometry.attributes.normal);
  const indices = getIndices(geometry);

  const atlas = generateUvAtlasLocal(
    {
      positions,
      indices,
      ...(normals.length > 0 ? { normals } : {}),
    },
    {
      preset: options.preset,
      margin_px: options.margin_px,
      resolution: options.resolution,
      front_axis: options.front_axis,
      weld_positions: options.weld_positions,
      compact_output: options.compact_output,
    },
  );
  return applyUvAtlasToGeometry(geometry, atlas, { channel });
}

/**
 * Async helper that checks `hasUsableUvs` and invokes the unified UV-atlas client
 * (native Rust binary -> HTTP `/api/uv-atlas` -> pure-TS local fallback) when needed.
 */
export async function ensureGeometryUvAtlas<T extends ThreeBufferGeometryLike>(
  geometry: T,
  options: EnsureUvAtlasOptions = {},
): Promise<ApplyUvAtlasOutput<T>> {
  const channel: UvChannelName = options.channel ?? 'uv';
  if (!options.force && hasUsableUvs(geometry, channel)) {
    return {
      geometry,
      stats: {
        chart_count: 0,
        fill_rate: 0,
        max_stretch: 1,
        flipped_triangles: 0,
        seam_length: 0,
        runtime_ms: 0,
        warnings: [],
      },
      generated: false,
      splitVertexCount: 0,
      channel,
    };
  }

  const positions = extractVec3Array(geometry.attributes.position);
  const normals = extractVec3Array(geometry.attributes.normal);
  const indices = getIndices(geometry);

  const atlas = await generateUvAtlas(
    {
      positions,
      indices,
      ...(normals.length > 0 ? { normals } : {}),
    },
    {
      preset: options.preset,
      margin_px: options.margin_px,
      resolution: options.resolution,
      front_axis: options.front_axis,
      weld_positions: options.weld_positions,
      compact_output: options.compact_output,
    },
    options.client,
  );
  return applyUvAtlasToGeometry(geometry, atlas, { channel });
}
