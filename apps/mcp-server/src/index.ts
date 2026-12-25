import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { pathToFileURL } from 'node:url';
import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';

const execFileAsync = promisify(execFile);
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';
import { z } from 'zod';
import { apiRequest, compactJson, paginate } from './client.ts';
import { loadSkillContent, loadSkillRegistry } from './skills-loader.ts';

export function createMotionStudioMcpServer(): McpServer {
  const server = new McpServer({
    name: 'motion-studio',
    version: '0.1.0',
  });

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
        'D:/CODAGE/motion_dising/scripts/render-chromium-mp4.mjs',
        '--html',
        html_path,
        '--out',
        output_path,
        '--duration',
        String(duration_secs ?? 18),
      ];
      if (voice_path) args.push('--voice', voice_path);
      if (beat_path) args.push('--beat', beat_path);
      await execFileAsync('node', args, { timeout: 240_000 });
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
    'render_artistique_video',
    'Render a declarative @motion-studio/artistique JSON or .mde.json spec (Tailwind CSS v4 + 3D transforms + Lucide icons + Edge Neural TTS + SHA-256 chunked scene cache for 2-min to 1h+ videos).',
    {
      spec_path: z.string().min(1),
      output_path: z.string().min(1),
      beat_path: z.string().optional(),
      preview_dir: z.string().optional(),
      concurrency: z.number().int().min(1).max(4).optional(),
    },
    async ({ spec_path, output_path, beat_path, preview_dir, concurrency }) => {
      const args = [
        '--experimental-strip-types',
        'D:/CODAGE/motion_dising/scripts/render-artistique.mjs',
        '--spec',
        spec_path,
        '--out',
        output_path,
        '--concurrency',
        String(concurrency ?? 3),
      ];
      if (beat_path) args.push('--beat', beat_path);
      if (preview_dir) args.push('--preview-dir', preview_dir);
      const { stdout } = await execFileAsync('node', args, { timeout: 900_000 });
      const lines = stdout.trim().split(/\r?\n/);
      const lastLine = lines[lines.length - 1] || '{}';
      return { content: [{ type: 'text', text: lastLine }] };
    },
  );

  server.tool(
    'render_mde_project',
    'Resolve Dependency Injection (.mde.json) including Playwright web captures and render a cinematic documentary/ad video with parallel Chrome CDP workers and FFmpeg xfade transitions.',
    {
      mde_path: z.string().min(1),
      output_path: z.string().min(1),
      beat_path: z.string().optional(),
      preview_dir: z.string().optional(),
      concurrency: z.number().int().min(1).max(4).optional(),
    },
    async ({ mde_path, output_path, beat_path, preview_dir, concurrency }) => {
      const args = [
        '--experimental-strip-types',
        'D:/CODAGE/motion_dising/scripts/render-artistique.mjs',
        '--spec',
        mde_path,
        '--out',
        output_path,
        '--concurrency',
        String(concurrency ?? 3),
      ];
      if (beat_path) args.push('--beat', beat_path);
      if (preview_dir) args.push('--preview-dir', preview_dir);
      const { stdout } = await execFileAsync('node', args, { timeout: 900_000 });
      const lines = stdout.trim().split(/\r?\n/);
      const lastLine = lines[lines.length - 1] || '{}';
      return { content: [{ type: 'text', text: lastLine }] };
    },
  );

  server.tool(
    'capture_webpage',
    'Navigate and capture a real live website (full-page or viewport) using Playwright-Core for 3D browser-tour scenes.',
    {
      url: z.string().url(),
      full_page: z.boolean().optional(),
      color_scheme: z.enum(['light', 'dark']).optional(),
      width: z.number().int().min(360).max(2560).optional(),
      height: z.number().int().min(360).max(2560).optional(),
    },
    async ({ url, full_page, color_scheme, width, height }) => {
      const args = [
        'D:/CODAGE/motion_dising/scripts/capture-web.mjs',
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
      const { stdout } = await execFileAsync('node', args, { timeout: 60_000 });
      return { content: [{ type: 'text', text: stdout.trim().split(/\r?\n/).pop() || '{}' }] };
    },
  );

  server.tool(
    'search_stock_media',
    'Search and locally cache high-resolution stock images from Wikimedia Commons (zero API key required).',
    {
      query: z.string().min(2),
      limit: z.number().int().min(1).max(8).optional(),
    },
    async ({ query, limit }) => {
      const args = [
        'D:/CODAGE/motion_dising/scripts/search-stock-media.mjs',
        '--query',
        query,
        '--limit',
        String(limit ?? 3),
      ];
      const { stdout } = await execFileAsync('node', args, { timeout: 45_000 });
      return { content: [{ type: 'text', text: stdout.trim().split(/\r?\n/).pop() || '{}' }] };
    },
  );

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
    'Load the instructions of one specific Motion Studio skill on demand.',
    { name: z.string().min(1) },
    async ({ name }) => {
      const { content } = loadSkillContent(name);
      return { content: [{ type: 'text', text: content }] };
    },
  );

  // --- On-demand Resources ---
  server.resource('skills-registry', 'motion://skills/registry', async (uri) => ({
    contents: [{ uri: uri.href, mimeType: 'application/json', text: compactJson(loadSkillRegistry()) }],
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
            text: `Produce a motion design video for project ${project_id}: 1) Call get_skill("motion-studio-workflow"), 2) create_video, 3) add 2-4 scenes via create_scene, 4) render_video(profile="draft"), 5) poll get_render_status until completed.`,
          },
        },
      ],
    }),
  );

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
