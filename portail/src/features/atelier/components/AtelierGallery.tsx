import { t } from '@locales/index';
import type { AtelierCard } from '@services/api/types/AtelierCard';
import type { AtelierFilm } from '@services/api/types/AtelierFilm';
import { kinds } from '../data/kinds';
import { saysItself } from '../data/pictures';
import { AtelierShow } from './AtelierShow';

/** Everything to see at once, kind by kind: what was learnt here first, then what the library lends. */
export function AtelierGallery({ cards, films, chosen, className = '', onChoose }: { cards: AtelierCard[]; films: AtelierFilm[]; chosen?: string; className?: string; onChoose: (id: string) => void }) {
  return (
    <div className={`flex flex-col gap-12 ${className}`}>
      {kinds.map(({ kind }) => ({ kind, all: cards.filter((c) => c.kind === kind).sort((a, b) => Number(a.given) - Number(b.given) || b.life - a.life || a.name.localeCompare(b.name)) })).filter((g) => g.all.length).map(({ kind, all }) => (
        <section key={kind} aria-label={t.atelier.kinds[kind]}>
          <h2 className="mb-4">{t.atelier.kinds[kind]} <span className="font-normal text-ink-soft tabular-nums">{all.length}</span></h2>
          <ul className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,15rem),1fr))] gap-x-5 gap-y-8">
            {all.map((card) => (
              <li key={card.id} className="group relative">
                <AtelierShow card={card} films={films} />
                <button type="button" aria-current={chosen === card.id || undefined} onClick={() => onChoose(card.id)} className="mt-2.5 block w-full text-left text-sm font-semibold decoration-line-strong underline-offset-4 after:absolute after:inset-0 after:rounded-panel group-hover:underline focus-visible:outline-none focus-visible:after:outline-2 focus-visible:after:outline-offset-4 focus-visible:after:outline-live aria-[current]:underline">{card.name}</button>
                {!saysItself(card) && <p className="mt-0.5 line-clamp-2 text-[0.8125rem] text-ink-soft">{card.summary}</p>}
                {!card.given && <p className="mt-0.5 text-[0.8125rem] text-ink-soft">{t.atelier.state[card.state]}</p>}
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}
