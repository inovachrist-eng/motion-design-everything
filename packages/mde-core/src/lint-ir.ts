import type { Diagnostics } from './diagnostics.ts';
import type { CameraPose, IrProject } from './ir.ts';
import { evalTrack } from './ir.ts';
import { STAGE } from './layout.ts';
import { lint, type LintInput, type LintObject, type Shares } from './lint.ts';
import type { ProfileName } from './rules.ts';
import { secToTick, type Tick } from './ticks.ts';

const GROW = secToTick(0.45);

export function lintInputOf(ir: IrProject): LintInput {
  const input: LintInput = { profile: ir.profile as ProfileName, total: ir.totalTicks, scenes: [], beats: [], objects: [], moves: [] };
  for (const seq of ir.sequences) {
    seq.scenes.forEach((scene, i) => {
      const crosses = seq.moves.some((m) => m.start <= scene.start + GROW && m.end >= scene.start && seq.objects.find((o) => o.key === m.from)!.sceneKey !== scene.key && seq.objects.find((o) => o.key === m.to.split('.')[0])!.sceneKey === scene.key);
      const tracked = seq.cameraMoves.some((m) => m.beatKey === scene.beats[0]!.key && m.sceneKey === scene.key && m.mode === 'track' && m.end > m.start);
      input.scenes.push({ key: scene.key, sequenceKey: seq.key, linkedToPrevious: i > 0 && (crosses || tracked) });
      for (const b of scene.beats) input.beats.push({ key: b.key, sceneKey: scene.key, actKey: seq.actKey, function: b.function, framing: b.framing, start: b.start, end: b.end });
    });
    for (const o of seq.objects) {
      const box = o.box[0]!.value;
      const { enter, settled, exitStart, exit } = o.life;
      const p = o.props as { purpose?: string; value?: number; readsFrom?: string };
      const chart = p.readsFrom ? seq.objects.find((x) => x.key === p.readsFrom) : undefined;
      const readable = chart !== undefined && chart.register === 'editorial' && chart.life.enter <= enter;
      const changes: [Tick, Tick][] = [[enter, settled], ...Object.values(o.slotEnter).map((t): [Tick, Tick] => [t, Math.min(t + GROW, exit)])];
      if (exitStart < exit) changes.push([exitStart, exit]);
      if (o.kind === 'clip') changes.push([enter, exit]);
      const entry: LintObject = {
        key: o.key, sceneKey: o.sceneKey, kind: o.kind, register: o.register, place: o.place, enter, exit,
        area: (box.w * box.h) / (STAGE.w * STAGE.h), changes,
      };
      if (o.register === 'spatial3d') {
        entry.purpose = p.purpose;
        entry.dataWithout2d = (p.purpose === 'data-to-world' || p.value !== undefined) && !readable;
      }
      input.objects.push(entry);
    }
    for (const m of seq.cameraMoves) {
      // The key placed at a move's end is the pose it reaches.
      const a = evalTrack<CameraPose>(seq.camera, m.start);
      const b = evalTrack<CameraPose>(seq.camera, m.end);
      input.moves.push({ sceneKey: m.sceneKey, start: m.start, end: m.end, motivated: m.motivated, delta: { x: (b.cx - a.cx) / STAGE.w, y: (b.cy - a.cy) / STAGE.h, zoom: Math.log(b.zoom / a.zoom), roll: 0 } });
    }
  }
  return input;
}

export const lintIr = (ir: IrProject, out: Diagnostics): Shares => lint(lintInputOf(ir), out);
