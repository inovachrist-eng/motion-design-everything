import { Link } from 'react-router-dom';
import { FilmMoment } from '@components/FilmStrip';
import { LivePicture } from '@components/LivePicture';
import { ago, clock } from '@components/format';
import { t } from '@locales/index';
import type { Film } from '@services/api/types/Film';
import type { Render } from '@services/api/types/Render';

/** Three moments of the film, tucked in the folder and drawn out on hover. */
const cards = [
  { index: 2, rest: 'translate-y-3 -rotate-2 -translate-x-2', out: 'group-hover:-translate-y-2 group-hover:-rotate-6 group-hover:-translate-x-6 group-focus-visible:-translate-y-2 group-focus-visible:-rotate-6 group-focus-visible:-translate-x-6' },
  { index: 9, rest: 'translate-y-2 rotate-2 translate-x-2', out: 'group-hover:-translate-y-2 group-hover:rotate-6 group-hover:translate-x-6 group-focus-visible:-translate-y-2 group-focus-visible:rotate-6 group-focus-visible:translate-x-6' },
  { index: 5, rest: 'translate-y-0', out: 'group-hover:-translate-y-4 group-focus-visible:-translate-y-4' },
];

/** One creation is one folder: it opens on what is inside, and shows what is being drawn in it. */
export function CreationsFolder({ film, render }: { film: Film; render?: Render }) {
  const live = render?.status === 'running' ? render : undefined;
  const waits = render?.status === 'queued';
  const failed = render?.status === 'failed';
  const facts = [film.duration_sec ? clock(film.duration_sec) : undefined, film.videos.length ? t.creations.videos(film.videos.length) : t.creations.noVideo, ago(film.updated_ms)].filter(Boolean);
  return (
    <Link to={`/creations/${film.id}`} className="group block rounded-panel outline-offset-4">
      <div className="relative aspect-[6/5] [perspective:900px]">
        <svg viewBox="0 0 400 300" preserveAspectRatio="none" className="absolute inset-0 size-full text-folder-back" aria-hidden>
          <path fill="currentColor" d="M0 62V40q0-14 14-14h116q8 0 13 6l14 16h229q14 0 14 14v224q0 14-14 14H14q-14 0-14-14z" />
        </svg>
        <div className="absolute inset-x-[9%] top-[11%] aspect-video">
          {live && <LivePicture render={live} film={film} cover className="absolute inset-0 -translate-y-1 rounded-md shadow-lift transition-transform duration-500 ease-out group-hover:-translate-y-4" />}
          {!live && film.videos.length > 0 && cards.map((c) => (
            <FilmMoment key={c.index} film={film} index={c.index} className={`absolute inset-0 rounded-md shadow-lift transition-transform duration-500 ease-out ${c.rest} ${c.out}`} />
          ))}
          {!live && film.videos.length === 0 && (
            <div className="absolute inset-0 translate-y-2 rounded-md bg-folder-front p-4 dark:bg-[#2c2c31] shadow-lift transition-transform duration-500 ease-out group-hover:-translate-y-2 group-focus-visible:-translate-y-2">
              <p className="truncate font-mono text-xs text-ink-soft">{film.folder}</p>
              <p className="mt-1 text-sm font-semibold">{film.scene_count ? t.creations.scenes(film.scene_count) : t.creations.toWrite}</p>
            </div>
          )}
        </div>
        <div className="absolute inset-x-0 bottom-0 origin-bottom rounded-panel border border-line bg-folder-front p-4 transition-transform duration-500 ease-out group-hover:[transform:rotateX(-16deg)] group-focus-visible:[transform:rotateX(-16deg)]">
          <h3 className="line-clamp-2 min-h-[2lh] leading-snug font-semibold">{film.title}</h3>
          {live ? <p className="mt-1 flex items-center gap-2 text-sm font-semibold tabular-nums"><span className="breathe size-2 rounded-full bg-bad" aria-hidden />{t.status.running}, {live.progress} %</p>
            : waits ? <p className="mt-1 truncate text-sm font-semibold text-live">{t.creations.waiting}</p>
            : failed ? <p className="mt-1 truncate text-sm font-semibold text-bad">{t.creations.failed}</p>
            : <p className="mt-1 truncate text-sm text-ink-soft tabular-nums">{facts.join(' · ')}</p>}
        </div>
      </div>
    </Link>
  );
}
