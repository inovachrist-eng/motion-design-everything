/** The workspace: one project is one folder. The program keeps it, so the portal and the AI always see the same films. */
import path from 'node:path';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';
import { known } from './atelier-tools.ts';
import { apiRequest, compactJson } from './client.ts';
import { folderOf, sheetOf } from './project-files.ts';
import { methodFor, skillChapter } from './skills-loader.ts';

export const reply = (x: unknown, isError = false) => ({ content: [{ type: 'text' as const, text: compactJson(x) }], isError });
export const ask = async (path: string, method = 'GET', body?: unknown) => {
  try {
    return reply(await apiRequest(path, { method, ...(body === undefined ? {} : { body: JSON.stringify(body) }) }));
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    const closed = /fetch failed|aborted/i.test(message);
    return reply({ ok: false, error: closed ? 'Motion Studio is not running. Start it, then try again.' : message }, true);
  }
};

export function registerWorkspaceTools(server: McpServer): void {
  server.tool('workspace', 'Read the folder where projects live, or change it by giving a full path. The folder is created when missing; existing projects are never moved.', {
    path: z.string().min(1).optional().describe('Full path of the new workspace. Leave out to read the current one.'),
  }, ({ path }) => (path ? ask('/api/film-workspace', 'PUT', { path }) : ask('/api/film-workspace')));

  server.tool('project_create', 'Create a project folder in the workspace. Returns its id, the method and the tastes of the person, how to make the film with these tools, and what the atelier already has for this idea. Then write with project_write: film.json, media in medias/, narration in voix/voix.wav.', {
    title: z.string().min(1).max(120),
    idea: z.string().max(4000).optional().describe('What the user asked for, in their words. Kept in VISION.md.'),
  }, async ({ title, idea }) => {
    const made = await ask('/api/films', 'POST', { title, idea });
    if (made.isError) return made;
    // The project starts from what the former ones left. A memory that cannot be read does not stop it.
    const atelier = await known(`${title} ${idea ?? ''}`).catch(() => []);
    const film = JSON.parse(made.content[0]!.text) as { path: string };
    return { content: [...reply({ ...film, atelier }).content, { type: 'text' as const, text: methodFor(path.dirname(film.path)) }] };
  });

  server.tool('project_list', 'List the projects the portal shows, newest first, with their id, folder and finished videos.', {}, () => ask('/api/films'));

  server.tool('project_get', 'Read one project: full path, scenes, files and renders.', { id: z.string().min(1) }, ({ id }) => ask(`/api/films/${encodeURIComponent(id)}`));

  server.tool('project_render', 'Put a project in the render queue shared with the portal. Returns at once: follow it with project_render_status.', {
    id: z.string().min(1), profile: z.enum(['draft', 'preview', 'production']).optional(),
  }, ({ id, profile }) => ask(`/api/films/${encodeURIComponent(id)}/renders`, 'POST', { profile: profile ?? null, priority: null }));

  server.tool('project_render_status', 'Follow a queued render, or cancel it. With wait_sec, answers only when it ends or when that time is over. A finished one comes with twelve moments of the video in one picture.', {
    render_id: z.string().min(1), cancel: z.boolean().optional(), wait_sec: z.number().int().min(0).max(50).optional(),
  }, async ({ render_id, cancel, wait_sec }) => {
    const at = `/api/renders/${encodeURIComponent(render_id)}`;
    if (cancel) return ask(`${at}/cancel`, 'POST');
    const until = Date.now() + (wait_sec ?? 0) * 1000;
    for (;;) {
      const got = await ask(at);
      if (got.isError) return got;
      const { render, events } = JSON.parse(got.content[0]!.text) as { render: { status: string; film_id: string; output_name: string; progress: number; step: string; error: string | null }; events: unknown[] };
      if (render.status === 'done') {
        const video = path.join(await folderOf(render.film_id), 'sorties', render.output_name);
        const seen = await sheetOf(video).catch(() => undefined);
        return { content: [...reply({ status: 'done', video }).content, ...(seen ? [seen] : []), { type: 'text' as const, text: skillChapter('Livrer') }] };
      }
      if (['failed', 'cancelled'].includes(render.status)) return reply({ render, events }, render.status === 'failed');
      if (Date.now() >= until) return reply({ status: render.status, progress: render.progress, step: render.step });
      await new Promise((r) => setTimeout(r, 1500));
    }
  });
}
