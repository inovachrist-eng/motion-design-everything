import { describe, expect, it } from 'vitest';
import { familyOf, FOR_A_FILM } from './families.ts';
import {
  runListProceduralPrimitives,
  runSceneProof,
  runValidatePhysicsBudget,
} from './workspace-tools.ts';

describe('0.7.8 scene-proof, procedural-world, and physics MCP tools', () => {
  it('classifies all 3 tools under family Scene 3D and keeps them out of FOR_A_FILM light mode', () => {
    for (const tool of [
      'mde_verify_scene_proof',
      'mde_list_procedural_primitives',
      'mde_validate_physics_budget',
    ]) {
      expect(familyOf(tool)).toBe('Scene 3D');
      expect(FOR_A_FILM.test(tool)).toBe(false);
    }
  });

  it('runs ms-scene-proof directly and via inline MDSL compilation', async () => {
    const direct = await runSceneProof({
      sceneId: 'hero-shot',
      width: 1280,
      height: 720,
      frames: 12,
      samplesPerPixel: 8,
      triangleCount: 2500,
      seed: 42,
      shutterActive: true,
    });
    expect(direct.ok).toBe(true);
    expect(direct.schemaVersion).toBe(1);
    expect(direct.digestSha256).toMatch(/^[0-9a-f]{64}$/);
    expect(direct.estimatedWork).toBeGreaterThan(0);
    expect(direct.violations).toEqual([]);

    const fromMdsl = await runSceneProof({
      mdsl: `
mde 5
title "Proof MDSL"

scene hero "Hero" 2s {
  narrationMode silent
  layer scene-3d {
    ground studio
    proof {
      seed 42
      maxTriangles 10000
      maxSamples 64
      maxFrames 120
      samples 8
    }
    object box {
      autoUv true
    }
  }
}
`,
      frames: 10,
    });
    expect(fromMdsl.ok).toBe(true);
    expect(fromMdsl.digestSha256).toMatch(/^[0-9a-f]{64}$/);
    expect(fromMdsl.violations).toEqual([]);
  });

  it('lists procedural primitives via ms-procedural-world --list', async () => {
    const catalog = await runListProceduralPrimitives();
    expect(catalog.schema_version).toBe(1);
    expect(Array.isArray(catalog.fields)).toBe(true);
    expect(Array.isArray(catalog.sdf_primitives)).toBe(true);
    expect(Array.isArray(catalog.bsdf_presets)).toBe(true);
    expect((catalog.sdf_primitives as unknown[]).length).toBeGreaterThanOrEqual(7);
  });

  it('validates physics budget via ms-physics --budget', async () => {
    const report = await runValidatePhysicsBudget({
      cloth: {
        cols: 16,
        rows: 16,
        width: 1.0,
        height: 1.0,
        preset: 'Silk',
        substeps: 4,
        seed: 7,
        pin_top_row: true,
      },
      strand: {
        strand_count: 8,
        segments_per_strand: 10,
        length: 0.4,
        preset: 'Hair',
        substeps: 2,
        seed: 9,
        pin_roots: true,
      },
      fluid: {
        cells: [16, 16, 16],
        cell_size: 0.1,
        origin: [0, 0, 0],
        sides: ['Wall', 'Wall', 'Wall', 'Open', 'Wall', 'Wall'],
        substeps: 1,
        seed: 3,
      },
      frames: 24,
      fps: 24,
      maxMemoryMb: 256,
      maxCpuMs: 60_000,
    });
    expect(report.ok).toBe(true);
    expect(typeof report.estimated_memory_bytes).toBe('number');
    expect(typeof report.estimated_total_ms).toBe('number');
    expect(Array.isArray(report.violations)).toBe(true);
    expect((report.violations as unknown[]).length).toBe(0);
  });
});
