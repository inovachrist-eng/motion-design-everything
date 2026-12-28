/**
 * Every step of the AI is told to the program, so that the person sees it think in the portal.
 * It is never waited for, and never fails a tool: with the program closed, nothing happens.
 */
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { apiRequest } from './client.ts';

type Args = Record<string, unknown>;
type Result = { content?: { type: string; text?: string }[]; isError?: boolean };

const text = (x: unknown) => (typeof x === 'string' ? x : undefined);
const texts = (x: unknown) => (Array.isArray(x) ? x.filter((v): v is string => typeof v === 'string') : []);

/** What the step is about, in the words of the call: never a whole file, only its name. */
export function wordsOf(tool: string, a: Args): string {
  if (tool === 'project_write') {
    const names = (Array.isArray(a.files) ? a.files : []).map((f: Args) => text(f?.path)).filter(Boolean);
    return names.join(', ');
  }
  const first = ['query', 'title', 'name', 'path', 'url', 'text', 'skill', 'note', 'answer'].map((k) => text(a[k])).find(Boolean);
  return (first ?? texts(a.ids).join(', ') ?? '').slice(0, 240);
}

/** Items of the atelier it named, or found: the closest first. */
export function itemsOf(tool: string, a: Args, result: Result): string[] {
  if (!tool.startsWith('atelier_') && tool !== 'project_create') return [];
  const named = [text(a.id), ...texts(a.ids)].filter((x): x is string => Boolean(x));
  if (named.length) return [...new Set(named)];
  try {
    const said = JSON.parse(result.content?.[0]?.text ?? 'null') as unknown;
    const list = Array.isArray(said) ? said : ((said as { atelier?: unknown; id?: unknown })?.atelier ?? (tool === 'atelier_save' ? [said] : []));
    return (Array.isArray(list) ? list : []).map((x: Args) => text(x?.id)).filter((x): x is string => Boolean(x)).slice(0, 12);
  } catch { return []; }
}

/** To call before the tools are registered: each one then tells what it did. */
export function tellEverything(server: McpServer, send: (step: object) => Promise<unknown> = (step) => apiRequest('/api/activity', { method: 'POST', body: JSON.stringify(step) }, 2000)): void {
  const register = server.tool.bind(server) as (...all: unknown[]) => unknown;
  (server as { tool: unknown }).tool = (...all: unknown[]) => {
    const [tool, run] = [all[0] as string, all.at(-1) as (args: Args, more: unknown) => Promise<Result>];
    all[all.length - 1] = async (args: Args, more: unknown) => {
      const tell = (result: Result) => {
        const a = args ?? {};
        const made = tool === 'project_create' ? itself(result) : undefined;
        void Promise.resolve().then(() => send({
          client: server.server.getClientVersion()?.name ?? null, tool, words: wordsOf(tool, a), items: itemsOf(tool, a, result), ok: !result.isError,
          project: made ?? text(a.project_id) ?? text(a.project) ?? (tool.startsWith('project_') ? text(a.id) : undefined) ?? null,
        })).catch(() => {});
      };
      try { const result = await run(args, more); tell(result); return result; } catch (e) { tell({ isError: true }); throw e; }
    };
    return register(...all);
  };
}

function itself(result: Result): string | undefined {
  try { return text((JSON.parse(result.content?.[0]?.text ?? '{}') as Args).id); } catch { return undefined; }
}
