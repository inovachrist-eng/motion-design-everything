import { Link } from 'react-router-dom';
import { FilmMoment } from '@components/FilmStrip';
import { ago, clock } from '@components/format';
import { t } from '@locales/fr';
import type { Film } from '@services/api/types/Film';

/** Three moments of the film, tucked in the folder and drawn out on hover. */
const cards = [
  { index: 2, rest: 'translate-y-3 -rotate-2 -translate-x-2', out: 'group-hover:-translate-y-2 group-hover:-rotate-6 group-hover:-translate-x-6 group-focus-visible:-translate-y-2 group-focus-visible:-rotate-6 group-focus-visible:-translate-x-6' },
  { index: 9, rest: 'translate-y-2 rotate-2 translate-x-2', out: 'group-hover:-translate-y-2 group-hover:rotate-6 group-hover:translate-x-6 group-focus-visible:-translate-y-2 group-focus-visible:rotate-6 group-focus-visible:translate-x-6' },
  { index: 5, rest: 'translate-y-0', out: 'group-hover:-translate-y-4 group-focus-visible:-translate-y-4' },
];

/** One project is one folder: it looks like one, and opens on what is inside. */
export function FilmsFolder({ film }: { film: Film }) {
  const facts = [film.duration_sec ? clock(film.duration_sec) : undefined, film.videos.length ? t.films.videos(film.videos.length) : t.films.noVideo, ago(film.updated_ms)].filter(Boolean);
  return (
    <Link to={`/films/${film.id}`} className="group block rounded-panel outline-offset-4">
      <div className="relative aspect-[6/5] [perspective:900px]">
        <svg viewBox="0 0 400 300" preserveAspectRatio="none" className="absolute inset-0 size-full text-folder-back" aria-hidden>
          <path fill="currentColor" d="M0 62V40q0-14 14-14h116q8 0 13 6l14 16h229q14 0 14 14v224q0 14-14 14H14q-14 0-14-14z" />
        </svg>
        <div className="absolute inset-x-[9%] top-[11%] aspect-video">
          {film.videos.length > 0 && cards.map((c) => (
            <FilmMoment key={c.index} film={film} index={c.index} className={`absolute inset-0 rounded-md shadow-lift transition-transform duration-500 ease-out ${c.rest} ${c.out}`} />
          ))}
          {film.videos.length === 0 && (
            <div className="absolute inset-0 translate-y-2 rounded-md bg-folder-front p-4 dark:bg-[#2c2c31] shadow-lift transition-transform duration-500 ease-out group-hover:-translate-y-2 group-focus-visible:-translate-y-2">
              <p className="truncate font-mono text-xs text-ink-soft">{film.folder}</p>
              <p className="mt-1 text-sm font-semibold">{film.scene_count ? t.films.scenes(film.scene_count) : t.films.toWrite}</p>
            </div>
          )}
        </div>
        <div className="absolute inset-x-0 bottom-0 origin-bottom rounded-panel border border-line bg-folder-front p-4 transition-transform duration-500 ease-out group-hover:[transform:rotateX(-16deg)] group-focus-visible:[transform:rotateX(-16deg)]">
          <h3 className="line-clamp-2 min-h-[2lh] leading-snug font-semibold">{film.title}</h3>
          <p className="mt-1 truncate text-sm text-ink-soft tabular-nums">{facts.join(' · ')}</p>
        </div>
      </div>
    </Link>
  );
}
