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
  process_cpu_pct: number;
  active_processes: number;
  api_requests: number;
  api_errors: number;
  avg_api_latency_ms: number;
}

export interface Workspace {
  id: string;
  name: string;
  slug: string;
  root_path: string;
  created_at: string;
  updated_at: string;
}

export interface Project {
  id: string;
  workspace_id: string;
  name: string;
  slug: string;
  description: string;
  compact_summary: string;
  created_at: string;
  updated_at: string;
}

export interface ProjectHistoryEntry {
  id: string;
  project_id: string;
  entity_type: string;
  entity_id: string;
  action: string;
  diff_json: string;
  actor: string;
  created_at: string;
}

export type RenderProfile = 'draft' | 'preview' | 'production' | 'high_quality';

export interface Video {
  id: string;
  project_id: string;
  title: string;
  fps: number;
  width: number;
  height: number;
  compact_summary: string;
  created_at: string;
  updated_at: string;
}

export interface Scene {
  id: string;
  video_id: string;
  order_index: number;
  name: string;
  template_id: string;
  duration_frames: number;
  config_json: string;
  content_hash: string;
  updated_at: string;
}

export interface RenderJob {
  id: string;
  video_id: string;
  version_id: string;
  profile: string;
  status: string;
  progress_pct: number;
  error_text: string | null;
  started_at: string;
  finished_at: string | null;
}

export interface RenderArtifact {
  id: string;
  job_id: string;
  version_id: string;
  profile: string;
  output_path: string;
  size_bytes: number;
  duration_ms: number;
  avg_fps: number;
  sha256: string;
  created_at: string;
}

export interface MetricHistoryPoint {
  ts: string;
  cpu_pct: number;
  ram_mb: number;
  process_ram_mb: number;
  api_latency_ms: number;
}

export interface OptimizationRecommendation {
  id: string;
  project_id: string;
  video_id: string;
  severity: string;
  problem: string;
  probable_cause: string;
  proposed_solution: string;
  estimated_gain: string;
  regression_risk: string;
  status: string;
  created_at: string;
}

export interface SharedComponentRecord {
  id: string;
  name: string;
  version: string;
  category: string;
  props_schema_json: string;
  confidence_score: number;
  created_at: string;
}

export interface ComponentSimilarityReport {
  component_a: string;
  component_b: string;
  score: number;
  decision: string;
  suggested_name: string;
  shared_props: string[];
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
  if (res.status === 204) {
    return undefined as T;
  }
  return res.json() as Promise<T>;
}

export const api = {
  health: () => request<HealthResponse>('/api/health'),
  metricsLive: () => request<LiveMetricsSnapshot>('/api/metrics/live'),
  listWorkspaces: () => request<Workspace[]>('/api/workspaces'),
  createWorkspace: (name: string, root_path?: string) =>
    request<Workspace>('/api/workspaces', {
      method: 'POST',
      body: JSON.stringify({ name, root_path }),
    }),
  deleteWorkspace: (id: string) =>
    request<void>(`/api/workspaces/${encodeURIComponent(id)}`, { method: 'DELETE' }),
  listProjects: (workspaceId?: string) => {
    const q = workspaceId ? `?workspace_id=${encodeURIComponent(workspaceId)}` : '';
    return request<Project[]>(`/api/projects${q}`);
  },
  createProject: (workspace_id: string, name: string, description?: string) =>
    request<Project>('/api/projects', {
      method: 'POST',
      body: JSON.stringify({ workspace_id, name, description }),
    }),
  deleteProject: (id: string) =>
    request<void>(`/api/projects/${encodeURIComponent(id)}`, { method: 'DELETE' }),
  projectHistory: (id: string) =>
    request<ProjectHistoryEntry[]>(`/api/projects/${encodeURIComponent(id)}/history`),
  listVideos: (projectId: string) =>
    request<Video[]>(`/api/projects/${encodeURIComponent(projectId)}/videos`),
  createVideo: (projectId: string, title: string) =>
    request<Video>(`/api/projects/${encodeURIComponent(projectId)}/videos`, {
      method: 'POST',
      body: JSON.stringify({ title }),
    }),
  listScenes: (videoId: string) =>
    request<Scene[]>(`/api/videos/${encodeURIComponent(videoId)}/scenes`),
  createScene: (videoId: string, name: string, template_id: string, duration_frames = 60) =>
    request<Scene>(`/api/videos/${encodeURIComponent(videoId)}/scenes`, {
      method: 'POST',
      body: JSON.stringify({ name, template_id, duration_frames }),
    }),
  startRender: (videoId: string, profile: RenderProfile = 'draft') =>
    request<RenderJob>(`/api/videos/${encodeURIComponent(videoId)}/render`, {
      method: 'POST',
      body: JSON.stringify({ profile }),
    }),
  getJob: (jobId: string) => request<RenderJob>(`/api/jobs/${encodeURIComponent(jobId)}`),
  listRenders: (videoId: string) =>
    request<RenderArtifact[]>(`/api/videos/${encodeURIComponent(videoId)}/renders`),
  metricsHistory: (limit = 30) =>
    request<MetricHistoryPoint[]>(`/api/metrics/history?limit=${limit}`),
  listRecommendations: (projectId?: string) => {
    const q = projectId ? `?project_id=${encodeURIComponent(projectId)}` : '';
    return request<OptimizationRecommendation[]>(`/api/recommendations${q}`);
  },
  searchComponents: (q?: string, category?: string) => {
    const params = new URLSearchParams();
    if (q) params.set('q', q);
    if (category) params.set('category', category);
    const qs = params.toString() ? `?${params.toString()}` : '';
    return request<SharedComponentRecord[]>(`/api/components/registry${qs}`);
  },
  compareExternalProjects: (project_a_path: string, project_b_path: string) =>
    request<ComponentSimilarityReport[]>('/api/components/compare', {
      method: 'POST',
      body: JSON.stringify({ project_a_path, project_b_path }),
    }),
};

export function connectMetricsSocket(
  onMetrics: (snap: LiveMetricsSnapshot) => void,
  onStatus: (connected: boolean) => void,
): () => void {
  const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  const wsUrl = `${protocol}//${window.location.host}/api/ws`;
  let socket: WebSocket | null = null;
  let closed = false;
  let timer: number | undefined;

  const connect = () => {
    if (closed) return;
    socket = new WebSocket(wsUrl);
    socket.onopen = () => onStatus(true);
    socket.onclose = () => {
      onStatus(false);
      if (!closed) {
        timer = window.setTimeout(connect, 3000);
      }
    };
    socket.onerror = () => onStatus(false);
    socket.onmessage = (ev) => {
      try {
        const msg = JSON.parse(ev.data);
        if (msg.type === 'metrics' && msg.data) {
          onMetrics(msg.data as LiveMetricsSnapshot);
        }
      } catch {
        // ignore malformed frames
      }
    };
  };

  connect();

  return () => {
    closed = true;
    if (timer) window.clearTimeout(timer);
    socket?.close();
  };
}
