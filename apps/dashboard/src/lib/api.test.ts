import { afterEach, describe, expect, it, vi } from 'vitest';
import { api } from './api';

describe('Motion Studio API client', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('fetches health payload', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue(
        new Response(
          JSON.stringify({
            status: 'ok',
            app: 'Motion Studio',
            version: '0.1.0',
            bind_addr: '127.0.0.1:4789',
            uptime_secs: 12,
            db_ok: true,
          }),
          { status: 200, headers: { 'Content-Type': 'application/json' } },
        ),
      ),
    );

    const health = await api.health();
    expect(health.status).toBe('ok');
    expect(health.db_ok).toBe(true);
  });

  it('propagates structured API error messages', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue(
        new Response(
          JSON.stringify({
            code: 'NOT_FOUND',
            message: 'not found: project xyz',
            request_id: '01TEST',
          }),
          { status: 404, headers: { 'Content-Type': 'application/json' } },
        ),
      ),
    );

    await expect(api.deleteProject('xyz')).rejects.toThrow('not found: project xyz');
  });

  it('handles 204 No Content cleanly', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response(null, { status: 204 })));
    await expect(api.deleteWorkspace('ws-1')).resolves.toBeUndefined();
  });
});
