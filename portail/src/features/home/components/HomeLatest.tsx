import { ArrowRight } from 'lucide-react';
import { Link } from 'react-router-dom';
import { FilmMoment } from '@components/FilmStrip';
import { ago, clock } from '@components/format';
import { t } from '@locales/fr';
import type { Film } from '@services/api/types/Film';

export function HomeLatest({ films }: { films: Film[] }) {
  return (
    <section>
      <h2 className="mb-3">{t.home.latest}</h2>
      <ul className="-mx-2 flex flex-col gap-1">
        {films.map((f) => (
          <li key={f.id}>
            <Link to={`/films/${f.id}`} className="flex items-center gap-3.5 rounded-panel p-2 transition-colors hover:bg-sunken">
              <FilmMoment film={f} index={5} className="aspect-video w-28 shrink-0 rounded-control" />
              <span className="min-w-0"><span className="line-clamp-2 text-sm leading-snug font-semibold">{f.title}</span><span className="mt-0.5 block text-sm text-ink-soft tabular-nums">{f.duration_sec ? `${clock(f.duration_sec)} · ` : ''}{ago(f.updated_ms)}</span></span>
            </Link>
          </li>
        ))}
      </ul>
      <Link to="/films" className="mt-3 inline-flex items-center gap-1.5 text-sm font-semibold underline-offset-4 hover:underline">{t.home.all}<ArrowRight className="size-4" aria-hidden /></Link>
    </section>
  );
}
