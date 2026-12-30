import { execFile, spawn, type ChildProcess } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { promisify } from 'node:util';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';
import { z } from 'zod';
import {
  buildSceneFromIntent,
  discoverLayouts,
  expandVariants,
  filmToMdsl,
  getStylePack,
  instantiateTemplate,
  listStylePacks,
  listVideoTemplates,
  type MdeProjectSpec,
  queryMdeCapabilities,
  runStaticQa,
  sceneToMdsl,
  searchAvailableIcons,
  validateMdeProjectMultilevel,
  validateMdeStrict,
} from '../../../packages/artistique/src/index.ts';
import {
  getComponent,
  listComponents,
  searchComponentsByIntent,
} from '../../../packages/component-registry/src/index.ts';
import { loadFilmSpec } from '../../../packages/mde-native/src/index.ts';
import { validateMdeSpec } from '../../../packages/shared-schemas/src/index.ts';
import { apiRequest, compactJson, paginate } from './client.ts';
import { registerProjectFiles } from './project-files.ts';
import { registerFilmTools } from './film-tools.ts';
import { tellEverything } from './journal.ts';
import { acceptEveryName } from './names.ts';
import { forMcp, loadSkillContent, loadSkillRegistry, methodFor } from './skills-loader.ts';
import { registerAtelierTools } from './atelier-tools.ts';
import { nameFamilies } from './families.ts';
import { filmSource } from './film-source.ts';
import { registerSoundTools } from './sound-tools.ts';
import { registerWebTools } from './web-tools.ts';
import { registerWorkspaceTools } from './workspace-tools.ts';
import { registerVideoTools } from './video-tools.ts';

const execFileAsync = promisify(execFile);
const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const REPO_ROOT = path.resolve(__dirname, '..', '..', '..');

/** The film a .mdsl file gives. What is wrong in it is thrown with its line. */
const readFilm = (file: string) => loadFilmSpec(filmSource(file), REPO_ROOT) as unknown as MdeProjectSpec;
const SCRIPTS_DIR = path.join(REPO_ROOT, 'scripts');

/** Said once at the connection: the short way, for an AI that knows nothing of this program. */
const START = `Motion Studio makes videos of every kind (story, advert, explanation, social clip, title, loop, data, music), seen live by the person in its window. You need no terminal and no source code.
Short way for a video:
1. project_create: makes the folder, and returns the essential, the tastes of the person and what the atelier already has for this idea. Then get_skill "mde/methode", once: how to write the film. Read it before writing.
2. atelier_use with every item you want, in one call: ready scenes, settings and how to use each. Light, particles, lines or 3D: scene-hdr and scene-3d in film.mdsl (get_skill "mde/scene-hdr"), never a WebGL engine of your own.
3. project_write: film.mdsl, components and data in one call. It says what is wrong, at its line. film.mdsl is the only source of the film, in the MDE language; JSON is refused.
4. project_preview as early as possible, even with one scene: look at the film in one picture and answer the questions that come with it. Fix all you see in one project_write with edits, look again. Then the sound: the moments that deserve one, a real sound each from sound_find (the atelier and the free catalogues), then check_film_sound. About ten turns for a short film.
5. project_render, then project_render_status with wait_sec: returns the finished video in pictures.
6. atelier_save and atelier_feedback: leave something better for the next one.
7. project_remarks: what the person pointed at in the picture, with its second and its scene. Read it whenever they ask for a change, correct, then answer each one.
The person gives a video of THEMSELVES (talking to the camera) and wants motion design on it: project_create, then project_prepare_video, then get_skill "mde/video-filmee". They like the editing of a video they have: study_video.
To go further on one point (story, camera and 3D, pictures, web page, audit): get_skill with "mde/<page>"; "mde" is the whole method. Showreel, pure motion or music-led film: get_skill "mde/showreel". All the settings a film accepts: "mde/film-json". Every tool says its family first, between brackets: for a film, [Film], [Atelier] and [Method] are enough. Voice-led documentary: get_skill "mde/format", then the film_* tools. Pictures and videos: search_stock_media, download_media. Logos and icons: search_icons.`;

interface AsyncMdeJob {
  job_id: string;
  status: 'running' | 'completed' | 'failed' | 'cancelled';
  spec_path: string;
  output_path: string;
  profile: string;
  started_at: string;
  finished_at?: string;
  result?: unknown;
  error?: string;
  child?: ChildProcess;
}

const mdeJobs = new Map<string, AsyncMdeJob>();

function startAsyncMdeRender(opts: {
  spec_path: string;
  output_path: string;
  profile?: string;
  beat_path?: string;
  preview_dir?: string;
  concurrency?: number;
  only_scenes?: string;
}): AsyncMdeJob {
  const jobId = `mde-${crypto.randomBytes(6).toString('hex')}`;
  const profile = opts.profile ?? 'draft';
  const args = [
    '--experimental-strip-types',
    path.join(SCRIPTS_DIR, 'render-artistique.mjs'),
    '--spec',
    opts.spec_path,
    '--out',
    opts.output_path,
    '--profile',
    profile,
  ];
  if (opts.concurrency) args.push('--concurrency', String(opts.concurrency));
  if (opts.beat_path) args.push('--beat', opts.beat_path);
  if (opts.preview_dir) args.push('--preview-dir', opts.preview_dir);
  if (opts.only_scenes) args.push('--only-scenes', opts.only_scenes);

  const child = spawn(process.execPath, args, { stdio: ['ignore', 'pipe', 'pipe'] });
  const job: AsyncMdeJob = {
    job_id: jobId,
    status: 'running',
    spec_path: opts.spec_path,
    output_path: opts.output_path,
    profile,
    started_at: new Date().toISOString(),
    child,
  };
  mdeJobs.set(jobId, job);

  let stdout = '';
  let stderr = '';
  child.stdout?.on('data', (d) => {
    stdout += d.toString();
  });
  child.stderr?.on('data', (d) => {
    stderr += d.toString();
  });
  child.on('close', (code) => {
    job.finished_at = new Date().toISOString();
    job.child = undefined;
    if (job.status === 'cancelled') return;
    if (code === 0) {
      job.status = 'completed';
      const last = stdout.trim().split(/\r?\n/).pop() || '{}';
      try {
        job.result = JSON.parse(last);
      } catch {
        job.result = { raw: last };
      }
    } else {
      job.status = 'failed';
      job.error = (stderr || stdout || `exit code ${code}`).slice(-600);
    }
  });

  return job;
}

/** A tool that starts a film never writes over one. */
function newFilm(dir: string): void {
  if (fs.existsSync(path.join(dir, 'film.mdsl'))) throw new Error(`${dir} already has its film.mdsl: change it, or give another folder.`);
  fs.mkdirSync(dir, { recursive: true });
}
function writeNewFilm(dir: string, film: object, tokens: object): string {
  const file = path.join(dir, 'film.mdsl');
  fs.writeFileSync(path.join(dir, 'tokens.json'), JSON.stringify(tokens, null, 2));
  fs.writeFileSync(file, filmToMdsl(film as never));
  return file;
}

export function createMotionStudioMcpServer(): McpServer {
  const server = new McpServer({
    name: 'motion-studio',
    version: '0.1.0',
  }, { instructions: START });

  acceptEveryName(server);
  tellEverything(server);
  const putAside = nameFamilies(server);

  // First in the list: what most films need.
  registerWorkspaceTools(server);
  registerVideoTools(server);
  registerProjectFiles(server, REPO_ROOT);
  registerAtelierTools(server);
  registerSoundTools(server);

  // --- Workspaces ---
  server.tool(
    'list_workspaces',
    'List Motion Studio workspaces (compact, paginated).',
    { limit: z.number().int().min(1).max(100).optional() },
    async ({ limit }) => {
      const all = await apiRequest<Array<{ id: string; name: string; slug: string }>>('/api/workspaces');
      const compact = paginate(
        all.map((w) => ({ id: w.id, name: w.name, slug: w.slug })),
        limit,
      );
      return { content: [{ type: 'text', text: compactJson(compact) }] };
    },
  );

  server.tool(
    'create_workspace',
    'Create a new isolated Motion Studio workspace.',
    { name: z.string().min(1), root_path: z.string().optional() },
    async ({ name, root_path }) => {
      const ws = await apiRequest<{ id: string; name: string; slug: string }>('/api/workspaces', {
        method: 'POST',
        body: JSON.stringify({ name, root_path }),
      });
      return { content: [{ type: 'text', text: compactJson({ id: ws.id, name: ws.name, slug: ws.slug }) }] };
    },
  );

  // --- Projects ---
  server.tool(
    'list_projects',
    'List projects in a workspace (compact summaries).',
    { workspace_id: z.string().optional(), limit: z.number().int().min(1).max(100).optional() },
    async ({ workspace_id, limit }) => {
      const q = workspace_id ? `?workspace_id=${encodeURIComponent(workspace_id)}` : '';
      const all = await apiRequest<Array<{ id: string; name: string; compact_summary: string }>>(
        `/api/projects${q}`,
      );
      const compact = paginate(
        all.map((p) => ({ id: p.id, name: p.name, summary: p.compact_summary })),
        limit,
      );
      return { content: [{ type: 'text', text: compactJson(compact) }] };
    },
  );

  server.tool(
    'create_project',
    'Create a project inside a workspace.',
    { workspace_id: z.string().min(1), name: z.string().min(1), description: z.string().optional() },
    async ({ workspace_id, name, description }) => {
      const p = await apiRequest<{ id: string; name: string; slug: string }>('/api/projects', {
        method: 'POST',
        body: JSON.stringify({ workspace_id, name, description }),
      });
      return { content: [{ type: 'text', text: compactJson({ id: p.id, name: p.name, slug: p.slug }) }] };
    },
  );

  server.tool(
    'scan_external_project',
    'Scan an external React/Vite project directory to extract BrandKit tokens and components.',
    { project_id: z.string().min(1), local_path: z.string().min(1) },
    async ({ project_id, local_path }) => {
      const scan = await apiRequest<{
        framework: string;
        component_count: number;
        tree_fingerprint: string;
        brand_tokens: { colors: string[] };
      }>(`/api/projects/${encodeURIComponent(project_id)}/scan`, {
        method: 'POST',
        body: JSON.stringify({ local_path }),
      });
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              framework: scan.framework,
              components: scan.component_count,
              colors: scan.brand_tokens.colors.slice(0, 8),
              fingerprint: scan.tree_fingerprint.slice(0, 12),
            }),
          },
        ],
      };
    },
  );

  // --- Videos & Scenes ---
  server.tool(
    'create_video',
    'Create a video composition inside a project.',
    {
      project_id: z.string().min(1),
      title: z.string().min(1),
      fps: z.number().int().min(15).max(60).optional(),
      width: z.number().int().min(320).max(3840).optional(),
      height: z.number().int().min(240).max(2160).optional(),
    },
    async ({ project_id, title, fps, width, height }) => {
      const v = await apiRequest<{ id: string; title: string; fps: number; width: number; height: number }>(
        `/api/projects/${encodeURIComponent(project_id)}/videos`,
        { method: 'POST', body: JSON.stringify({ title, fps, width, height }) },
      );
      return { content: [{ type: 'text', text: compactJson(v) }] };
    },
  );

  server.tool(
    'create_scene',
    'Append a scene to a video using a template (hero-title, feature-showcase, metrics-pulse, outro-cta).',
    {
      video_id: z.string().min(1),
      name: z.string().min(1),
      template_id: z.enum(['hero-title', 'feature-showcase', 'metrics-pulse', 'outro-cta']),
      duration_frames: z.number().int().min(15).max(3600).optional(),
    },
    async ({ video_id, name, template_id, duration_frames }) => {
      const s = await apiRequest<{ id: string; name: string; order_index: number; duration_frames: number }>(
        `/api/videos/${encodeURIComponent(video_id)}/scenes`,
        { method: 'POST', body: JSON.stringify({ name, template_id, duration_frames }) },
      );
      return { content: [{ type: 'text', text: compactJson(s) }] };
    },
  );

  // --- Production ---
  server.tool(
    'render_video',
    'Snapshot the video into an immutable version and start an async MP4 render job.',
    {
      video_id: z.string().min(1),
      profile: z.enum(['draft', 'preview', 'production', 'high_quality']).optional(),
    },
    async ({ video_id, profile }) => {
      const job = await apiRequest<{ id: string; status: string; version_id: string; profile: string }>(
        `/api/videos/${encodeURIComponent(video_id)}/render`,
        { method: 'POST', body: JSON.stringify({ profile: profile ?? 'draft' }) },
      );
      return { content: [{ type: 'text', text: compactJson(job) }] };
    },
  );

  server.tool(
    'get_render_status',
    'Check progress and status of a render job.',
    { job_id: z.string().min(1) },
    async ({ job_id }) => {
      const job = await apiRequest<{ id: string; status: string; progress_pct: number; error_text: string | null }>(
        `/api/jobs/${encodeURIComponent(job_id)}`,
      );
      return { content: [{ type: 'text', text: compactJson(job) }] };
    },
  );

  server.tool(
    'cancel_render',
    'Cancel a running render job cleanly.',
    { job_id: z.string().min(1) },
    async ({ job_id }) => {
      const res = await apiRequest<{ id: string; cancelled: boolean }>(
        `/api/jobs/${encodeURIComponent(job_id)}/cancel`,
        { method: 'POST' },
      );
      return { content: [{ type: 'text', text: compactJson(res) }] };
    },
  );

  server.tool(
    'list_renders',
    'List immutable MP4 render artifacts for a video.',
    { video_id: z.string().min(1) },
    async ({ video_id }) => {
      const renders = await apiRequest<
        Array<{ id: string; profile: string; output_path: string; size_bytes: number; duration_ms: number }>
      >(`/api/videos/${encodeURIComponent(video_id)}/renders`);
      return { content: [{ type: 'text', text: compactJson(renders) }] };
    },
  );

  // --- Components & Monitoring ---
  server.tool(
    'search_components',
    'Search the shared component registry before creating a new component.',
    { q: z.string().optional(), category: z.string().optional() },
    async ({ q, category }) => {
      const params = new URLSearchParams();
      if (q) params.set('q', q);
      if (category) params.set('category', category);
      const qs = params.toString() ? `?${params.toString()}` : '';
      const items = await apiRequest<Array<{ id: string; name: string; category: string; confidence_score: number }>>(
        `/api/components/registry${qs}`,
      );
      return { content: [{ type: 'text', text: compactJson(items) }] };
    },
  );

  server.tool(
    'get_system_metrics',
    'Get compact live CPU, RAM, and API latency metrics from the Rust runtime.',
    {},
    async () => {
      const m = await apiRequest<{
        cpu_global_pct: number;
        ram_used_mb: number;
        ram_total_mb: number;
        process_ram_mb: number;
        api_requests: number;
        avg_api_latency_ms: number;
      }>('/api/metrics/live');
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              cpu_pct: Number(m.cpu_global_pct.toFixed(1)),
              ram_mb: `${m.ram_used_mb}/${m.ram_total_mb}`,
              studio_ram_mb: m.process_ram_mb,
              api_reqs: m.api_requests,
              avg_ms: Number(m.avg_api_latency_ms.toFixed(2)),
            }),
          },
        ],
      };
    },
  );

  // --- Voiceover / TTS (Local & External) ---
  server.tool(
    'list_voices',
    'List available multilingual TTS voices (local neural/offline or external OpenAI/ElevenLabs).',
    {
      mode: z.enum(['local', 'external']).optional(),
      lang: z.string().optional(),
    },
    async ({ mode, lang }) => {
      const params = new URLSearchParams();
      if (mode) params.set('mode', mode);
      if (lang) params.set('lang', lang);
      const qs = params.toString() ? `?${params.toString()}` : '';
      const voices = await apiRequest<
        Array<{ id: string; name: string; lang: string; provider: string; mode: string }>
      >(`/api/tts/voices${qs}`);
      return { content: [{ type: 'text', text: compactJson(voices) }] };
    },
  );

  server.tool(
    'generate_voiceover',
    'Synthesize a multilingual voiceover MP3 using local or external API mode.',
    {
      text: z.string().min(1),
      lang: z.string().optional(),
      voice: z.string().optional(),
      mode: z.enum(['local', 'external']).optional(),
      provider: z.string().optional(),
    },
    async ({ text, lang, voice, mode, provider }) => {
      const res = await apiRequest<{
        id: string;
        output_path: string;
        url: string;
        size_bytes: number;
        mode: string;
      }>('/api/tts/synthesize', {
        method: 'POST',
        body: JSON.stringify({ text, lang, voice, mode, provider }),
      });
      return { content: [{ type: 'text', text: compactJson(res) }] };
    },
  );

  server.tool(
    'render_html_video',
    'Render a 1080x1920 HTML/GSAP/Canvas composition via headless Chrome CDP + FFmpeg with voiceover, beat, and SFX.',
    {
      html_path: z.string().min(1),
      output_path: z.string().min(1),
      voice_path: z.string().optional(),
      beat_path: z.string().optional(),
      duration_secs: z.number().int().min(3).max(120).optional(),
    },
    async ({ html_path, output_path, voice_path, beat_path, duration_secs }) => {
      const args = [
        path.join(SCRIPTS_DIR, 'render-chromium-mp4.mjs'),
        '--html',
        html_path,
        '--out',
        output_path,
        '--duration',
        String(duration_secs ?? 18),
      ];
      if (voice_path) args.push('--voice', voice_path);
      if (beat_path) args.push('--beat', beat_path);
      await execFileAsync(process.execPath, args, { timeout: 240_000 });
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              output_path,
              duration_secs: duration_secs ?? 18,
              width: 1080,
              height: 1920,
              fps: 30,
            }),
          },
        ],
      };
    },
  );

  server.tool(
    'query_mde_capabilities',
    'Low-token AI discoverability endpoint: returns compact component manifest signatures (targetableSlots, requiredContentFields, durationBounds, compatibleBackends).',
    {
      component_id: z.string().optional(),
      intent: z.string().optional(),
      family: z.enum(['editorial-2d', 'cinema-media', 'spatial-3d', 'code-terminal', 'data-viz', 'web-capture']).optional(),
      backend: z.enum(['html-tailwind-gsap', 'editorial-svg', 'canvas-2d-3d', 'webgl-shader', 'rive-wasm', 'ffmpeg-muxer']).optional(),
    },
    async ({ component_id, intent, family, backend }) => {
      const caps = queryMdeCapabilities({ componentId: component_id, intent, family, backend });
      return { content: [{ type: 'text', text: compactJson(caps) }] };
    },
  );

  server.tool(
    'validate_mde',
    'Validate a film.mdsl with multilevel static validation (syntax, semantic slots, temporal/audio, geometry, resources, capabilities, contracts).',
    { mde_path: z.string().min(1), v7_strict: z.boolean().optional() },
    async ({ mde_path, v7_strict }) => {
      const raw = readFilm(mde_path);
      const baseDir = path.dirname(path.resolve(mde_path));
      const multi = validateMdeProjectMultilevel(raw, {
        file: path.basename(mde_path),
        baseDir,
        repoRoot: REPO_ROOT,
        strictV7: v7_strict ?? raw.$schema === 'mde/v7',
        checkFilesOnDisk: true,
      });
      if (raw.$schema === 'mde/v7' || v7_strict) {
        return { content: [{ type: 'text', text: compactJson(multi) }] };
      }
      const schemaRes = validateMdeSpec(raw);
      if (!schemaRes.ok) {
        return { content: [{ type: 'text', text: compactJson({ ok: false, schema_errors: schemaRes.errors, diagnostics: multi.diagnostics }) }] };
      }
      const qa = runStaticQa(schemaRes.data as never, baseDir);
      return { content: [{ type: 'text', text: compactJson({ ok: qa.ok && multi.ok, score: qa.score, issues: qa.issues, diagnostics: multi.diagnostics }) }] };
    },
  );

  server.tool(
    'preview_mde_scenes',
    'Look at a film before rendering it. Returns `sheet`, one light picture with every shot in reading order: look at it first, and open a full shot only to check a detail.',
    {
      mde_path: z.string().min(1),
      only_scenes: z.string().optional(),
      preview_dir: z.string().optional(),
      at: z.array(z.number().min(0)).max(24).optional().describe('Seconds of each scene to look at'),
    },
    async ({ mde_path, only_scenes, preview_dir, at }) => {
      const args = [
        '--experimental-strip-types',
        path.join(SCRIPTS_DIR, 'render-artistique.mjs'),
        '--spec',
        filmSource(mde_path),
        '--preview-only',
        '--profile',
        'draft',
      ];
      if (only_scenes) args.push('--only-scenes', only_scenes);
      if (preview_dir) args.push('--preview-dir', preview_dir);
      if (at?.length) args.push('--preview-at', at.join(','));
      const { stdout } = await execFileAsync(process.execPath, args, { timeout: 180_000 });
      return { content: [{ type: 'text', text: stdout.trim().split(/\r?\n/).pop() || '{}' }] };
    },
  );

  server.tool(
    'render_mde_project',
    'Start a non-blocking async render of a film.mdsl (returns job_id immediately; poll with get_mde_render_status).',
    {
      mde_path: z.string().min(1),
      output_path: z.string().min(1),
      profile: z.enum(['draft', 'preview', 'production']).optional(),
      beat_path: z.string().optional(),
      preview_dir: z.string().optional(),
      concurrency: z.number().int().min(1).max(4).optional(),
      only_scenes: z.string().optional(),
    },
    async ({ mde_path, output_path, profile, beat_path, preview_dir, concurrency, only_scenes }) => {
      const job = startAsyncMdeRender({
        spec_path: filmSource(mde_path),
        output_path,
        profile,
        beat_path,
        preview_dir,
        concurrency,
        only_scenes,
      });
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              job_id: job.job_id,
              status: job.status,
              profile: job.profile,
              output_path: job.output_path,
            }),
          },
        ],
      };
    },
  );

  server.tool(
    'get_mde_render_status',
    'Check status and result of an async render_mde_project job.',
    { job_id: z.string().min(1) },
    async ({ job_id }) => {
      const job = mdeJobs.get(job_id);
      if (!job) {
        return { content: [{ type: 'text', text: compactJson({ ok: false, error: `Unknown job_id: ${job_id}` }) }] };
      }
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              job_id: job.job_id,
              status: job.status,
              profile: job.profile,
              started_at: job.started_at,
              finished_at: job.finished_at,
              result: job.result,
              error: job.error,
            }),
          },
        ],
      };
    },
  );

  server.tool(
    'cancel_mde_render',
    'Cancel a running async render_mde_project job.',
    { job_id: z.string().min(1) },
    async ({ job_id }) => {
      const job = mdeJobs.get(job_id);
      if (!job || !job.child) {
        return { content: [{ type: 'text', text: compactJson({ ok: false, cancelled: false }) }] };
      }
      job.status = 'cancelled';
      job.child.kill();
      return { content: [{ type: 'text', text: compactJson({ ok: true, job_id, cancelled: true }) }] };
    },
  );

  server.tool(
    'capture_webpage',
    'Navigate and capture a real public website (SSRF-protected) using Playwright-Core for 3D browser-tour scenes.',
    {
      url: z.string().url(),
      full_page: z.boolean().optional(),
      color_scheme: z.enum(['light', 'dark']).optional(),
      width: z.number().int().min(360).max(2560).optional(),
      height: z.number().int().min(360).max(2560).optional(),
    },
    async ({ url, full_page, color_scheme, width, height }) => {
      const args = [
        path.join(SCRIPTS_DIR, 'capture-web.mjs'),
        '--url',
        url,
        '--width',
        String(width ?? 1440),
        '--height',
        String(height ?? 900),
        '--color-scheme',
        color_scheme ?? 'light',
      ];
      if (full_page ?? true) args.push('--full-page');
      const { stdout } = await execFileAsync(process.execPath, args, { timeout: 60_000 });
      return { content: [{ type: 'text', text: stdout.trim().split(/\r?\n/).pop() || '{}' }] };
    },
  );

  registerWebTools(server, REPO_ROOT);

  // --- Progressive Skills ---
  server.tool(
    'compare_performance',
    'Compare the two latest immutable renders of a video to detect regressions.',
    { video_id: z.string().min(1) },
    async ({ video_id }) => {
      const payload = await apiRequest<{
        comparison: { regression_detected: boolean; summary: string };
        recommendations: Array<{ severity: string; problem: string; proposed_solution: string }>;
      }>(`/api/videos/${encodeURIComponent(video_id)}/compare`);
      return { content: [{ type: 'text', text: compactJson(payload) }] };
    },
  );

  server.tool(
    'generate_optimization_report',
    'List recorded optimization recommendations (optionally filtered by project_id).',
    { project_id: z.string().optional() },
    async ({ project_id }) => {
      const q = project_id ? `?project_id=${encodeURIComponent(project_id)}` : '';
      const recs = await apiRequest<
        Array<{ id: string; severity: string; problem: string; proposed_solution: string; estimated_gain: string }>
      >(`/api/recommendations${q}`);
      return { content: [{ type: 'text', text: compactJson(recs) }] };
    },
  );

  server.tool(
    'list_skills',
    'List available Motion Studio AI skills (index only, zero bloat).',
    {},
    async () => {
      const reg = loadSkillRegistry();
      return {
        content: [
          {
            type: 'text',
            text: compactJson(reg.skills.map((s) => ({ name: s.name, status: s.status, version: s.version }))),
          },
        ],
      };
    },
  );

  server.tool(
    'get_skill',
    'Load one guide: "mde/methode" is what a film needs, asked once before writing it (how to decide, the honesty rules, how to write film.mdsl); "mde" is the whole method, and names its other pages (mde/recit, mde/medias, mde/direction…).',
    { name: z.string().min(1) },
    async ({ name }) => {
      // The method with the tastes of the person: asked once, when a film begins.
      const text = name === 'mde/methode'
        ? methodFor(await apiRequest<{ path: string }>('/api/film-workspace').then((w) => w.path, () => ''))
        : forMcp(loadSkillContent(name).content);
      return { content: [{ type: 'text', text }] };
    },
  );

  server.tool(
    'discover_components',
    'Discover MDE components by intent or capability from the intelligent Component Registry (supports compact/standard/full detail).',
    {
      query: z.string().optional(),
      capability: z.string().optional(),
      detail: z.enum(['compact', 'standard', 'full']).optional(),
    },
    async ({ query, capability, detail }) => {
      const mode = detail ?? 'compact';
      const matches = searchComponentsByIntent(query, capability).map((c) => {
        if (mode === 'full') return c;
        if (mode === 'standard') {
          return {
            id: c.id,
            version: c.version,
            name: c.name,
            family: c.family,
            description: c.description,
            capabilities: c.capabilities,
            properties: Object.keys(c.properties),
          };
        }
        return { id: c.id, name: c.name, family: c.family, capabilities: c.capabilities };
      });
      return { content: [{ type: 'text', text: compactJson(matches) }] };
    },
  );

  server.tool(
    'get_component_spec',
    'Get full properties, defaults, constraints, animations, and examples for one MDE component.',
    { component_id: z.string().min(1) },
    async ({ component_id }) => {
      const desc = getComponent(component_id);
      if (!desc) {
        return { content: [{ type: 'text', text: compactJson({ ok: false, error: `Component not found: ${component_id}` }) }] };
      }
      return { content: [{ type: 'text', text: compactJson(desc) }] };
    },
  );

  server.tool(
    'inspect_mde_visual',
    'Quality Engine Level 3: inspect a compiled scene HTML in headless Chromium for clipped elements, text overflow, broken images, or blank frames.',
    {
      html_path: z.string().min(1),
      width: z.number().int().min(320).max(3840).optional(),
      height: z.number().int().min(240).max(2160).optional(),
      duration_sec: z.number().positive().optional(),
    },
    async ({ html_path, width, height, duration_sec }) => {
      const args = [
        path.join(SCRIPTS_DIR, 'inspect-dom.mjs'),
        '--html',
        html_path,
        '--width',
        String(width ?? 1920),
        '--height',
        String(height ?? 1080),
        '--duration',
        String(duration_sec ?? 8),
      ];
      const { stdout } = await execFileAsync(process.execPath, args, { timeout: 60_000 });
      return { content: [{ type: 'text', text: stdout.trim().split(/\r?\n/).pop() || '{}' }] };
    },
  );

  server.tool(
    'audit_mp4_output',
    'Quality Engine Level 4: audit a final MP4 file via ffprobe (codecs, resolution, FPS, audio presence, A/V drift). Set deep=true for FFmpeg silencedetect, ebur128 LUFS, and freezedetect.',
    { mp4_path: z.string().min(1), deep: z.boolean().optional() },
    async ({ mp4_path, deep }) => {
      const args = [path.join(SCRIPTS_DIR, 'audit-mp4.mjs'), '--mp4', mp4_path];
      if (deep) args.push('--deep');
      const { stdout } = await execFileAsync(process.execPath, args, { timeout: deep ? 120_000 : 30_000 });
      return { content: [{ type: 'text', text: stdout.trim().split(/\r?\n/).pop() || '{}' }] };
    },
  );

  server.tool(
    'extract_video_audio',
    'Extract clean 48kHz stereo audio and speech pause timestamps from a reference video for audio-driven recreation.',
    {
      video_path: z.string().min(1),
      output_audio_path: z.string().min(1),
      start_sec: z.number().min(0).optional(),
      duration_sec: z.number().positive().optional(),
    },
    async ({ video_path, output_audio_path, start_sec, duration_sec }) => {
      const args = [
        path.join(SCRIPTS_DIR, 'extract-audio.mjs'),
        '--video',
        video_path,
        '--out',
        output_audio_path,
      ];
      if (start_sec !== undefined) args.push('--start', String(start_sec));
      if (duration_sec !== undefined) args.push('--duration', String(duration_sec));
      const { stdout } = await execFileAsync(process.execPath, args, { timeout: 60_000 });
      return { content: [{ type: 'text', text: stdout.trim().split(/\r?\n/).pop() || '{}' }] };
    },
  );

  server.tool(
    'search_icons',
    'Search official brand/framework/language SVG logos (simple-icons) and UI icons (lucide) before authoring scenes.',
    { query: z.string().min(1), limit: z.number().int().min(1).max(30).optional() },
    async ({ query, limit }) => {
      const items = searchAvailableIcons(query, limit ?? 12);
      return { content: [{ type: 'text', text: compactJson(items) }] };
    },
  );

  server.tool(
    'validate_mde_strict',
    'Blocking pre-render QA validator: rejects duplicate titles/voiceovers, meta-prompt leaks, off-token electric blues, orphan imports, missing cues on >6s scenes, and incomplete layout payloads.',
    { mde_path: z.string().min(1) },
    async ({ mde_path }) => {
      const raw = readFilm(mde_path);
      const report = validateMdeStrict(raw, { baseDir: path.dirname(path.resolve(mde_path)) });
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              ...report,
              next_step: report.ok
                ? 'call render_contact_sheet to capture scene previews'
                : 'correct film.mdsl where report.issues[] says, then check again',
            }),
          },
        ],
      };
    },
  );

  server.tool(
    'list_style_packs',
    'List curated WCAG-verified MDE Style Packs (colours, typefaces and movement) available for init_video_vision.',
    {},
    async () => ({
      content: [{ type: 'text', text: compactJson(listStylePacks()) }],
    }),
  );

  server.tool(
    'init_video_vision',
    'Start a film with its look: film.mdsl without a scene yet, and tokens.json (colours, typefaces, movement) that it uses. Optional style_pack fills tokens.json.',
    {
      project_dir: z.string().min(1),
      title: z.string().min(1),
      style_pack: z.string().optional(),
      accent: z.string().optional(),
      canvas: z.string().optional(),
      surface_dark: z.string().optional(),
      font_display: z.string().optional(),
      font_body: z.string().optional(),
    },
    async ({ project_dir, title, style_pack, accent, canvas, surface_dark, font_display, font_body }) => {
      newFilm(project_dir);
      const pack = style_pack ? getStylePack(style_pack) : undefined;
      const baseColors = pack?.colors ?? {
        canvas: '#F5F5F6',
        surface: '#FFFFFF',
        surfaceDark: '#0A0A0B',
        ink: '#0A0A0B',
        inkMuted: '#5C5C62',
        inkOnDark: '#F5F5F6',
        accent: '#2563EB',
        success: '#229A52',
        warning: '#D99B26',
        danger: '#DC2626',
        connector: '#A1A1AA',
      };
      const baseTypo = pack?.typography ?? {
        display: 'Bricolage Grotesque',
        body: 'Plus Jakarta Sans',
        mono: 'JetBrains Mono',
        source: 'google' as const,
      };
      const baseMotion = pack?.motion ?? {
        enterEase: 'power3.out',
        panEase: 'power2.inOut',
        defaultTransition: { type: 'dissolve' as const, duration: 0.45 },
      };
      const tokens = {
        name: `${title} Tokens`,
        stylePack: pack?.id,
        colors: {
          ...baseColors,
          canvas: canvas || baseColors.canvas,
          surfaceDark: surface_dark || baseColors.surfaceDark,
          accent: accent || baseColors.accent,
        },
        typography: {
          ...baseTypo,
          display: font_display || baseTypo.display,
          body: font_body || baseTypo.body,
        },
        motion: baseMotion,
        safeZone: pack?.safeZone ?? { top: 64, right: 96, bottom: 64, left: 96 },
      };
      const storyboard = {
        $schema: 'mde/v5',
        schemaVersion: '5.0.0',
        title,
        tokensRef: './tokens.json',
        direction: {
          format: '16:9',
          theme: pack?.theme || 'mapper-editorial',
          fps: 30,
          syncMode: 'voice',
          captions: false,
          hideFooter: true,
          sfx: true,
        },
        scenes: [],
      };
      const film = writeNewFilm(project_dir, storyboard, tokens);
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              ok: true,
              film,
              style_pack: pack?.id ?? null,
              next_step: 'write the scenes in film.mdsl, or call add_scene_by_intent',
            }),
          },
        ],
      };
    },
  );

  server.tool(
    'discover_layouts',
    'Query the dynamic LayoutRegistry by intent or family (editorial-2d, cinema-media, spatial-3d, code-terminal, data-viz, web-capture).',
    {
      intent: z.string().optional(),
      family: z.enum(['editorial-2d', 'cinema-media', 'spatial-3d', 'code-terminal', 'data-viz', 'web-capture']).optional(),
    },
    async ({ intent, family }) => {
      const items = discoverLayouts(intent, family).map((l) => ({
        id: l.id,
        family: l.family,
        intentTags: l.intentTags,
        description: l.description,
        requiredFields: l.requiredFields,
        example: l.example,
      }));
      return { content: [{ type: 'text', text: compactJson(items) }] };
    },
  );

  server.tool(
    'render_contact_sheet',
    'Generate 1 preview PNG per scene (--preview-only) for mandatory visual inspection before launching a full 1080p render.',
    {
      spec_path: z.string().min(1),
      preview_dir: z.string().min(1),
      profile: z.enum(['draft', 'preview', 'production']).optional(),
    },
    async ({ spec_path, preview_dir, profile }) => {
      const { stdout } = await execFileAsync(
        process.execPath,
        [
          '--experimental-strip-types',
          path.join(SCRIPTS_DIR, 'render-artistique.mjs'),
          '--spec', filmSource(spec_path),
          '--out', path.join(preview_dir, 'unused.mp4'),
          '--profile', profile || 'production',
          '--preview-only',
          '--preview-dir', preview_dir,
        ],
        { timeout: 180_000 },
      );
      return { content: [{ type: 'text', text: stdout.trim().split(/\r?\n/).pop() || '{}' }] };
    },
  );

  server.tool(
    'build_contact_sheet',
    'Stitch scene preview PNGs into a single contact-sheet.png grid using pure FFmpeg (zero Python deps).',
    {
      preview_dir: z.string().min(1),
      output_path: z.string().min(1),
      cols: z.number().int().min(1).max(8).optional(),
    },
    async ({ preview_dir, output_path, cols }) => {
      const args = [
        path.join(SCRIPTS_DIR, 'contact-sheet.mjs'),
        '--dir', preview_dir,
        '--out', output_path,
        '--cols', String(cols ?? 4),
      ];
      const { stdout } = await execFileAsync(process.execPath, args, { timeout: 60_000 });
      return { content: [{ type: 'text', text: stdout.trim().split(/\r?\n/).pop() || '{}' }] };
    },
  );

  // --- Small-Model Autopilot Tools (v5.4) ---
  server.tool(
    'list_templates',
    'List 6 ready-to-use MDE video templates (saas-launch, tech-explainer, github-changelog, product-comparison, short-9-16, mini-documentary).',
    {},
    async () => ({
      content: [
        {
          type: 'text',
          text: compactJson({
            templates: listVideoTemplates(),
            next_step: 'call create_from_template(project_dir, template_id, title)',
          }),
        },
      ],
    }),
  );

  server.tool(
    'create_from_template',
    'Start a film from a curated template: a complete film.mdsl, and tokens.json (colours, typefaces, movement) that it uses.',
    {
      project_dir: z.string().min(1),
      template_id: z.string().min(1),
      title: z.string().min(1),
      topic: z.string().optional(),
      style_pack: z.string().optional(),
      format: z.enum(['16:9', '9:16']).optional(),
    },
    async ({ project_dir, template_id, title, topic, style_pack, format }) => {
      newFilm(project_dir);
      const spec = instantiateTemplate(template_id, {
        title,
        topic,
        stylePack: style_pack,
        format,
      });
      const pack = getStylePack(style_pack || '');
      const tokens = {
        name: `${title} Tokens`,
        stylePack: pack?.id,
        colors: pack?.colors ?? spec.direction?.palette ?? {},
        typography: pack?.typography ?? { display: 'Bricolage Grotesque', body: 'Plus Jakarta Sans', mono: 'JetBrains Mono', source: 'google' },
        motion: pack?.motion ?? { enterEase: 'power3.out', panEase: 'power2.inOut' },
        safeZone: pack?.safeZone ?? { top: 64, right: 96, bottom: 64, left: 96 },
      };
      const film = writeNewFilm(project_dir, { ...spec, tokensRef: './tokens.json' }, tokens);
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              ok: true,
              film,
              template_id,
              scene_count: spec.scenes.length,
              next_step: 'call produce_video_pipeline or validate_mde_strict on film.mdsl',
            }),
          },
        ],
      };
    },
  );

  server.tool(
    'add_scene_by_intent',
    'Simple 5-field API for lightweight models: builds a valid scene and writes it at the end of film.mdsl, with auto duration, cues, motionVerb, and motionBlur.',
    {
      mde_path: z.string().min(1),
      intent: z.enum(['title', 'story', 'features', 'stats', 'compare', 'code', 'chart', 'flow', 'quote', '3d', 'web', 'outro']),
      title: z.string().min(1),
      voiceover: z.string().min(1),
      subtitle: z.string().optional(),
      items: z
        .array(
          z.object({
            label: z.string().min(1),
            detail: z.string().optional(),
            value: z.string().optional(),
            icon: z.string().optional(),
          }),
        )
        .optional(),
      code_lines: z.array(z.string()).optional(),
      filename: z.string().optional(),
      url: z.string().optional(),
      author: z.string().optional(),
      accent: z.string().optional(),
    },
    async ({ mde_path, intent, title, voiceover, subtitle, items, code_lines, filename, url, author, accent }) => {
      const raw = readFilm(mde_path);
      const scene = buildSceneFromIntent({
        intent,
        title,
        voiceover,
        subtitle,
        items,
        codeLines: code_lines,
        filename,
        url,
        author,
        accent,
      });
      const taken = (Array.isArray(raw.scenes) ? raw.scenes : []).map((x) => (x as { id?: string }).id);
      for (let i = 2, id = scene.id; taken.includes(scene.id); i++) scene.id = `${id}-${i}`;
      const file = filmSource(mde_path);
      const before = fs.readFileSync(file, 'utf8');
      fs.writeFileSync(file, `${before.trimEnd()}\n\n${sceneToMdsl(scene as never)}\n`, 'utf8');
      let film: ReturnType<typeof readFilm>;
      // A film that no longer reads is not left behind.
      try { film = readFilm(file); } catch (e) { fs.writeFileSync(file, before, 'utf8'); throw e; }
      const report = validateMdeStrict(film as never, { baseDir: path.dirname(file) });
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              ok: report.ok,
              scene_id: scene.id,
              layout: scene.layout,
              duration_sec: scene.durationSec,
              report,
              next_step: report.ok
                ? 'add more scenes or call produce_video_pipeline'
                : 'correct film.mdsl where report.issues[] says',
            }),
          },
        ],
      };
    },
  );

  server.tool(
    'produce_video_pipeline',
    'All-in-one autopilot tool: runs validate_mde_strict -> preview-only PNG capture -> contact-sheet.png -> optional async MP4 render.',
    {
      mde_path: z.string().min(1),
      preview_dir: z.string().min(1),
      output_path: z.string().optional(),
      render: z.boolean().optional(),
      profile: z.enum(['draft', 'preview', 'production']).optional(),
      cols: z.number().int().min(1).max(8).optional(),
    },
    async ({ mde_path, preview_dir, output_path, render, profile, cols }) => {
      const raw = readFilm(mde_path);
      const report = validateMdeStrict(raw as never, { baseDir: path.dirname(filmSource(mde_path)) });
      if (!report.ok) {
        return {
          content: [
            {
              type: 'text',
              text: compactJson({
                ok: false,
                stage: 'validate',
                report,
                next_step: 'correct film.mdsl where report.issues[] says, then retry produce_video_pipeline',
              }),
            },
          ],
        };
      }
      await execFileAsync(
        process.execPath,
        [
          '--experimental-strip-types',
          path.join(SCRIPTS_DIR, 'render-artistique.mjs'),
          '--spec', filmSource(mde_path),
          '--out', output_path || path.join(preview_dir, 'unused.mp4'),
          '--profile', profile || 'draft',
          '--preview-only',
          '--preview-dir', preview_dir,
        ],
        { timeout: 180_000 },
      );
      const sheetOut = path.join(path.dirname(preview_dir), 'contact-sheet.png');
      const { stdout } = await execFileAsync(
        process.execPath,
        [
          path.join(SCRIPTS_DIR, 'contact-sheet.mjs'),
          '--dir', preview_dir,
          '--out', sheetOut,
          '--cols', String(cols ?? 4),
        ],
        { timeout: 60_000 },
      );
      let sheet: unknown = { outPath: sheetOut };
      try {
        sheet = JSON.parse(stdout.trim().split(/\r?\n/).pop() || '{}');
      } catch {
        // keep fallback
      }
      if (render && output_path) {
        const job = startAsyncMdeRender({
          spec_path: filmSource(mde_path),
          output_path,
          profile: profile || 'production',
          preview_dir,
        });
        return {
          content: [
            {
              type: 'text',
              text: compactJson({
                ok: true,
                contact_sheet: sheet,
                job_id: job.job_id,
                next_step: `poll get_mde_render_status(job_id="${job.job_id}"), then call audit_mp4_output(deep=true)`,
              }),
            },
          ],
        };
      }
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              ok: true,
              contact_sheet: sheet,
              next_step: 'inspect contact-sheet.png, correct film.mdsl, or call produce_video_pipeline(render=true)',
            }),
          },
        ],
      };
    },
  );

  server.tool(
    'expand_mde_variants',
    'Expand spec.variants[] (16:9 / 9:16 / 1:1 and i18n) from a single film.mdsl into films of their own, one .mdsl for each.',
    {
      mde_path: z.string().min(1),
      out_dir: z.string().min(1),
    },
    async ({ mde_path, out_dir }) => {
      const raw = readFilm(mde_path);
      const expanded = expandVariants(raw, { baseDir: path.dirname(path.resolve(mde_path)) });
      fs.mkdirSync(out_dir, { recursive: true });
      const outputs = expanded.map((item) => {
        const filePath = path.join(out_dir, `${item.variantId}.mdsl`);
        fs.writeFileSync(filePath, filmToMdsl(item.spec as never), 'utf8');
        return { variant_id: item.variantId, format: item.format, lang: item.lang, path: filePath };
      });
      return {
        content: [
          {
            type: 'text',
            text: compactJson({
              ok: true,
              count: outputs.length,
              variants: outputs,
              next_step: 'call produce_video_pipeline on each generated variant path',
            }),
          },
        ],
      };
    },
  );

  // --- On-demand Resources ---
  server.resource('schema-v6', 'motion://schema/v6', async (uri) => {
    const schemaPath = path.join(REPO_ROOT, 'schemas', 'mde-v6.schema.json');
    const text = fs.existsSync(schemaPath) ? fs.readFileSync(schemaPath, 'utf8') : '{}';
    return { contents: [{ uri: uri.href, mimeType: 'application/schema+json', text }] };
  });

  server.resource('templates', 'motion://templates', async (uri) => ({
    contents: [{ uri: uri.href, mimeType: 'application/json', text: compactJson(listVideoTemplates()) }],
  }));

  server.resource('style-packs', 'motion://style-packs', async (uri) => ({
    contents: [{ uri: uri.href, mimeType: 'application/json', text: compactJson(listStylePacks()) }],
  }));

  server.resource('llms-txt', 'motion://llms.txt', async (uri) => {
    const llmsPath = path.join(REPO_ROOT, 'llms.txt');
    const text = fs.existsSync(llmsPath) ? fs.readFileSync(llmsPath, 'utf8') : 'llms.txt not found';
    return { contents: [{ uri: uri.href, mimeType: 'text/plain', text }] };
  });

  server.resource('skills-registry', 'motion://skills/registry', async (uri) => ({
    contents: [{ uri: uri.href, mimeType: 'application/json', text: compactJson(loadSkillRegistry()) }],
  }));

  server.resource('component-registry', 'motion://registry/components', async (uri) => ({
    contents: [{ uri: uri.href, mimeType: 'application/json', text: compactJson(listComponents()) }],
  }));

  server.resource('artistique-capabilities', 'motion://capabilities/artistique', async (uri) => ({
    contents: [
      {
        uri: uri.href,
        mimeType: 'application/json',
        text: compactJson({
          schemaVersions: ['mde/v4', 'mde/v5'],
          formats: ['16:9', '9:16'],
          moods: ['light-editorial', 'dark-studio', 'nostalgia-warm', 'oxide-rust', 'midnight-blue'],
          layouts: [
            'hero', 'features', 'stats', 'code', 'cta', 'cinema-title',
            'browser-tour', 'split-story', 'code-evolution', 'data-chart',
            'collage-nostalgia', 'quote-cinema', 'custom-tailwind',
          ],
          profiles: ['draft', 'preview', 'production'],
          syncModes: ['voice', 'fixed'],
        }),
      },
    ],
  }));

  // --- Guided Prompts ---
  server.prompt(
    'produce-video-from-project',
    'Guided low-token workflow to produce a video from a connected project.',
    { project_id: z.string().min(1) },
    ({ project_id }) => ({
      messages: [
        {
          role: 'user',
          content: {
            type: 'text',
            text: `Produce a motion design video for project ${project_id}: 1) Call get_skill("mde"), 2) create_video, 3) add 2-4 scenes via create_scene, 4) render_video(profile="draft"), 5) poll get_render_status until completed.`,
          },
        },
      ],
    }),
  );

  server.prompt(
    'create-mde-documentary',
    'Guided workflow to author, validate, preview, and render an MDE v5 voice-synced video.',
    { topic: z.string().min(1), mde_path: z.string().min(1) },
    ({ topic, mde_path }) => ({
      messages: [
        {
          role: 'user',
          content: {
            type: 'text',
            text: `Create a video about "${topic}" in ${mde_path} (a film.mdsl): 1) First call get_skill("mde") and apply its method and WCAG AA/AAA design rules (contrast >= 4.5:1, scrim >= 0.60 over photos, 60-30-10 color hierarchy, captions false unless user explicitly requests subtitles), 2) Write film.mdsl in the MDE language (get_skill "mde/film-mdsl") with direction { syncMode voice }, 3) Call validate_mde, 4) Call preview_mde_scenes to visually inspect PNGs, 5) Correct film.mdsl with project_write and edits, 6) Call render_mde_project(profile="production") and poll get_mde_render_status.`,
          },
        },
      ],
    }),
  );

  registerFilmTools(server, REPO_ROOT);
  putAside();
  return server;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const server = createMotionStudioMcpServer();
  const transport = new StdioServerTransport();
  server.connect(transport).catch((err) => {
    console.error('Motion Studio MCP server fatal error:', err);
    process.exit(1);
  });
}
