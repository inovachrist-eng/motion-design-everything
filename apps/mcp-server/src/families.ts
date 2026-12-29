/** Eighty tools are easier to choose from when each one says first what it is for. None is removed: old films still open. */
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';

/** Read from top to bottom: the first that fits names the tool. */
const FAMILIES: [string, RegExp][] = [
  ['Film', /^(workspace|project_\w+)$/],
  ['Atelier', /^atelier_/],
  ['Method', /^(get_skill|list_skills|more_tools)$/],
  ['Long narrated film', /^film_/],
  ['Media', /^(web_search|read_webpage|capture_webpage|search_stock_media|download_media|search_icons|extract_video_audio|study_video|study_picture)$/],
  ['Sound', /^(list_voices|generate_voiceover|analyze_rhythm|check_sound)$/],
  ['Check', /^(audit_mp4_output|get_system_metrics|compare_performance|generate_optimization_report)$/],
  ['Old database, not needed for a film', /^(list_workspaces|create_workspace|list_projects|create_project|scan_external_project|create_video|create_scene|render_video|get_render_status|cancel_render|list_renders|search_components)$/],
];
const OLDER = 'Direct work on a .mde.json file, from the source code';

export const familyOf = (tool: string): string => FAMILIES.find(([, is]) => is.test(tool))?.[0] ?? OLDER;

/** What a film needs. The rest waits behind `more_tools` when the person chose the light mode. */
const FOR_A_FILM = /^(project_(list|get|open|create|write|read|preview|render|render_status|remarks|share|export|prepare_video)|atelier_(search|use|save|feedback)|get_skill|check_sound|analyze_rhythm|study_video|study_picture|search_stock_media|download_media|more_tools)$/;
export const isLight = (): boolean => process.env.MDE_OUTILS === 'film';

type Kept = { enable(): void; disable(): void };
/** To call before the tools are registered. Returns what to call after: in light mode it puts the others aside, one call away. */
export function nameFamilies(server: McpServer): () => void {
  const register = server.tool.bind(server) as (...all: unknown[]) => Kept;
  const made = new Map<string, Kept>();
  (server as { tool: unknown }).tool = (name: string, description: string, ...rest: unknown[]) => {
    const tool = register(name, `[${familyOf(name)}] ${description}`, ...rest);
    made.set(name, tool);
    return tool;
  };
  return () => {
    if (!isLight()) return;
    const waiting = new Map<string, string[]>();
    for (const [name, tool] of made) if (!FOR_A_FILM.test(name)) { tool.disable(); waiting.set(familyOf(name), [...(waiting.get(familyOf(name)) ?? []), name]); }
    const list = () => Object.fromEntries(waiting);
    server.tool('more_tools', `Only the tools of a film are shown; all the others are one call away. Without family: their names. With family (${[...waiting.keys()].join(' | ')}): they are added to your tools.`, { family: z.string().optional() }, ({ family }) => {
      const names = family === undefined ? undefined : waiting.get(family);
      names?.forEach((n) => made.get(n)!.enable());
      return { content: [{ type: 'text' as const, text: JSON.stringify(names ? { added: names } : list()) }] };
    });
  };
}
