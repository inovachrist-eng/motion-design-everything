export interface HealthResponse {
  status: string;
  app: string;
  version: string;
  bind_addr: string;
  uptime_secs: number;
  db_ok: boolean;
}

export interface LiveMetricsSnapshot {
  timestamp: string;
  uptime_secs: number;
  cpu_global_pct: number;
  ram_total_mb: number;
  ram_used_mb: number;
  ram_available_mb: number;
  process_ram_mb: number;
  api_requests: number;
  avg_api_latency_ms: number;
}

export interface Workspace {
  id: string;
  name: string;
  slug: string;
}

export interface Project {
  id: string;
  workspace_id: string;
  name: string;
  slug: string;
  description: string;
}

export interface Video {
  id: string;
  project_id: string;
  title: string;
  fps: number;
  width: number;
  height: number;
}

export interface RenderArtifact {
  id: string;
  profile: string;
  output_path: string;
  size_bytes: number;
  duration_ms: number;
}

export interface TtsVoice {
  id: string;
  name: string;
  lang: string;
  gender: string;
  provider: string;
  mode: 'local' | 'external';
}

export interface SynthesizeTtsOutput {
  id: string;
  filename: string;
  output_path: string;
  url: string;
  size_bytes: number;
  mode: string;
  provider: string;
  voice: string;
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    headers: { 'Content-Type': 'application/json', ...(init?.headers ?? {}) },
    ...init,
  });
  if (!res.ok) {
    const body = await res.json().catch(() => ({ message: res.statusText }));
    throw new Error(body.message || body.error || `HTTP ${res.status}`);
  }
  if (res.status === 204) return undefined as T;
  return res.json() as Promise<T>;
}

export const api = {
  health: () => request<HealthResponse>('/api/health'),
  metricsLive: () => request<LiveMetricsSnapshot>('/api/metrics/live'),
  listWorkspaces: () => request<Workspace[]>('/api/workspaces'),
  createWorkspace: (name: string) =>
    request<Workspace>('/api/workspaces', { method: 'POST', body: JSON.stringify({ name }) }),
  listProjects: (workspaceId?: string) =>
    request<Project[]>(workspaceId ? `/api/projects?workspace_id=${encodeURIComponent(workspaceId)}` : '/api/projects'),
  createProject: (workspace_id: string, name: string, description?: string) =>
    request<Project>('/api/projects', { method: 'POST', body: JSON.stringify({ workspace_id, name, description }) }),
  listVideos: (projectId: string) => request<Video[]>(`/api/projects/${encodeURIComponent(projectId)}/videos`),
  createVideo: (projectId: string, title: string, width = 1080, height = 1920) =>
    request<Video>(`/api/projects/${encodeURIComponent(projectId)}/videos`, {
      method: 'POST',
      body: JSON.stringify({ title, width, height, fps: 30 }),
    }),
  startRender: (videoId: string, profile = 'draft') =>
    request<{ id: string; status: string }>(`/api/videos/${encodeURIComponent(videoId)}/render`, {
      method: 'POST',
      body: JSON.stringify({ profile }),
    }),
  listRenders: (videoId: string) => request<RenderArtifact[]>(`/api/videos/${encodeURIComponent(videoId)}/renders`),
  listVoices: (mode?: 'local' | 'external', lang?: string) => {
    const p = new URLSearchParams();
    if (mode) p.set('mode', mode);
    if (lang) p.set('lang', lang);
    const qs = p.toString() ? `?${p.toString()}` : '';
    return request<TtsVoice[]>(`/api/tts/voices${qs}`);
  },
  synthesizeTts: (payload: {
    text: string;
    lang: string;
    voice: string;
    rate?: string;
    mode: 'local' | 'external';
    provider: string;
    api_key?: string;
  }) => request<SynthesizeTtsOutput>('/api/tts/synthesize', { method: 'POST', body: JSON.stringify(payload) }),
};
