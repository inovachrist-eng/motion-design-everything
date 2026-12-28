/** Eighty tools are easier to choose from when each one says first what it is for. None is removed: old films still open. */
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';

/** Read from top to bottom: the first that fits names the tool. */
const FAMILIES: [string, RegExp][] = [
  ['Film', /^(workspace|project_\w+)$/],
  ['Atelier', /^atelier_/],
  ['Method', /^(get_skill|list_skills)$/],
  ['Long narrated film', /^film_/],
  ['Media', /^(web_search|read_webpage|capture_webpage|search_stock_media|download_media|search_icons|extract_video_audio)$/],
  ['Sound', /^(list_voices|generate_voiceover|analyze_rhythm)$/],
  ['Check', /^(audit_mp4_output|get_system_metrics|compare_performance|generate_optimization_report)$/],
  ['Portal database, not needed for a film', /^(list_workspaces|create_workspace|list_projects|create_project|scan_external_project|create_video|create_scene|render_video|get_render_status|cancel_render|list_renders|search_components)$/],
];
const OLDER = 'Direct work on a .mde.json file, from the source code';

export const familyOf = (tool: string): string => FAMILIES.find(([, is]) => is.test(tool))?.[0] ?? OLDER;

/** To call before the tools are registered. */
export function nameFamilies(server: McpServer): void {
  const register = server.tool.bind(server) as (...all: unknown[]) => unknown;
  (server as { tool: unknown }).tool = (name: string, description: string, ...rest: unknown[]) => register(name, `[${familyOf(name)}] ${description}`, ...rest);
}
