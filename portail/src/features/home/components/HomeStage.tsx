import { Play } from 'lucide-react';
import { Link, useNavigate } from 'react-router-dom';
import { ButtonLink } from '@components/Button';
import { FilmStrip } from '@components/FilmStrip';
import { ago, clock } from '@components/format';
import { t } from '@locales/fr';
import { pictureUrl } from '@services/api/client';
import type { Film } from '@services/api/types/Film';

/** The newest video, as large as the page allows, and under it the whole film laid flat. */
export function HomeStage({ film }: { film: Film }) {
  const go = useNavigate();
  const length = film.duration_sec ?? 0;
  const from = (part: number) => `/films/${film.id}?a=${Math.floor(part * length)}`;
  return (
    <section aria-label={film.title}>
      <Link to={`/films/${film.id}?a=0`} aria-label={`${t.home.watch} : ${film.title}`} className="group relative block aspect-video overflow-hidden rounded-panel bg-black">
        <img src={pictureUrl(film)} alt="" className="size-full object-cover transition-transform duration-700 ease-out group-hover:scale-[1.02]" />
        <span className="absolute bottom-4 left-4 grid size-14 place-items-center rounded-full bg-white text-black shadow-lift transition-transform duration-300 ease-out group-hover:scale-110"><Play className="size-6 translate-x-0.5 fill-current" aria-hidden /></span>
        {length > 0 && <span className="absolute right-4 bottom-4 rounded-control bg-black/75 px-2 py-1 text-sm font-semibold text-white tabular-nums">{clock(length)}</span>}
      </Link>
      <div className="mt-2"><FilmStrip film={film} onPick={(p) => void go(from(p))} label={(p) => t.film.from(clock(p * length))} /></div>
      <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
        <div className="min-w-0"><h2 className="font-title text-2xl leading-tight tracking-tight">{film.title}</h2><p className="mt-1 text-sm text-ink-soft">{film.videos[0]?.name} · {ago(film.updated_ms)}</p></div>
        <ButtonLink to={`/films/${film.id}`}>{t.home.openFilm}</ButtonLink>
      </div>
    </section>
  );
}
