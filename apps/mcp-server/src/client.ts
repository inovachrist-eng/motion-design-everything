import path from 'node:path';

const API_BASE = process.env.MOTION_STUDIO_API_URL || 'http://127.0.0.1:4789';

export async function apiRequest<T>(route: string, init?: RequestInit, timeoutMs = 15000): Promise<T> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  try {
    const res = await fetch(`${API_BASE}${route}`, {
      headers: { 'Content-Type': 'application/json', ...(init?.headers ?? {}) },
      signal: controller.signal,
      ...init,
    });
    if (!res.ok) {
      const body = await res.json().catch(() => ({ message: res.statusText }));
      throw new Error(body.message || body.error || `HTTP ${res.status}`);
    }
    if (res.status === 204) return undefined as T;
    return (await res.json()) as T;
  } finally {
    clearTimeout(timer);
  }
}

let toolsAreThere = false;
/**
 * The downloaded program carries its own FFmpeg, Node and browser: every tool started from here uses them.
 * On a developer's computer nothing changes. Tried again while the program is closed.
 */
export async function useProgramTools(): Promise<void> {
  if (toolsAreThere) return;
  const system = await apiRequest<{ portable: boolean; data_folder: string; tools: { name: string; path: string | null }[] }>('/api/system');
  if (!system.portable) { toolsAreThere = true; return; }
  const at = (name: string) => system.tools.find((t) => t.name === name)?.path ?? '';
  const folders = [at('ffmpeg'), at('node')].filter((p) => path.isAbsolute(p)).map((p) => path.dirname(p));
  const now = (process.env.PATH ?? '').split(path.delimiter);
  process.env.PATH = [...folders.filter((f) => !now.includes(f)), ...now].join(path.delimiter);
  process.env.MDE_CACHE_DIR = path.join(system.data_folder, 'cache', 'moteur');
  // The browser arrives with the first render: until then, ask again.
  if (at('navigateur')) { process.env.CHROME_PATH = at('navigateur'); toolsAreThere = true; }
}

export function paginate<T>(items: T[], limit = 20, offset = 0): { total: number; items: T[] } {
  const safeLimit = Math.min(Math.max(1, limit), 100);
  const safeOffset = Math.max(0, offset);
  return {
    total: items.length,
    items: items.slice(safeOffset, safeOffset + safeLimit),
  };
}

export function compactJson(data: unknown): string {
  return JSON.stringify(data);
}
