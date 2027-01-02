/**
 * Typed models and HTTP client for Motion Studio project pages, details cards,
 * Studio view state persistence, and live preview synchronization against the
 * local loopback API (`127.0.0.1` only).
 */

export type StudioPreviewMode = 'auto' | 'proxy' | 'hd';

export type ProjectRenderStatusKind = 'idle' | 'queued' | 'running' | 'done' | 'failed';

export interface ProjectRenderStatus {
  status: ProjectRenderStatusKind;
  progressPct?: number;
  outputName?: string;
  error?: string;
}

export interface ProjectSummary {
  id: string;
  title: string;
  path: string;
  durationSec: number;
  shotCount: number;
  activeStyleId?: string | null;
  updatedAtMs?: number;
  renderStatus: ProjectRenderStatus;
}

export interface ProjectDetailsCard extends ProjectSummary {
  description?: string;
  hasAudio?: boolean;
  tags?: string[];
}

export interface StudioViewState {
  active_tab: string;
  selected_item_id?: string | null;
  selected_project_id?: string | null;
  active_style_id?: string | null;
  preview_mode: StudioPreviewMode;
  show_details: boolean;
  last_study_path?: string | null;
  updated_at_ms: number;
}

export interface LivePreviewSyncRequest {
  projectId: string;
  timeSec: number;
  mode?: StudioPreviewMode;
  format?: 'png' | 'jpeg';
  styleId?: string | null;
}

export interface LivePreviewSyncResponse {
  ok: boolean;
  projectId: string;
  timeSec: number;
  frame: number;
  mode: StudioPreviewMode;
  format: 'png' | 'jpeg';
  width: number;
  height: number;
  imageBase64?: string;
  diagnostics: Array<{ severity: 'info' | 'warning' | 'error'; code: string; message: string }>;
}

export interface StudioPagesClientOptions {
  /** Base URL of the local Motion Studio API (must target `127.0.0.1` or `[::1]`). */
  baseUrl?: string;
  /** Optional custom `fetch` implementation. */
  fetchImpl?: typeof fetch;
  /** Request timeout in milliseconds (defaults to 10_000). */
  timeoutMs?: number;
}

const DEFAULT_BASE_URL = 'http://127.0.0.1:47821';

function assertLoopbackUrl(raw: string): URL {
  let url: URL;
  try {
    url = new URL(raw);
  } catch {
    throw new Error(`Invalid local Studio API URL: "${raw}"`);
  }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') {
    throw new Error(`Disallowed protocol for local Studio API: "${url.protocol}"`);
  }
  const host = url.hostname.toLowerCase();
  if (host !== '127.0.0.1' && host !== '[::1]' && host !== '::1') {
    throw new Error(`Local Studio API must bind to loopback (127.0.0.1 or ::1), got "${url.hostname}"`);
  }
  return url;
}

export function normalizeStudioViewState(raw: Partial<StudioViewState>): StudioViewState {
  const mode: StudioPreviewMode =
    raw.preview_mode === 'proxy' || raw.preview_mode === 'hd' ? raw.preview_mode : 'auto';
  return {
    active_tab: typeof raw.active_tab === 'string' && raw.active_tab.trim() ? raw.active_tab : 'objets',
    selected_item_id: raw.selected_item_id ?? null,
    selected_project_id: raw.selected_project_id ?? null,
    active_style_id: raw.active_style_id ?? null,
    preview_mode: mode,
    show_details: Boolean(raw.show_details),
    last_study_path: raw.last_study_path ?? null,
    updated_at_ms: typeof raw.updated_at_ms === 'number' && Number.isFinite(raw.updated_at_ms) ? raw.updated_at_ms : 0,
  };
}

export class StudioPagesClient {
  readonly baseUrl: string;
  private readonly fetchImpl: typeof fetch;
  private readonly timeoutMs: number;

  constructor(options: StudioPagesClientOptions = {}) {
    const parsed = assertLoopbackUrl(options.baseUrl ?? DEFAULT_BASE_URL);
    this.baseUrl = parsed.origin;
    this.fetchImpl = options.fetchImpl ?? fetch;
    this.timeoutMs = options.timeoutMs ?? 10_000;
  }

  private async requestJson<T>(pathname: string, init?: RequestInit): Promise<T> {
    const url = assertLoopbackUrl(new URL(pathname, this.baseUrl).href);
    const res = await this.fetchImpl(url.href, {
      ...init,
      signal: init?.signal ?? AbortSignal.timeout(this.timeoutMs),
      headers: {
        accept: 'application/json',
        ...(init?.body ? { 'content-type': 'application/json' } : {}),
        ...(init?.headers ?? {}),
      },
    });
    if (!res.ok) {
      const body = await res.text().catch(() => '');
      throw new Error(`Studio API ${init?.method ?? 'GET'} ${pathname} failed (HTTP ${res.status})${body ? `: ${body.slice(0, 200)}` : ''}`);
    }
    return (await res.json()) as T;
  }

  async listProjects(): Promise<ProjectSummary[]> {
    return this.requestJson<ProjectSummary[]>('/api/projects');
  }

  async getProjectDetails(projectId: string): Promise<ProjectDetailsCard> {
    return this.requestJson<ProjectDetailsCard>(`/api/projects/${encodeURIComponent(projectId)}/details`);
  }

  async getStudioState(): Promise<StudioViewState> {
    const raw = await this.requestJson<Partial<StudioViewState>>('/api/studio/state');
    return normalizeStudioViewState(raw);
  }

  async saveStudioState(state: Partial<StudioViewState>): Promise<StudioViewState> {
    const payload = normalizeStudioViewState({
      ...state,
      updated_at_ms: state.updated_at_ms ?? Date.now(),
    });
    const saved = await this.requestJson<Partial<StudioViewState>>('/api/studio/state', {
      method: 'PUT',
      body: JSON.stringify(payload),
    });
    return normalizeStudioViewState(saved);
  }

  async syncLivePreview(req: LivePreviewSyncRequest): Promise<LivePreviewSyncResponse> {
    return this.requestJson<LivePreviewSyncResponse>('/api/preview/sync', {
      method: 'POST',
      body: JSON.stringify({
        ...req,
        mode: req.mode ?? 'auto',
        format: req.format ?? 'jpeg',
      }),
    });
  }
}
