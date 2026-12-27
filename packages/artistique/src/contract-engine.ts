/**
 * MDE v7 Declarative Contract Engine (Part 4 — ZERO arbitrary JS / eval()).
 * Evaluates typed JSON contract expressions for preconditions, invariants,
 * cost checks, and heuristic rules, emitting structured MdeDiagnostic entries.
 */
import { contrastRatio } from './contrast-guard.ts';
import {
  createDiagnostic,
  type DiagnosticCheckKind,
  type DiagnosticSeverity,
  type MdeDiagnostic,
} from './diagnostics.ts';

export type ContractExpr =
  | { op: 'exists'; path: string }
  | { op: 'notExists'; path: string }
  | { op: 'eq'; path: string; value: unknown }
  | { op: 'neq'; path: string; value: unknown }
  | { op: 'gt'; path: string; value: number }
  | { op: 'gte'; path: string; value: number }
  | { op: 'lt'; path: string; value: number }
  | { op: 'lte'; path: string; value: number }
  | { op: 'in'; path: string; values: unknown[] }
  | { op: 'countGte'; path: string; value: number }
  | { op: 'countLte'; path: string; value: number }
  | { op: 'contrastGte'; fgPath: string; bgPath: string; value: number }
  | { op: 'and'; args: ContractExpr[] }
  | { op: 'or'; args: ContractExpr[] }
  | { op: 'not'; arg: ContractExpr }
  | { op: 'implies'; when: ContractExpr; then: ContractExpr };

export interface ContractRuleSpec {
  id: string;
  description?: string;
  checkKind: DiagnosticCheckKind;
  severity: DiagnosticSeverity;
  when?: ContractExpr;
  assert: ContractExpr;
  suggestedFix: string;
}

function getByPath(obj: unknown, dotPath: string): unknown {
  if (!dotPath || obj === null || obj === undefined) return undefined;
  const parts = dotPath.split('.').filter(Boolean);
  let cur: unknown = obj;
  for (const part of parts) {
    if (cur === null || cur === undefined || typeof cur !== 'object') return undefined;
    cur = (cur as Record<string, unknown>)[part];
  }
  return cur;
}

export function evalContractExpr(expr: ContractExpr, target: unknown): boolean {
  switch (expr.op) {
    case 'exists': {
      const v = getByPath(target, expr.path);
      return v !== undefined && v !== null && v !== '';
    }
    case 'notExists': {
      const v = getByPath(target, expr.path);
      return v === undefined || v === null || v === '';
    }
    case 'eq':
      return getByPath(target, expr.path) === expr.value;
    case 'neq':
      return getByPath(target, expr.path) !== expr.value;
    case 'gt':
      return Number(getByPath(target, expr.path)) > expr.value;
    case 'gte':
      return Number(getByPath(target, expr.path)) >= expr.value;
    case 'lt':
      return Number(getByPath(target, expr.path)) < expr.value;
    case 'lte':
      return Number(getByPath(target, expr.path)) <= expr.value;
    case 'in':
      return expr.values.includes(getByPath(target, expr.path));
    case 'countGte': {
      const v = getByPath(target, expr.path);
      return Array.isArray(v) && v.length >= expr.value;
    }
    case 'countLte': {
      const v = getByPath(target, expr.path);
      return !Array.isArray(v) || v.length <= expr.value;
    }
    case 'contrastGte': {
      const fg = String(getByPath(target, expr.fgPath) ?? '');
      const bg = String(getByPath(target, expr.bgPath) ?? '');
      if (!fg.startsWith('#') || !bg.startsWith('#')) return false;
      return contrastRatio(fg, bg) >= expr.value;
    }
    case 'and':
      return expr.args.every((a) => evalContractExpr(a, target));
    case 'or':
      return expr.args.some((a) => evalContractExpr(a, target));
    case 'not':
      return !evalContractExpr(expr.arg, target);
    case 'implies':
      return !evalContractExpr(expr.when, target) || evalContractExpr(expr.then, target);
    default:
      return false;
  }
}

export function evaluateContracts(
  rules: ContractRuleSpec[],
  target: unknown,
  ctx: { file: string; jsonPath: string; elementKey?: string; affectedDependencies?: string[] },
): MdeDiagnostic[] {
  const out: MdeDiagnostic[] = [];
  for (const rule of rules || []) {
    if (rule.when && !evalContractExpr(rule.when, target)) continue;
    if (!evalContractExpr(rule.assert, target)) {
      out.push(
        createDiagnostic({
          code: `MDE_CONTRACT_${rule.id.toUpperCase().replace(/[^A-Z0-9_]/g, '_')}`,
          severity: rule.severity,
          layer: 'contract',
          checkKind: rule.checkKind,
          file: ctx.file,
          jsonPath: ctx.jsonPath,
          elementKey: ctx.elementKey,
          message: rule.description || `Contract rule "${rule.id}" violated.`,
          suggestedFix: rule.suggestedFix,
          affectedDependencies: ctx.affectedDependencies || (ctx.elementKey ? [ctx.elementKey] : []),
        }),
      );
    }
  }
  return out;
}
