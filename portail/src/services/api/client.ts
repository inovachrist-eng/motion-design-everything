/** The only place that talks to the program. */
import type { ArchiveAtelier } from './types/ArchiveAtelier';
import type { AtelierAdvice } from './types/AtelierAdvice';
import type { AtelierCard } from './types/AtelierCard';
import type { AtelierFound } from './types/AtelierFound';
import type { AtelierItem } from './types/AtelierItem';
import type { AtelierView } from './types/AtelierView';
import type { ChangeWorkspace } from './types/ChangeWorkspace';
import type { CreatedFilm } from './types/CreatedFilm';
import type { CreateFilm } from './types/CreateFilm';
import type { Film } from './types/Film';
import type { FilmDetail } from './types/FilmDetail';
import type { FilmWorkspace } from './types/FilmWorkspace';
import type { QueueSettings } from './types/QueueSettings';
import type { QueueState } from './types/QueueState';
import type { Render } from './types/Render';
import type { RenderDetail } from './types/RenderDetail';
import type { StartFilmRender } from './types/StartFilmRender';
import type { SystemState } from './types/SystemState';
import type { SpeechAsk, Speech, Voice } from './voice-types';

/** `code` comes from the program; `OFFLINE` and `TIMEOUT` are ours. The page turns it into words. */
export class ApiError extends Error {
  readonly code: string;
  constructor(code: string, message: string) {
    super(message);
    this.code = code;
  }
}

async function call<T>(path: string, method = 'GET', body?: unknown, timeoutMs = 20_000): Promise<T> {
  let res: Response;
  try {
    res = await fetch(`/api${path}`, {
      method,
      signal: AbortSignal.timeout(timeoutMs),
      ...(body === undefined ? {} : { headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) }),
    });
  } catch (e) {
    throw new ApiError(e instanceof DOMException && e.name === 'TimeoutError' ? 'TIMEOUT' : 'OFFLINE', String(e));
  }
  if (!res.ok) {
    const said = (await res.json().catch(() => ({}))) as { code?: string; message?: string };
    // The development server answers 5xx itself when the program is closed.
    throw new ApiError(said.code ?? (res.status >= 500 ? 'OFFLINE' : 'UNKNOWN'), said.message ?? res.statusText);
  }
  return (await res.json()) as T;
}

const at = encodeURIComponent;

export const api = {
  system: () => call<SystemState>('/system'),
  fetchBrowser: () => call<SystemState>('/system/browser', 'POST', undefined, 1_800_000),
  workspace: () => call<FilmWorkspace>('/film-workspace'),
  setWorkspace: (ask: ChangeWorkspace) => call<FilmWorkspace>('/film-workspace', 'PUT', ask),
  films: () => call<Film[]>('/films'),
  film: (id: string) => call<FilmDetail>(`/films/${at(id)}`),
  createFilm: (ask: CreateFilm) => call<CreatedFilm>('/films', 'POST', ask),
  openFolder: (id: string) => call<CreatedFilm>(`/films/${at(id)}/open`, 'POST'),
  startRender: (filmId: string, ask: StartFilmRender) => call<Render>(`/films/${at(filmId)}/renders`, 'POST', ask),
  queue: () => call<QueueState>('/queue'),
  setQueue: (ask: QueueSettings) => call<QueueState>('/queue', 'PATCH', ask),
  render: (id: string) => call<RenderDetail>(`/renders/${at(id)}`),
  cancelRender: (id: string) => call<Render>(`/renders/${at(id)}/cancel`, 'POST'),
  atelier: () => call<AtelierView>('/atelier'),
  atelierItem: (id: string) => call<AtelierItem>(`/atelier/items/${at(id)}`),
  searchAtelier: (q: string) => call<AtelierFound[]>(`/atelier/search?${new URLSearchParams({ q, limit: '20' })}`),
  tidyAtelier: () => call<AtelierAdvice[]>('/atelier/tidy'),
  archiveAtelier: (id: string, ask: ArchiveAtelier) => call<AtelierCard>(`/atelier/items/${at(id)}/archive`, 'POST', ask),
  openAtelier: (id?: string) => call<CreatedFilm>(id ? `/atelier/items/${at(id)}/open` : '/atelier/open', 'POST'),
  voices: (mode: Voice['mode'], lang?: string) => call<Voice[]>(`/tts/voices?${new URLSearchParams({ mode, ...(lang ? { lang } : {}) })}`),
  speak: (ask: SpeechAsk) => call<Speech>('/tts/synthesize', 'POST', ask, 180_000),
};

/** `v` changes with the film, so an old picture is never shown for a new video. */
export const pictureUrl = (film: Pick<Film, 'id' | 'updated_ms'>, strip = false) => `/api/films/${at(film.id)}/picture?strip=${strip}&v=${film.updated_ms}`;
export const videoUrl = (filmId: string, index: number) => `/api/films/${at(filmId)}/videos/${index}`;
