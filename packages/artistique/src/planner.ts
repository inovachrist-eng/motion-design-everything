/**
 * MDE v7 Execution Planner, Pre-Render Cost/Memory Estimator & Segmented Render Journal (Part 7 & Part 8).
 * Enables resilient 30–60 minute documentary renders with chapter segmentation and `--resume`.
 */
import fs from 'node:fs';
import path from 'node:path';
import { getComponentManifest } from './component-manifest.ts';
import type { MdeIrProject } from './ir.ts';

export interface RenderSegmentPlan {
  segmentId: string;
  chapterKey: string;
  sceneKeys: string[];
  cacheHashes: string[];
  startFrame: number;
  endFrame: number;
  durationSec: number;
  estimatedPeakRamMb: number;
  estimatedDiskMb: number;
}

export interface FeasibilityReport {
  ok: boolean;
  totalScenes: number;
  totalFrames: number;
  totalDurationSec: number;
  estimatedDomNodesTotal: number;
  estimatedMaxSceneDomNodes: number;
  videoSceneCount: number;
  webglSceneCount: number;
  wasmSceneCount: number;
  estimatedPeakRamMb: number;
  estimatedCacheDiskMb: number;
  recommendedWorkerRecycleEvery: number;
  segmentCount: number;
  segments: RenderSegmentPlan[];
  warnings: string[];
}

export interface RenderJournal {
  schema: 'mde/render-journal/1';
  projectTitle: string;
  fps: number;
  completedScenes: Record<string, { cacheHash: string; mp4Path: string; completedAt: string }>;
  completedSegments: Record<string, { mp4Path: string; completedAt: string }>;
  updatedAt: string;
}

export function analyzeFeasibilityAndPlan(
  ir: MdeIrProject,
  opts: { maxScenesPerSegment?: number; maxRamMb?: number } = {},
): FeasibilityReport {
  const maxPerSeg = Math.max(1, opts.maxScenesPerSegment ?? 10);
  const maxRamMb = opts.maxRamMb ?? 1200;
  let estimatedDomNodesTotal = 0;
  let estimatedMaxSceneDomNodes = 0;
  let videoSceneCount = 0;
  let webglSceneCount = 0;
  let wasmSceneCount = 0;

  // Group scenes by chapterKey first, then slice into <= maxPerSeg chunks
  const chapterGroups: Array<{ chapterKey: string; scenes: typeof ir.scenes }> = [];
  for (const sc of ir.scenes) {
    const last = chapterGroups[chapterGroups.length - 1];
    if (last && last.chapterKey === sc.chapterKey) {
      last.scenes.push(sc);
    } else {
      chapterGroups.push({ chapterKey: sc.chapterKey, scenes: [sc] });
    }
  }

  const segments: RenderSegmentPlan[] = [];
  for (const grp of chapterGroups) {
    for (let i = 0; i < grp.scenes.length; i += maxPerSeg) {
      const slice = grp.scenes.slice(i, i + maxPerSeg);
      let segRam = 220; // Chrome worker baseline
      for (const s of slice) {
        const manifest = getComponentManifest(s.layout);
        const nodes =
          (manifest?.costProfile.baseDomNodes ?? 24) +
          (s.rawScene.composition?.elements?.length ?? 2) * (manifest?.costProfile.perItemDomNodes ?? 4);
        estimatedDomNodesTotal += nodes;
        if (nodes > estimatedMaxSceneDomNodes) estimatedMaxSceneDomNodes = nodes;
        if (manifest?.costProfile.usesVideo) {
          videoSceneCount += 1;
          segRam += 35;
        }
        if (manifest?.costProfile.usesWebgl) {
          webglSceneCount += 1;
          segRam += 45;
        }
        if (manifest?.costProfile.usesWasm) {
          wasmSceneCount += 1;
          segRam += 60;
        }
      }
      const startFrame = slice[0].timelineStartFrame;
      const endFrame = slice[slice.length - 1].timelineEndFrame;
      const durationSec = Number(((endFrame - startFrame) / ir.fps).toFixed(3));
      segments.push({
        segmentId: `seg-${String(segments.length + 1).padStart(3, '0')}`,
        chapterKey: grp.chapterKey,
        sceneKeys: slice.map((s) => s.key),
        cacheHashes: slice.map((s) => s.cacheHash),
        startFrame,
        endFrame,
        durationSec,
        estimatedPeakRamMb: Math.min(780, segRam),
        estimatedDiskMb: Number((durationSec * 0.48).toFixed(1)),
      });
    }
  }

  const estimatedPeakRamMb = segments.reduce((m, s) => Math.max(m, s.estimatedPeakRamMb), 240);
  const estimatedCacheDiskMb = Number((ir.totalDurationSec * 0.85).toFixed(1));
  const warnings: string[] = [];
  if (estimatedPeakRamMb > maxRamMb) {
    warnings.push(`Estimated peak RAM (${estimatedPeakRamMb} MB) exceeds soft budget (${maxRamMb} MB).`);
  }
  if (ir.totalDurationSec >= 1800) {
    warnings.push('Long-form project (>= 30 min): enable segmented rendering and --resume journal.');
  }

  return {
    ok: true,
    totalScenes: ir.scenes.length,
    totalFrames: ir.totalFrames,
    totalDurationSec: ir.totalDurationSec,
    estimatedDomNodesTotal,
    estimatedMaxSceneDomNodes,
    videoSceneCount,
    webglSceneCount,
    wasmSceneCount,
    estimatedPeakRamMb,
    estimatedCacheDiskMb,
    recommendedWorkerRecycleEvery: 20,
    segmentCount: segments.length,
    segments,
    warnings,
  };
}

export function createEmptyRenderJournal(ir: MdeIrProject): RenderJournal {
  return {
    schema: 'mde/render-journal/1',
    projectTitle: ir.title,
    fps: ir.fps,
    completedScenes: {},
    completedSegments: {},
    updatedAt: new Date().toISOString(),
  };
}

export function loadRenderJournal(journalPath: string, ir: MdeIrProject): RenderJournal {
  if (!fs.existsSync(journalPath)) return createEmptyRenderJournal(ir);
  try {
    const parsed = JSON.parse(fs.readFileSync(journalPath, 'utf8')) as RenderJournal;
    if (parsed.schema === 'mde/render-journal/1' && parsed.fps === ir.fps) return parsed;
  } catch {
    // ignore corrupt journal and start fresh
  }
  return createEmptyRenderJournal(ir);
}

export function saveRenderJournal(journalPath: string, journal: RenderJournal): void {
  journal.updatedAt = new Date().toISOString();
  fs.mkdirSync(path.dirname(journalPath), { recursive: true });
  const tmp = `${journalPath}.tmp`;
  fs.writeFileSync(tmp, JSON.stringify(journal, null, 2), 'utf8');
  fs.renameSync(tmp, journalPath);
}

export function filterPendingSegments(
  plan: FeasibilityReport,
  journal: RenderJournal,
): RenderSegmentPlan[] {
  return plan.segments.filter((seg) => {
    const rec = journal.completedSegments[seg.segmentId];
    if (rec && fs.existsSync(rec.mp4Path)) return false;
    return seg.sceneKeys.some((sk, idx) => {
      const sRec = journal.completedScenes[sk];
      return !sRec || sRec.cacheHash !== seg.cacheHashes[idx] || !fs.existsSync(sRec.mp4Path);
    });
  });
}
