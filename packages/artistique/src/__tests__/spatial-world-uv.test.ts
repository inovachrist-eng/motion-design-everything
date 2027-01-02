import { describe, expect, it } from 'vitest';
import {
  buildSpatialWorldRuntimeJs,
  ensureSpatialMeshUvs,
  renderSpatialWorldHtml,
  type SpatialMeshSpec,
} from '../spatial-world-3d.ts';
import type { ArtistiqueSceneSpec } from '../types.ts';

const UV_LESS_CUBE_POSITIONS = [
  -100, -100, 100,
  100, -100, 100,
  100, 100, 100,
  -100, 100, 100,
  -100, -100, -100,
  100, -100, -100,
  100, 100, -100,
  -100, 100, -100,
];

const UV_LESS_CUBE_INDICES = [
  0, 1, 2, 0, 2, 3,
  5, 4, 7, 5, 7, 6,
  1, 5, 6, 1, 6, 2,
  4, 0, 3, 4, 3, 7,
  3, 2, 6, 3, 6, 7,
  4, 5, 1, 4, 1, 0,
];

describe('spatial-world-3d UV-atlas integration', () => {
  it('auto-generates UVs, normals, and uvAtlasStats for a UV-less custom-mesh-3d', () => {
    const mesh: SpatialMeshSpec = {
      key: 'custom-cube',
      type: 'custom-mesh-3d',
      position: [0, 150, 0],
      enterSec: 0,
      autoUv: true,
      uvPreset: 'balanced',
      textureSrc: 'https://example.com/albedo.png',
      customMesh: {
        positions: UV_LESS_CUBE_POSITIONS,
        indices: UV_LESS_CUBE_INDICES,
      },
    };

    const prepared = ensureSpatialMeshUvs(mesh);
    expect(prepared.customMesh?.uvs?.length).toBeGreaterThan(0);
    expect(prepared.customMesh?.normals?.length).toBe(prepared.customMesh?.positions.length);
    expect(prepared.uvAtlasStats?.chart_count).toBe(6);
    expect(prepared.uvAtlasStats?.fill_rate).toBeGreaterThan(0);
    expect(prepared.uvAtlasStats?.flipped_triangles).toBe(0);
  });

  it('serializes generated UVs, textureSrc, and videoSrc into spatial-world HTML payload', () => {
    const scene: ArtistiqueSceneSpec = {
      id: 'sw-uv-test',
      layout: 'spatial-world',
      title: 'UV Atlas Test Scene',
      content: {
        zones: [
          {
            key: 'z1',
            kind: 'portal-chamber',
            startSec: 0,
            endSec: 6,
            fogHex: '#11151E',
            zenithHex: '#0B0F18',
            horizonHex: '#1B2232',
          },
        ],
        cameraWaypoints: [{ atSec: 0, eye: [0, 260, 920], target: [0, 150, 0], fovDeg: 48 }],
        meshes: [
          {
            key: 'textured-cube',
            type: 'custom-mesh-3d',
            position: [0, 150, 0],
            enterSec: 0,
            autoUv: true,
            textureSrc: 'https://example.com/poster.png',
            customMesh: {
              positions: UV_LESS_CUBE_POSITIONS,
              indices: UV_LESS_CUBE_INDICES,
            },
          },
          {
            key: 'video-cube',
            type: 'custom-mesh-3d',
            position: [260, 150, 0],
            enterSec: 0,
            autoUv: true,
            videoSrc: 'https://example.com/loop.mp4',
            customMesh: {
              positions: UV_LESS_CUBE_POSITIONS,
              indices: UV_LESS_CUBE_INDICES,
            },
          },
        ],
      },
    };

    const html = renderSpatialWorldHtml(scene, {
      canvasBg: '#11151E',
      darkBg: '#0B0F18',
      inkColor: '#FBF8F2',
      mutedColor: '#A0A8B8',
      accentHex: '#C83E2B',
      durationSec: 6,
    } as any);

    const match = html.match(/<script id="sw-world-data" type="application\/json">([\s\S]*?)<\/script>/);
    expect(match).not.toBeNull();
    const json = JSON.parse(match![1]!.replace(/&#39;/g, "'")) as { meshes: SpatialMeshSpec[] };

    expect(json.meshes).toHaveLength(2);
    expect(json.meshes[0]?.customMesh?.uvs?.length).toBeGreaterThan(0);
    expect(json.meshes[0]?.textureSrc).toBe('https://example.com/poster.png');
    expect(json.meshes[0]?.uvAtlasStats?.chart_count).toBe(6);
    expect(json.meshes[1]?.videoSrc).toBe('https://example.com/loop.mp4');
    expect(json.meshes[1]?.customMesh?.uvs?.length).toBeGreaterThan(0);
  });

  it('emits upgraded WebGL1 meshProg shader attributes and uniforms for UV textures', () => {
    const js = buildSpatialWorldRuntimeJs(6);
    expect(js).toContain('attribute vec3 a_pos, a_norm; attribute vec2 a_uv;');
    expect(js).toContain('varying vec2 v_uv;');
    expect(js).toContain('uniform float u_fogDens, u_alpha, u_glow, u_useTex;');
    expect(js).toContain('uniform sampler2D u_tex;');
    expect(js).toContain("m.type === 'custom-mesh-3d'");
    expect(js).toContain('_swGetCustomMeshBuf');
    expect(js).toContain('_swGetTex');
    expect(js).toContain('gl.drawElements(gl.TRIANGLES, buf.count, buf.type, 0);');
  });
});
