import { describe, expect, it } from 'vitest';
import {
  applyUvAtlasToGeometry,
  ensureGeometryUvAtlas,
  ensureGeometryUvAtlasLocal,
  generateUvAtlasLocal,
  hasUsableUvs,
  type ThreeBufferGeometryLike,
} from '../index.ts';

function makeCubeGeometry(): ThreeBufferGeometryLike {
  // 8 shared corner vertices, 12 triangles (6 faces)
  const positions = new Float32Array([
    -1, -1, 1,
    1, -1, 1,
    1, 1, 1,
    -1, 1, 1,
    -1, -1, -1,
    1, -1, -1,
    1, 1, -1,
    -1, 1, -1,
  ]);
  const indices = new Uint16Array([
    0, 1, 2, 0, 2, 3, // front
    5, 4, 7, 5, 7, 6, // back
    1, 5, 6, 1, 6, 2, // right
    4, 0, 3, 4, 3, 7, // left
    3, 2, 6, 3, 6, 7, // top
    4, 5, 1, 4, 1, 0, // bottom
  ]);
  const colors = new Float32Array([
    1, 0, 0,
    0, 1, 0,
    0, 0, 1,
    1, 1, 0,
    1, 0, 1,
    0, 1, 1,
    1, 1, 1,
    0.5, 0.5, 0.5,
  ]);
  const customId = new Float32Array([0, 1, 2, 3, 4, 5, 6, 7]);
  return {
    attributes: {
      position: { array: positions, itemSize: 3, count: 8 },
      color: { array: colors, itemSize: 3, count: 8 },
      customId: { array: customId, itemSize: 1, count: 8 },
    },
    index: { array: indices, itemSize: 1, count: indices.length },
  };
}

function makeCylinderMesh(segments = 12): { positions: number[][]; indices: number[] } {
  const positions: number[][] = [];
  const indices: number[] = [];

  for (let i = 0; i < segments; i++) {
    const a = (i / segments) * Math.PI * 2;
    const x = Math.cos(a);
    const z = Math.sin(a);
    positions.push([x, -1, z]); // bottom ring: 2*i
    positions.push([x, 1, z]); // top ring: 2*i + 1
  }
  const bottomCenter = positions.length;
  positions.push([0, -1, 0]);
  const topCenter = positions.length;
  positions.push([0, 1, 0]);

  for (let i = 0; i < segments; i++) {
    const next = (i + 1) % segments;
    const b0 = i * 2;
    const t0 = i * 2 + 1;
    const b1 = next * 2;
    const t1 = next * 2 + 1;

    // Side quad
    indices.push(b0, b1, t1, b0, t1, t0);
    // Top cap
    indices.push(topCenter, t0, t1);
    // Bottom cap
    indices.push(bottomCenter, b1, b0);
  }

  return { positions, indices };
}

describe('uv-atlas local generator', () => {
  it('unwraps a cube into valid [0, 1]^2 charts with real stats', () => {
    const cube = makeCubeGeometry();
    const res = generateUvAtlasLocal(
      {
        positions: Array.from(cube.attributes.position!.array),
        indices: Array.from(cube.index!.array),
      },
      { preset: 'balanced', margin_px: 2, resolution: 512 },
    );

    expect(res.atlas_stats.chart_count).toBe(6);
    expect(res.face_uvs.length).toBe(12);
    expect(res.uvs.length).toBeGreaterThanOrEqual(24);
    expect(res.atlas_stats.fill_rate).toBeGreaterThan(0);
    expect(res.atlas_stats.fill_rate).toBeLessThanOrEqual(1);
    expect(res.atlas_stats.seam_length).toBeGreaterThan(0);
    expect(res.atlas_stats.flipped_triangles).toBe(0);

    for (const [u, v] of res.uvs) {
      expect(Number.isFinite(u)).toBe(true);
      expect(Number.isFinite(v)).toBe(true);
      expect(u).toBeGreaterThanOrEqual(0);
      expect(u).toBeLessThanOrEqual(1);
      expect(v).toBeGreaterThanOrEqual(0);
      expect(v).toBeLessThanOrEqual(1);
    }
  });

  it('unwraps a cylinder across all presets deterministically', () => {
    const cyl = makeCylinderMesh(12);
    const balancedA = generateUvAtlasLocal(cyl, { preset: 'balanced' });
    const balancedB = generateUvAtlasLocal(cyl, { preset: 'balanced' });
    const fewer = generateUvAtlasLocal(cyl, { preset: 'fewer-islands' });
    const lowStretch = generateUvAtlasLocal(cyl, { preset: 'low-stretch' });
    const compact = generateUvAtlasLocal(cyl, { preset: 'compact' });

    expect(balancedA.uvs).toEqual(balancedB.uvs);
    expect(balancedA.face_uvs).toEqual(balancedB.face_uvs);
    expect(fewer.atlas_stats.chart_count).toBeLessThanOrEqual(lowStretch.atlas_stats.chart_count);
    expect(compact.atlas_stats.fill_rate).toBeGreaterThan(0);
  });

  it('respects forced_seams and face_groups', () => {
    const positions: number[][] = [
      [0, 0, 0],
      [1, 0, 0],
      [1, 1, 0],
      [0, 1, 0],
    ];
    const indices = [0, 1, 2, 0, 2, 3];

    const merged = generateUvAtlasLocal({ positions, indices }, { preset: 'balanced' });
    const splitBySeam = generateUvAtlasLocal({ positions, indices, forced_seams: [[0, 2]] });
    const splitByGroup = generateUvAtlasLocal({ positions, indices, face_groups: [0, 1] });

    expect(merged.atlas_stats.chart_count).toBe(1);
    expect(splitBySeam.atlas_stats.chart_count).toBe(2);
    expect(splitByGroup.atlas_stats.chart_count).toBe(2);
  });
});

describe('three-uv-adapter', () => {
  it('detects missing, all-zero, NaN, and valid UVs via hasUsableUvs', () => {
    const missing = makeCubeGeometry();
    expect(hasUsableUvs(missing)).toBe(false);

    const allZero = makeCubeGeometry();
    allZero.attributes.uv = { array: new Float32Array(16), itemSize: 2, count: 8 };
    expect(hasUsableUvs(allZero)).toBe(false);

    const hasNaN = makeCubeGeometry();
    const nanArr = new Float32Array(16);
    nanArr[0] = Number.NaN;
    hasNaN.attributes.uv = { array: nanArr, itemSize: 2, count: 8 };
    expect(hasUsableUvs(hasNaN)).toBe(false);

    const valid = makeCubeGeometry();
    valid.attributes.uv = {
      array: new Float32Array([
        0, 0,
        1, 0,
        1, 1,
        0, 1,
        0, 0,
        1, 0,
        1, 1,
        0, 1,
      ]),
      itemSize: 2,
      count: 8,
    };
    expect(hasUsableUvs(valid)).toBe(true);
  });

  it('splits vertices only at seam boundaries and preserves all attributes', () => {
    const cube = makeCubeGeometry();
    const atlas = generateUvAtlasLocal(
      {
        positions: Array.from(cube.attributes.position!.array),
        indices: Array.from(cube.index!.array),
      },
      { preset: 'balanced' },
    );

    const applied = applyUvAtlasToGeometry(cube, atlas, { channel: 'uv2' });
    expect(applied.generated).toBe(true);
    expect(applied.channel).toBe('uv2');
    expect(applied.splitVertexCount).toBeGreaterThan(0);
    // 6 cube faces * 4 unique corners per face = 24 split vertices (8 original + 16 split)
    expect(applied.geometry.attributes.position!.count).toBe(24);
    expect(applied.geometry.attributes.color!.count).toBe(24);
    expect(applied.geometry.attributes.customId!.count).toBe(24);
    expect(applied.geometry.attributes.uv2!.count).toBe(24);
    expect(hasUsableUvs(applied.geometry, 'uv2')).toBe(true);
  });

  it('ensureGeometryUvAtlas generates UVs when missing and skips when valid unless forced', async () => {
    const cube = makeCubeGeometry();
    const first = await ensureGeometryUvAtlas(cube, {
      preset: 'balanced',
      client: { preferBinary: false, allowLocalFallback: true },
    });
    expect(first.generated).toBe(true);
    expect(hasUsableUvs(first.geometry, 'uv')).toBe(true);

    const second = await ensureGeometryUvAtlas(first.geometry, {
      preset: 'balanced',
      client: { preferBinary: false, allowLocalFallback: true },
    });
    expect(second.generated).toBe(false);

    const forced = ensureGeometryUvAtlasLocal(first.geometry, {
      preset: 'low-stretch',
      force: true,
    });
    expect(forced.generated).toBe(true);
    expect(hasUsableUvs(forced.geometry, 'uv')).toBe(true);
  });
});
