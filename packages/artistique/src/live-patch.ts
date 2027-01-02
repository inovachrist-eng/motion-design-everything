/**
 * Live Prop Patching Session indexed by stable `key` (MDE v7).
 * Enables O(1) prop/token updates returning a compact Float32Array [opacity, offsetY, scale]
 * without rebuilding HTML, Tailwind CSS, or the entire project.
 */
import { performance } from 'node:perf_hooks';
import type { MdeProjectSpec } from './types.ts';

export interface LivePatchResult {
  key: string;
  prop: string;
  dirtyCount: number;
  frameState: Float32Array; // [opacity, offsetY, scale]
  latencyMs: number;
}

export interface LivePropSession {
  keyCount: number;
  applyPatch: (key: string, prop: string, value: unknown, tSec?: number) => LivePatchResult;
  getNode: (key: string) => Record<string, unknown> | undefined;
}

function indexByKey(
  node: unknown,
  out: Map<string, Record<string, unknown>>,
): void {
  if (!node || typeof node !== 'object') return;
  if (Array.isArray(node)) {
    for (const item of node) indexByKey(item, out);
    return;
  }
  const obj = node as Record<string, unknown>;
  if (typeof obj.key === 'string' && obj.key.length > 0) {
    out.set(obj.key, obj);
  }
  for (const v of Object.values(obj)) {
    indexByKey(v, out);
  }
}

function cubicOut(p: number): number {
  const c = Math.max(0, Math.min(1, p));
  return 1 - Math.pow(1 - c, 3);
}

export function createLivePropSession(rawSpec: MdeProjectSpec): LivePropSession {
  const root = structuredClone(rawSpec);
  const index = new Map<string, Record<string, unknown>>();
  indexByKey(root, index);
  let dirtyCount = 0;

  return {
    keyCount: index.size,
    getNode: (key: string) => index.get(key),
    applyPatch: (key: string, prop: string, value: unknown, tSec = 1.0): LivePatchResult => {
      const t0 = performance.now();
      const target = index.get(key);
      if (!target) {
        throw new Error(`KEY_NOT_FOUND: No MDE element registered under key "${key}"`);
      }
      target[prop] = value;
      dirtyCount += 1;

      const dur = Math.max(1.5, Number(target.durationSec ?? 10));
      const maxStart = Math.max(0.18, dur * 0.48 - 0.42);
      const dt = Math.max(0, tSec - Math.min(0.2, maxStart));
      const p = Math.max(0, Math.min(1, dt / 0.42));
      const e = cubicOut(p);
      const settle = 1 + 0.012 * Math.sin(tSec * 0.55) * p;
      const frameState = new Float32Array([
        Math.max(0, Math.min(1, dt / 0.25)),
        (1 - e) * 22,
        (0.96 + 0.04 * e) * settle,
      ]);

      return {
        key,
        prop,
        dirtyCount,
        frameState,
        latencyMs: Number((performance.now() - t0).toFixed(4)),
      };
    },
  };
}
