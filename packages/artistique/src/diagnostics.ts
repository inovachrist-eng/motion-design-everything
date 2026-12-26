/**
 * MDE v7 Structured Machine-Readable Diagnostics (Part 10).
 * Every validator, contract evaluator, feasibility estimator, and visual inspector
 * emits this exact schema so AI agents can patch surgically by key and jsonPath.
 */

export type DiagnosticSeverity = 'error' | 'warn' | 'info';

export type DiagnosticLayer =
  | 'syntax'
  | 'semantic'
  | 'temporal'
  | 'geometry'
  | 'resource'
  | 'capability'
  | 'contract'
  | 'feasibility'
  | 'visual';

export type DiagnosticCheckKind =
  | 'deterministic_blocking'
  | 'formal_invariant'
  | 'cost_estimate'
  | 'heuristic_quality'
  | 'visual_post_render';

export interface MdeDiagnostic {
  code: string;
  severity: DiagnosticSeverity;
  layer: DiagnosticLayer;
  checkKind: DiagnosticCheckKind;
  file: string;
  jsonPath: string;
  elementKey?: string;
  message: string;
  actual?: unknown;
  expected?: unknown;
  suggestedFix: string;
  affectedDependencies: string[];
}

export interface MdeValidationReport {
  ok: boolean;
  schemaVersion: string;
  sceneCount: number;
  errorCount: number;
  warnCount: number;
  infoCount: number;
  totalDurationSec: number;
  layerSummary: Record<DiagnosticLayer, { errors: number; warns: number }>;
  diagnostics: MdeDiagnostic[];
  /** Backward-compatible view for older CLI/MCP consumers reading `issues[]`. */
  issues: Array<{
    severity: 'error' | 'warn';
    code: string;
    sceneId?: string;
    message: string;
    suggestion: string;
    jsonPath?: string;
    elementKey?: string;
    expected?: unknown;
    actual?: unknown;
  }>;
}

export function createDiagnostic(input: MdeDiagnostic): MdeDiagnostic {
  return {
    code: input.code,
    severity: input.severity,
    layer: input.layer,
    checkKind: input.checkKind,
    file: input.file,
    jsonPath: input.jsonPath,
    ...(input.elementKey ? { elementKey: input.elementKey } : {}),
    message: input.message,
    ...(input.actual !== undefined ? { actual: input.actual } : {}),
    ...(input.expected !== undefined ? { expected: input.expected } : {}),
    suggestedFix: input.suggestedFix,
    affectedDependencies: input.affectedDependencies || [],
  };
}

export function buildValidationReport(
  diagnostics: MdeDiagnostic[],
  meta: { schemaVersion: string; sceneCount: number; totalDurationSec: number },
): MdeValidationReport {
  const layers: DiagnosticLayer[] = [
    'syntax',
    'semantic',
    'temporal',
    'geometry',
    'resource',
    'capability',
    'contract',
    'feasibility',
    'visual',
  ];
  const layerSummary = Object.fromEntries(
    layers.map((l) => [l, { errors: 0, warns: 0 }]),
  ) as Record<DiagnosticLayer, { errors: number; warns: number }>;

  let errorCount = 0;
  let warnCount = 0;
  let infoCount = 0;

  for (const d of diagnostics) {
    if (d.severity === 'error') {
      errorCount += 1;
      layerSummary[d.layer].errors += 1;
    } else if (d.severity === 'warn') {
      warnCount += 1;
      layerSummary[d.layer].warns += 1;
    } else {
      infoCount += 1;
    }
  }

  return {
    ok: errorCount === 0,
    schemaVersion: meta.schemaVersion,
    sceneCount: meta.sceneCount,
    errorCount,
    warnCount,
    infoCount,
    totalDurationSec: Number(meta.totalDurationSec.toFixed(3)),
    layerSummary,
    diagnostics,
    issues: diagnostics
      .filter((d) => d.severity === 'error' || d.severity === 'warn')
      .map((d) => ({
        severity: d.severity === 'error' ? 'error' : 'warn',
        code: d.code,
        sceneId: d.affectedDependencies[0] || d.elementKey,
        message: d.message,
        suggestion: d.suggestedFix,
        jsonPath: d.jsonPath,
        elementKey: d.elementKey,
        expected: d.expected,
        actual: d.actual,
      })),
  };
}
