import type { SceneComposition } from './scene-graph.ts';

export type ConstraintLayoutSpec =
  | {
      type: 'split';
      left: { elementId: string; widthPct?: number };
      right: { elementId: string; widthPct?: number };
      gap?: number;
      padding?: number;
    }
  | {
      type: 'stack';
      direction: 'vertical' | 'horizontal';
      elementIds: string[];
      gap?: number;
      padding?: number;
    }
  | {
      type: 'grid';
      columns: number;
      elementIds: string[];
      gap?: number;
      padding?: number;
    }
  | {
      type: 'overlay';
      elementIds: string[];
      padding?: number;
    };

/**
 * Pure Constraints Engine: computes exact pixel coordinates & sizes for elements
 * on any canvas (16:9, 9:16, 1:1) so AI agents express spatial intent instead of manual pixels.
 */
export function resolveConstraints(
  rawComp: SceneComposition,
  layout: ConstraintLayoutSpec,
): SceneComposition {
  const comp = structuredClone(rawComp);
  const W = comp.width ?? 1920;
  const H = comp.height ?? 1080;
  const byId = new Map(comp.elements.map((e) => [e.id, e]));

  const setBox = (id: string, x: number, y: number, width: number, height: number) => {
    const el = byId.get(id);
    if (!el) return;
    el.transform = {
      ...(el.transform || {}),
      x: Math.round(x),
      y: Math.round(y),
      width: Math.round(width),
      height: Math.round(height),
    };
  };

  const pad = layout.padding ?? 80;
  const innerW = Math.max(100, W - pad * 2);
  const innerH = Math.max(100, H - pad * 2);

  if (layout.type === 'split') {
    const gap = layout.gap ?? 40;
    const leftPct = Math.min(80, Math.max(20, layout.left.widthPct ?? 48)) / 100;
    const leftW = (innerW - gap) * leftPct;
    const rightW = innerW - gap - leftW;
    setBox(layout.left.elementId, pad, pad, leftW, innerH);
    setBox(layout.right.elementId, pad + leftW + gap, pad, rightW, innerH);
  } else if (layout.type === 'stack') {
    const gap = layout.gap ?? 28;
    const n = Math.max(1, layout.elementIds.length);
    if (layout.direction === 'vertical') {
      const itemH = (innerH - gap * (n - 1)) / n;
      layout.elementIds.forEach((id, i) => setBox(id, pad, pad + i * (itemH + gap), innerW, itemH));
    } else {
      const itemW = (innerW - gap * (n - 1)) / n;
      layout.elementIds.forEach((id, i) => setBox(id, pad + i * (itemW + gap), pad, itemW, innerH));
    }
  } else if (layout.type === 'grid') {
    const gap = layout.gap ?? 28;
    const cols = Math.max(1, layout.columns);
    const rows = Math.max(1, Math.ceil(layout.elementIds.length / cols));
    const cellW = (innerW - gap * (cols - 1)) / cols;
    const cellH = (innerH - gap * (rows - 1)) / rows;
    layout.elementIds.forEach((id, i) => {
      const c = i % cols;
      const r = Math.floor(i / cols);
      setBox(id, pad + c * (cellW + gap), pad + r * (cellH + gap), cellW, cellH);
    });
  } else if (layout.type === 'overlay') {
    layout.elementIds.forEach((id) => setBox(id, pad, pad, innerW, innerH));
  }

  return comp;
}
