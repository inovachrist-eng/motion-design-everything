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
