import http from 'node:http';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import {
  normalizeStudioViewState,
  StudioPagesClient,
  type LivePreviewSyncResponse,
  type ProjectDetailsCard,
  type ProjectSummary,
  type StudioViewState,
} from '../studio-pages.ts';

let server: http.Server;
let baseUrl: string;
let stateStore: StudioViewState = {
  active_tab: 'objets',
  selected_item_id: null,
  selected_project_id: 'film-1',
  active_style_id: 'warm-night',
  preview_mode: 'auto',
  show_details: true,
  last_study_path: null,
  updated_at_ms: 1_700_000_000_000,
};

const sampleProject: ProjectSummary = {
  id: 'film-1',
  title: 'Tokyo Night',
  path: '/films/tokyo-night',
  durationSec: 48.5,
  shotCount: 12,
  activeStyleId: 'warm-night',
  renderStatus: { status: 'done', outputName: 'tokyo.mp4' },
};

beforeAll(async () => {
  server = http.createServer((req, res) => {
    const url = new URL(req.url ?? '/', 'http://127.0.0.1');
    const json = (code: number, body: unknown) => {
      res.writeHead(code, { 'content-type': 'application/json' });
      res.end(JSON.stringify(body));
    };

    if (req.method === 'GET' && url.pathname === '/api/projects') {
      return json(200, [sampleProject]);
    }
    if (req.method === 'GET' && url.pathname === '/api/projects/film-1/details') {
      const card: ProjectDetailsCard = {
        ...sampleProject,
        description: 'Film documentaire',
        hasAudio: true,
        tags: ['doc', 'night'],
      };
      return json(200, card);
    }
    if (req.method === 'GET' && url.pathname === '/api/studio/state') {
      return json(200, stateStore);
    }
    if (req.method === 'PUT' && url.pathname === '/api/studio/state') {
      let body = '';
      req.on('data', (chunk) => { body += String(chunk); });
      req.on('end', () => {
        stateStore = normalizeStudioViewState(JSON.parse(body) as Partial<StudioViewState>);
        json(200, stateStore);
      });
      return;
    }
    if (req.method === 'POST' && url.pathname === '/api/preview/sync') {
      let body = '';
      req.on('data', (chunk) => { body += String(chunk); });
      req.on('end', () => {
        const parsed = JSON.parse(body) as { projectId: string; timeSec: number; mode: 'auto' | 'proxy' | 'hd'; format: 'png' | 'jpeg' };
        const reply: LivePreviewSyncResponse = {
          ok: true,
          projectId: parsed.projectId,
          timeSec: parsed.timeSec,
          frame: Math.round(parsed.timeSec * 24),
          mode: parsed.mode,
          format: parsed.format,
          width: parsed.mode === 'proxy' ? 640 : 1280,
          height: parsed.mode === 'proxy' ? 360 : 720,
          diagnostics: [],
        };
        json(200, reply);
      });
      return;
    }
    json(404, { error: 'not found' });
  });
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
  const addr = server.address() as { port: number };
  baseUrl = `http://127.0.0.1:${addr.port}`;
});

afterAll(async () => {
  await new Promise<void>((resolve) => server.close(() => resolve()));
});

describe('StudioPagesClient', () => {
  it('refuses non-loopback hosts', () => {
    expect(() => new StudioPagesClient({ baseUrl: 'https://example.com' })).toThrow(/loopback/i);
    expect(() => new StudioPagesClient({ baseUrl: 'http://192.168.1.10:8080' })).toThrow(/loopback/i);
    expect(() => new StudioPagesClient({ baseUrl: 'ftp://127.0.0.1:21' })).toThrow(/protocol/i);
  });

  it('normalizes partial StudioViewState payloads', () => {
    expect(normalizeStudioViewState({ preview_mode: 'invalid' as never })).toEqual({
      active_tab: 'objets',
      selected_item_id: null,
      selected_project_id: null,
      active_style_id: null,
      preview_mode: 'auto',
      show_details: false,
      last_study_path: null,
      updated_at_ms: 0,
    });
  });

  it('lists projects, fetches details, persists studio state, and syncs live preview over 127.0.0.1', async () => {
    const client = new StudioPagesClient({ baseUrl });

    const projects = await client.listProjects();
    expect(projects).toHaveLength(1);
    expect(projects[0]!.id).toBe('film-1');

    const details = await client.getProjectDetails('film-1');
    expect(details.shotCount).toBe(12);
    expect(details.renderStatus).toEqual({ status: 'done', outputName: 'tokyo.mp4' });

    const initial = await client.getStudioState();
    expect(initial.active_tab).toBe('objets');

    const saved = await client.saveStudioState({
      active_tab: 'reseau',
      selected_item_id: 'morning-paper',
      preview_mode: 'proxy',
      show_details: true,
    });
    expect(saved.active_tab).toBe('reseau');
    expect(saved.preview_mode).toBe('proxy');
    expect(saved.selected_item_id).toBe('morning-paper');

    const reloaded = await client.getStudioState();
    expect(reloaded).toEqual(saved);

    const preview = await client.syncLivePreview({
      projectId: 'film-1',
      timeSec: 2.5,
      mode: 'proxy',
      format: 'jpeg',
    });
    expect(preview.ok).toBe(true);
    expect(preview.frame).toBe(60);
    expect(preview.width).toBe(640);
    expect(preview.height).toBe(360);
  });
});
