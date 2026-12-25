const API_BASE = process.env.MOTION_STUDIO_API_URL || 'http://127.0.0.1:4789';

export async function apiRequest<T>(path: string, init?: RequestInit, timeoutMs = 15000): Promise<T> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  try {
    const res = await fetch(`${API_BASE}${path}`, {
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
