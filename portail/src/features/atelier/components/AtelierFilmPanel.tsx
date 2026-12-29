import { X } from 'lucide-react';
import { Button, ButtonLink } from '@components/Button';
import { ago } from '@components/format';
import { t } from '@locales/index';
import { pictureUrl } from '@services/api/client';
import type { AtelierCard } from '@services/api/types/AtelierCard';
import type { AtelierFilm } from '@services/api/types/AtelierFilm';
import { AtelierCardRow } from './AtelierCardRow';

/** What one project left to the next ones, and what it was given. */
export function AtelierFilmPanel({ film, known, onChoose }: { film: AtelierFilm; known: Map<string, AtelierCard>; onChoose: (id?: string) => void }) {
  const list = (ids: string[]) => [...new Set(ids)].flatMap((id) => known.get(id) ?? []).sort((a, b) => b.life - a.life);
  const kept = [...known.values()].filter((c) => c.films.includes(film.id) && !film.used.includes(c.id) && !film.made.includes(c.id)).map((c) => c.id);
  const parts = [[t.atelier.made, list([...kept, ...film.made])], [t.atelier.used, list(film.used)]] as const;
  return (
    <article className="flex flex-col gap-6">
      <header>
        <div className="relative mb-4">{film.has_video && <img src={pictureUrl(film)} alt="" className="aspect-video w-full rounded-control object-cover" />}<Button className={`px-2.5 ${film.has_video ? 'absolute top-2 right-2' : 'float-right'}`} aria-label={t.atelier.close} onClick={() => onChoose()}><X className="size-5" aria-hidden /></Button></div>
        <h2 className="font-title text-2xl leading-tight break-words">{film.title}</h2>
        <p className="mt-1 text-sm text-ink-soft">{ago(film.updated_ms)}</p>
      </header>
      {parts.map(([title, cards]) => cards.length > 0 && <section key={title}><h3 className="mb-1 text-sm font-semibold">{title}</h3>{cards.map((c) => <AtelierCardRow key={c.id} card={c} films={[film]} onChoose={onChoose} />)}</section>)}
      <ButtonLink to={`/creations/${film.id}`} className="self-start">{t.atelier.seeFilm}</ButtonLink>
    </article>
  );
}
