/** The long-film engine ("mde/v8" and "mde/v9") as tools: what it can draw, check, look, render, follow. */
import { spawn, type ChildProcess } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';
import { FUNCTIONS, objectSchema, PLACES } from '../../../packages/mde-core/src/schema.ts';
import { MOODS, TRANSITIONS } from '../../../packages/mde-core/src/staging.ts';
import { compactJson } from './client.ts';
import { filmSource } from './film-source.ts';

interface FilmJob { id: string; status: 'running' | 'completed' | 'refused' | 'failed' | 'cancelled'; out: string; started: number; finished?: number; done: number; total: number; result?: unknown; error?: string; child?: ChildProcess }
const jobs = new Map<string, FilmJob>();

const reply = (x: unknown) => ({ content: [{ type: 'text' as const, text: compactJson(x) }] });
const parse = (s: string): unknown => { try { return JSON.parse(s); } catch { return undefined; } };

export function registerFilmTools(server: McpServer, repo: string): void {
  const start = (args: string[]) => spawn(process.execPath, ['--experimental-strip-types', '--no-warnings', path.join(repo, 'scripts', 'mde8.mjs'), ...args], { cwd: repo, stdio: ['ignore', 'pipe', 'pipe'] });
  const run = (args: string[]) => new Promise<{ code: number; out: string; err: string }>((resolve, reject) => {
    const child = start(args);
    let [out, err] = ['', ''];
    child.stdout.on('data', (d) => { out += d; });
    child.stderr.on('data', (d) => { err += d; });
    child.on('error', reject);
    child.on('close', (code) => resolve({ code: code ?? 2, out, err }));
  });
  const project = z.string().min(1).transform((file, ctx) => { try { return filmSource(file); } catch (e) { ctx.addIssue({ code: 'custom', message: (e as Error).message }); return z.NEVER; } }).describe('Full path of the film.mdsl');

  server.tool('film_elements', 'List what an mde/v9 film can show: object kinds, places, scene moods, transitions, and icons drawn as solid objects.', {}, async () => {
    // The names are read from the drawing code: this list cannot drift from it.
    const solids = fs.readFileSync(path.join(repo, 'packages/mde-stage/src/solids.ts'), 'utf8');
    const models = [...solids.slice(solids.indexOf('const MODELS'), solids.indexOf('const ALIAS')).matchAll(/^ {2}'?([a-z-]+)'?: \(\)/gm)].map((m) => m[1]);
    const kinds = objectSchema.options.map((o) => o.shape.kind.value);
    return reply({ kinds, places: PLACES, functions: FUNCTIONS, moods: MOODS, transitions: TRANSITIONS, solidIcons: models });
  });

  server.tool('film_check', 'Check an mde/v8 or mde/v9 film project. Never changes it. Warnings that are the same are grouped.', { project_path: project }, async ({ project_path }) => {
    const r = await run(['check', project_path, '--json']);
    const res = parse(r.out) as { ok: boolean; shares: unknown; diagnostics: { code: string; severity: string; sceneKey?: string; rootCause: string; suggestedFix: string }[] } | undefined;
    if (!res) return reply({ ok: false, error: r.err.trim() });
    const warnings: Record<string, number> = {};
    for (const d of res.diagnostics) if (d.severity !== 'error') warnings[d.code] = (warnings[d.code] ?? 0) + 1;
    return reply({ ok: res.ok, shares: res.shares, errors: res.diagnostics.filter((d) => d.severity === 'error'), warnings });
  });

  server.tool('film_preview', 'Draw one picture per scene of a film and return the contact sheets as images.', { project_path: project, out_dir: z.string().min(1), scenes: z.array(z.string().min(1)).optional() }, async ({ project_path, out_dir, scenes }) => {
    const r = await run(['preview', project_path, '--out', out_dir, ...(scenes?.length ? ['--scenes', scenes.join(',')] : []), '--json']);
    const res = parse(r.out) as { ok: boolean; sheets?: string[] } | undefined;
    if (!res?.ok || !res.sheets) return reply({ ok: false, error: res ?? (r.err.trim() || r.out) });
    return { content: [...reply(res).content, ...res.sheets.map((f) => ({ type: 'image' as const, data: fs.readFileSync(path.resolve(repo, f)).toString('base64'), mimeType: 'image/jpeg' }))] };
  });

  server.tool('film_render', 'Check then render a film with its narration. Returns a job_id at once: follow it with film_status.', {
    project_path: project, audio_path: z.string().min(1), output_path: z.string().min(1), profile: z.enum(['draft', 'preview', 'production', 'final']).optional(), replace: z.boolean().optional(),
  }, async ({ project_path, audio_path, output_path, profile, replace }) => {
    if ([...jobs.values()].some((j) => j.status === 'running')) return reply({ ok: false, error: 'A film is already being rendered. Wait for it, or cancel it.' });
    const job: FilmJob = { id: `film-${crypto.randomBytes(5).toString('hex')}`, status: 'running', out: output_path, started: Date.now(), done: 0, total: 0 };
    const child = start(['render', project_path, '--audio', audio_path, '--out', output_path, '--profile', profile ?? 'production', '--json', ...(replace ? ['--replace'] : [])]);
    job.child = child;
    jobs.set(job.id, job);
    let [out, err] = ['', ''];
    child.stdout.on('data', (d) => { out += d; });
    child.stderr.on('data', (d) => {
      err = (err + d).slice(-20000);
      const last = [...String(d).matchAll(/segment (\d+)\/(\d+)/g)].at(-1);
      if (last) { job.done = Number(last[1]); job.total = Number(last[2]); }
    });
    const end = (status: FilmJob['status']) => { if (job.status === 'running') job.status = status; job.finished = Date.now(); delete job.child; };
    child.on('error', (e) => { job.error = e.message; end('failed'); });
    child.on('close', (code) => {
      job.result = parse(out);
      if (code !== 0) job.error = err.trim() || undefined;
      end(code === 0 ? 'completed' : code === 1 ? 'refused' : 'failed');
    });
    return reply({ ok: true, job_id: job.id, output_path });
  });

  const view = (j: FilmJob) => ({ job_id: j.id, status: j.status, parts: `${j.done}/${j.total || '?'}`, elapsedSec: Math.round(((j.finished ?? Date.now()) - j.started) / 1000), output_path: j.out, result: j.result, error: j.error });
  server.tool('film_status', 'Progress and result of a film render.', { job_id: z.string().min(1) }, async ({ job_id }) => {
    const j = jobs.get(job_id);
    return reply(j ? view(j) : { ok: false, error: `Unknown job_id: ${job_id}` });
  });
  server.tool('film_cancel', 'Stop a film render. Finished parts are kept: the next render resumes from them.', { job_id: z.string().min(1) }, async ({ job_id }) => {
    const j = jobs.get(job_id);
    if (!j?.child) return reply({ ok: false, cancelled: false });
    j.status = 'cancelled';
    j.child.kill();
    return reply({ ok: true, cancelled: true });
  });
}
