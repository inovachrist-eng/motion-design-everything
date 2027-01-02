import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js';
import { describe, expect, it } from 'vitest';
import { familyOf, FOR_A_FILM } from './families.ts';
import { createMotionStudioMcpServer } from './index.ts';
import { runUvAtlas } from './workspace-tools.ts';

function makeCube(): { positions: [number, number, number][]; indices: number[] } {
  const positions: [number, number, number][] = [
    [-1, -1, -1], [1, -1, -1], [1, 1, -1], [-1, 1, -1],
    [-1, -1, 1], [1, -1, 1], [1, 1, 1], [-1, 1, 1],
  ];
  const indices = [
    0, 2, 1, 0, 3, 2,
    4, 5, 6, 4, 6, 7,
    0, 1, 5, 0, 5, 4,
    2, 3, 7, 2, 7, 6,
    0, 4, 7, 0, 7, 3,
    1, 2, 6, 1, 6, 5,
  ];
  return { positions, indices };
}

function makeCylinder(segments = 16): { positions: [number, number, number][]; indices: number[] } {
  const positions: [number, number, number][] = [];
  const indices: number[] = [];
  for (let i = 0; i < segments; i++) {
    const a = (i / segments) * Math.PI * 2;
    positions.push([Math.cos(a), -1, Math.sin(a)]);
    positions.push([Math.cos(a), 1, Math.sin(a)]);
  }
  const botCenter = positions.length;
  positions.push([0, -1, 0]);
  const topCenter = positions.length;
  positions.push([0, 1, 0]);

  for (let i = 0; i < segments; i++) {
    const next = (i + 1) % segments;
    const b0 = i * 2;
    const t0 = i * 2 + 1;
    const b1 = next * 2;
    const t1 = next * 2 + 1;
    indices.push(b0, b1, t1, b0, t1, t0);
    indices.push(botCenter, b1, b0);
    indices.push(topCenter, t0, t1);
  }
  return { positions, indices };
}

describe('uv_atlas MCP tool', () => {
  it('is exposed in full mode and classified under Scene 3D outside FOR_A_FILM', async () => {
    expect(familyOf('uv_atlas')).toBe('Scene 3D');
    expect(FOR_A_FILM.test('uv_atlas')).toBe(false);
    const server = createMotionStudioMcpServer();
    const client = new Client({ name: 'test', version: '1.0.0' });
    const [a, b] = InMemoryTransport.createLinkedPair();
    await Promise.all([server.connect(a), client.connect(b)]);
    try {
      const names = (await client.listTools()).tools.map((t) => t.name);
      expect(names).toContain('uv_atlas');
    } finally {
      await client.close();
    }
  });

  it('unwraps a cube mesh and writes valid outputPath JSON', async () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'uv-atlas-cube-'));
    const outputPath = path.join(tmp, 'cube-uv.json');
    try {
      const cube = makeCube();
      const res = await runUvAtlas({ ...cube, preset: 'balanced', outputPath });
      expect(res.chartCount).toBeGreaterThanOrEqual(1);
      expect(res.fillRate).toBeGreaterThan(0);
      expect(res.flippedTriangles).toBe(0);
      expect(res.faceCount).toBe(12);
      expect(res.uvCount).toBeGreaterThanOrEqual(8);
      expect(res.outputPath).toBe(outputPath);

      const saved = JSON.parse(fs.readFileSync(outputPath, 'utf8')) as {
        uvs: [number, number][];
        face_uvs: [number, number, number][];
        atlas_stats: { chart_count: number; fill_rate: number; flipped_triangles: number };
      };
      expect(saved.uvs.length).toBe(res.uvCount);
      expect(saved.face_uvs.length).toBe(12);
      expect(saved.atlas_stats.chart_count).toBe(res.chartCount);
      expect(saved.atlas_stats.fill_rate).toBeGreaterThan(0);
      expect(saved.atlas_stats.flipped_triangles).toBe(0);
    } finally {
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });

  it('unwraps a cylinder mesh with zero flipped triangles', async () => {
    const cyl = makeCylinder(16);
    const res = await runUvAtlas({ ...cyl, preset: 'compact', resolution: 512, marginPx: 2 });
    expect(res.chartCount).toBeGreaterThanOrEqual(1);
    expect(res.fillRate).toBeGreaterThan(0);
    expect(res.flippedTriangles).toBe(0);
    expect(res.faceCount).toBe(64);
    expect(res.uvCount).toBeGreaterThan(0);
  });
});
