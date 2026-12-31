/** Eighty tools are easier to choose from when each one says first what it is for. */
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';

/** Read from top to bottom: the first that fits names the tool. */
const FAMILIES: [string, RegExp][] = [
  ['Film', /^(workspace|project_\w+)$/],
  ['Atelier', /^atelier_/],
  ['Method', /^(get_skill|list_skills|more_tools)$/],
  ['Long narrated film', /^film_/],
  ['Media', /^(web_search|read_webpage|capture_webpage|search_stock_media|download_media|search_icons|extract_video_audio|study_video|study_picture)$/],
  ['Sound', /^(list_voices|generate_voiceover|analyze_rhythm|check_sound|check_film_sound|sound_find|sound_keep|sound_make)$/],
  ['Check', /^(audit_mp4_output|get_system_metrics|compare_performance|generate_optimization_report)$/],
  ['Old database, not needed for a film', /^(list_workspaces|create_workspace|list_projects|create_project|scan_external_project|create_video|create_scene|render_video|get_render_status|cancel_render|list_renders|search_components)$/],
];
const OLDER = 'Direct work on a .mdsl file, from the source code';

export const familyOf = (tool: string): string => FAMILIES.find(([, is]) => is.test(tool))?.[0] ?? OLDER;

/** What a film needs. The rest waits behind `more_tools` when the person chose the light mode. */
const FOR_A_FILM = /^(project_(list|get|open|create|write|read|preview|render|render_status|remarks|share|export|prepare_video|geo)|atelier_(search|use|save|feedback)|get_skill|check_sound|sound_find|sound_keep|analyze_rhythm|study_video|study_picture|search_stock_media|download_media|more_tools)$/;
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

function loadUnlockedFamilies(now = Date.now()): Set<string> {
  try {
    const parsed = JSON.parse(fs.readFileSync(familiesStateFile(), 'utf8')) as unknown;
    // { "Sound": 1767196800000, … }: when each was last opened. The list of 0.7.6 had no time: it has expired.
    if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
      return new Set(Object.entries(parsed as Record<string, unknown>)
        .filter(([, at]) => typeof at === 'number' && now - at >= 0 && now - at < UNLOCK_KEEP_MS)
        .map(([name]) => name));
    }
  } catch { /* missing or unreadable state file is non-fatal */ }
  return new Set();
}

function saveUnlockedFamilies(unlocked: Set<string>, now = Date.now()): void {
  try {
    const file = familiesStateFile();
    let kept: Record<string, number> = {};
    try {
      const old = JSON.parse(fs.readFileSync(file, 'utf8')) as unknown;
      if (old && typeof old === 'object' && !Array.isArray(old)) kept = old as Record<string, number>;
    } catch { /* first save */ }
    for (const name of unlocked) kept[name] = now;
    const fresh = Object.fromEntries(Object.entries(kept).filter(([, at]) => typeof at === 'number' && now - at < UNLOCK_KEEP_MS));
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
    server.tool('more_tools', `Only the tools of a film are shown; all the others are one call away. Without family: their names. With family (${[...waiting.keys()].join(' | ')}): they are added to your tools.`, { family: z.string().optional() }, ({ family }) => {
      const names = family === undefined ? undefined : waiting.get(family);
      names?.forEach((n) => made.get(n)!.enable());
      if (family && names?.length) {
        unlocked.add(family);
        saveUnlockedFamilies(unlocked);
        (server as { server?: { sendToolListChanged?: () => void } }).server?.sendToolListChanged?.();
        const schemas = Object.fromEntries(names.map((n) => [n, info.get(n) ?? { description: '', params: {} }]));
        return { content: [{ type: 'text' as const, text: JSON.stringify({ added: names, schemas }) }] };
      }
      return { content: [{ type: 'text' as const, text: JSON.stringify(list()) }] };
    });
  };
}
