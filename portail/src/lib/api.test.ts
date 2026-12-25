import { afterEach, describe, expect, it, vi } from 'vitest';
import { api } from './api';

describe('Portail API client', () => {
  afterEach(() => vi.restoreAllMocks());

  it('fetches TTS voices list', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue(
        new Response(
          JSON.stringify([
            { id: 'fr-FR-HenriNeural', name: 'Henri', lang: 'fr-FR', gender: 'male', provider: 'local-neural', mode: 'local' },
          ]),
          { status: 200, headers: { 'Content-Type': 'application/json' } },
        ),
      ),
    );

    const voices = await api.listVoices('local', 'fr');
    expect(voices).toHaveLength(1);
    expect(voices[0].mode).toBe('local');
  });
});
