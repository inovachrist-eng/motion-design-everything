import { afterEach, expect, it, vi } from 'vitest';
import { api, pictureUrl } from './client';

afterEach(() => vi.unstubAllGlobals());
const answer = (body: unknown, status = 200) => vi.stubGlobal('fetch', vi.fn(async () => new Response(JSON.stringify(body), { status })));

it('gives the code of the program, and says when it is closed', async () => {
  answer({ code: 'NOT_FOUND', message: 'film x' }, 404);
  await expect(api.film('x')).rejects.toMatchObject({ code: 'NOT_FOUND' });
  answer('', 502);
  await expect(api.films()).rejects.toMatchObject({ code: 'OFFLINE' });
  vi.stubGlobal('fetch', vi.fn(async () => { throw new TypeError('fetch failed'); }));
  await expect(api.films()).rejects.toMatchObject({ code: 'OFFLINE' });
});
it('never sends an unsafe address', async () => {
  answer([]);
  await api.film('a/../b');
  expect(vi.mocked(fetch).mock.calls[0][0]).toBe('/api/films/a%2F..%2Fb');
  expect(pictureUrl({ id: 'a', updated_ms: 3 }, true)).toBe('/api/films/a/picture?strip=true&v=3');
});
