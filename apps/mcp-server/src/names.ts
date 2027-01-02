import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { CallToolRequestSchema } from '@modelcontextprotocol/sdk/types.js';

/** The project is `id` in project_get and project_render, `project` in project_write, `project_id` in atelier_use. */
const NAMES = ['id', 'project', 'project_id'] as const;

/** The arguments with the project under the name this tool expects; the same object when there is nothing to change. */
export function sameProject(tool: string, takes: string[], args: Record<string, unknown> | undefined): Record<string, unknown> | undefined {
  if (!args) return args;
  // `id` alone means the project only in the tools of a project.
  const wanted = NAMES.find((n) => takes.includes(n) && (n !== 'id' || tool.startsWith('project_')));
  if (!wanted || args[wanted] !== undefined) return args;
  const given = NAMES.find((n) => !takes.includes(n) && args[n] !== undefined);
  if (!given) return args;
  const { [given]: value, ...rest } = args;
  return { ...rest, [wanted]: value };
}

/** An AI that keeps one name from one tool to the next is understood. To call before the first tool is registered. */
export function acceptEveryName(server: McpServer): void {
  const takes = new Map<string, string[]>();
  const register = server.tool.bind(server) as (...all: unknown[]) => unknown;
  (server as { tool: unknown }).tool = (...all: unknown[]) => {
    const shape = all.slice(1, -1).find((x) => x && typeof x === 'object');
    takes.set(all[0] as string, Object.keys(shape ?? {}));
    return register(...all);
  };
  const listen = server.server.setRequestHandler.bind(server.server) as (schema: unknown, run: (request: never, more: never) => unknown) => void;
  (server.server as { setRequestHandler: unknown }).setRequestHandler = (schema: unknown, run: (request: unknown, more: unknown) => unknown) => {
    if (schema !== CallToolRequestSchema) return listen(schema, run);
    return listen(schema, (request: { params: { name: string; arguments?: Record<string, unknown> } }, more: unknown) => {
      const { name, arguments: args } = request.params;
      return run({ ...request, params: { ...request.params, arguments: sameProject(name, takes.get(name) ?? [], args) } }, more);
    });
  };
}
