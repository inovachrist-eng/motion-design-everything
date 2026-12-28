import { useCallback } from 'react';
import { api } from '@services/api/client';
import { useAsync } from './useAsync';
import { useLive } from './useLive';

/** The films, read again each time a render ends or the program comes back. */
export function useFilms() {
  const { ended, open } = useLive();
  // eslint-disable-next-line react-hooks/exhaustive-deps -- `ended` and `open` are the reasons to read again
  return useAsync(useCallback(() => api.films(), [ended, open]));
}

export function useFilm(id: string) {
  const { ended, remarked } = useLive();
  // eslint-disable-next-line react-hooks/exhaustive-deps -- same reason
  return useAsync(useCallback(() => api.film(id), [id, ended, remarked]));
}
