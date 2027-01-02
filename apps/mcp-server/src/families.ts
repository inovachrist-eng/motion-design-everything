/** Eighty tools are easier to choose from when each one says first what it is for. */
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';

/** Read from top to bottom: the first that fits names the tool. */
const FAMILIES: [string, RegExp][] = [
  ['Film', /^(workspace|project_\w+|studio_presets|studio_state)$/],
  ['Atelier', /^atelier_/],
  ['Method', /^(get_skill|list_skills|more_tools)$/],
  ['Long narrated film', /^film_/],
  ['Media', /^(web_search|read_webpage|capture_webpage|search_stock_media|download_media|search_icons|extract_video_audio|study_video|study_picture)$/],
  ['Scene 3D', /^(uv_atlas|mde_verify_scene_proof|mde_list_procedural_primitives|mde_validate_physics_budget)$/],
  ['Diagnostics', /^session_hotspots$/],
  ['Sound', /^(list_voices|generate_voiceover|analyze_rhythm|check_sound|check_film_sound|detect_silences|preview_audio|remux_audio|sound_find|sound_keep|sound_make|sound_synth)$/],
  ['Check', /^(audit_mp4_output|verify_ai_edit|get_system_metrics|compare_performance|generate_optimization_report)$/],
  ['Old database, not needed for a film', /^(list_workspaces|create_workspace|list_projects|create_project|scan_external_project|create_video|create_scene|render_video|get_render_status|cancel_render|list_renders|search_components)$/],
];
const OLDER = 'Direct work on a .mdsl file, from the source code';

export const familyOf = (tool: string): string => FAMILIES.find(([, is]) => is.test(tool))?.[0] ?? OLDER;

/** What a film needs. The rest waits behind `more_tools` when the person chose the light mode. */
export const FOR_A_FILM = /^(project_(list|get|open|create|write|read|preview|render|render_status|remarks|share|export|prepare_video|geo)|studio_presets|atelier_(search|use|save|feedback)|get_skill|check_sound|check_film_sound|preview_audio|remux_audio|audit_mp4_output|search_icons|sound_find|sound_keep|analyze_rhythm|study_video|study_picture|search_stock_media|download_media|more_tools)$/;
export const isLight = (): boolean => process.env.MDE_OUTILS === 'film';

type Kept = { enable(): void; disable(): void };
type ToolSchemaInfo = { description: string; params: Record<string, string> };

function describeZod(schema: unknown): string {
  if (!schema || typeof schema !== 'object') return 'unknown';
  const def = (schema as { _def?: { typeName?: string; innerType?: unknown; values?: unknown[]; type?: unknown; options?: unknown[] } })._def;
  const typeName = def?.typeName;
  if (typeName === 'ZodOptional') return `${describeZod(def?.innerType)}?`;
  if (typeName === 'ZodDefault') return `${describeZod(def?.innerType)}?`;
  if (typeName === 'ZodNullable') return `${describeZod(def?.innerType)}|null`;
  if (typeName === 'ZodString') return 'string';
  if (typeName === 'ZodNumber') return 'number';
  if (typeName === 'ZodBoolean') return 'boolean';
  if (typeName === 'ZodEnum' && Array.isArray(def?.values)) return `enum(${def.values.join('|')})`;
  if (typeName === 'ZodArray') return `array<${describeZod(def?.type)}>`;
  if (typeName === 'ZodObject') return 'object';
  if (typeName === 'ZodTuple') return 'tuple';
  if (typeName === 'ZodRecord') return 'record';
  if (typeName === 'ZodUnion' && Array.isArray(def?.options)) return def.options.map(describeZod).join('|');
  return typeName ? typeName.replace(/^Zod/, '').toLowerCase() : 'any';
}

export function summarizeParams(rawShape: unknown): Record<string, string> {
  if (!rawShape || typeof rawShape !== 'object' || Array.isArray(rawShape)) return {};
  const out: Record<string, string> = {};
  for (const [k, v] of Object.entries(rawShape as Record<string, unknown>)) {
    out[k] = describeZod(v);
  }
  return out;
}

function familiesStateFile(): string {
  const dir = process.env.MOTION_STUDIO_DATA_DIR
    || (process.env.LOCALAPPDATA ? path.join(process.env.LOCALAPPDATA, 'MotionStudio') : path.join(os.homedir(), '.local', 'share', 'MotionStudio'));
  return path.join(dir, 'mcp-families.json');
}

/**
 * A family unlocked by `more_tools` stays open across a restart of the server during the same work, then closes
 * again: kept for ever, one curious AI would have opened every family for every film after it, and the light mode
 * would cost all the tools at each question again.
 */
export const UNLOCK_KEEP_MS = 3 * 60 * 60 * 1000;

const isFreshTimestamp = (at: unknown, now: number): at is number =>
  typeof at === 'number' && Number.isFinite(at) && now - at >= 0 && now - at < UNLOCK_KEEP_MS;

function loadUnlockedFamilies(now = Date.now()): Map<string, number> {
  try {
    const parsed = JSON.parse(fs.readFileSync(familiesStateFile(), 'utf8')) as unknown;
    // { "Sound": 1767196800000, … }: when each was opened. The list of 0.7.6 had no time: it has expired.
    if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
      const entries: [string, number][] = [];
      for (const [name, at] of Object.entries(parsed as Record<string, unknown>)) {
        if (isFreshTimestamp(at, now)) entries.push([name, at]);
      }
      return new Map(entries);
    }
  } catch { /* missing or unreadable state file is non-fatal */ }
  return new Map();
}

function saveUnlockedFamilies(unlocked: Map<string, number>, now = Date.now()): void {
  try {
    const file = familiesStateFile();
    let kept: Record<string, unknown> = {};
    try {
      const old = JSON.parse(fs.readFileSync(file, 'utf8')) as unknown;
      if (old && typeof old === 'object' && !Array.isArray(old)) kept = old as Record<string, unknown>;
    } catch { /* first save */ }
    const fresh: Record<string, number> = {};
    for (const [name, at] of Object.entries(kept)) {
      if (isFreshTimestamp(at, now)) fresh[name] = at;
    }
    for (const [name, at] of unlocked) {
      if (isFreshTimestamp(at, now) && !(name in fresh)) fresh[name] = at;
    }
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, JSON.stringify(fresh), 'utf8');
  } catch { /* best-effort persistence */ }
}

/** To call before the tools are registered. Returns what to call after: in light mode it puts the others aside, one call away. */
export function nameFamilies(server: McpServer): () => void {
  const register = server.tool.bind(server) as (...all: unknown[]) => Kept;
  const made = new Map<string, Kept>();
  const info = new Map<string, ToolSchemaInfo>();
  (server as { tool: unknown }).tool = (name: string, description: string, ...rest: unknown[]) => {
    const labeled = `[${familyOf(name)}] ${description}`;
    const tool = register(name, labeled, ...rest);
    made.set(name, tool);
    const paramShape = rest.length >= 2 && typeof rest[0] === 'object' ? rest[0] : undefined;
    info.set(name, { description: labeled.slice(0, 200), params: summarizeParams(paramShape) });
    return tool;
  };
  return () => {
    if (!isLight()) return;
    const unlocked = loadUnlockedFamilies();
    const waiting = new Map<string, string[]>();
    for (const [name, tool] of made) {
      const fam = familyOf(name);
      if (!FOR_A_FILM.test(name) && !unlocked.has(fam)) {
        tool.disable();
        waiting.set(fam, [...(waiting.get(fam) ?? []), name]);
      }
    }
    const list = () => Object.fromEntries(waiting);
    server.tool('more_tools', `List or unlock other tool families: ${[...waiting.keys()].join(' | ')}.`, { family: z.string().optional() }, ({ family }) => {
      const names = family === undefined ? undefined : waiting.get(family);
      names?.forEach((n) => made.get(n)!.enable());
      if (family && names?.length) {
        const now = Date.now();
        if (!unlocked.has(family)) unlocked.set(family, now);
        saveUnlockedFamilies(unlocked, now);
        (server as { server?: { sendToolListChanged?: () => void } }).server?.sendToolListChanged?.();
        const schemas = Object.fromEntries(names.map((n) => [n, info.get(n) ?? { description: '', params: {} }]));
        return { content: [{ type: 'text' as const, text: JSON.stringify({ added: names, schemas }) }] };
      }
      return { content: [{ type: 'text' as const, text: JSON.stringify(list()) }] };
    });
  };
}
