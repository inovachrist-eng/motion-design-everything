import { FolderPlus, Search } from 'lucide-react';
import { useMemo, useState } from 'react';
import { Button } from '@components/Button';
import { Bone } from '@components/Notice';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/index';
import type { Film } from '@services/api/types/Film';
import type { Render } from '@services/api/types/Render';
import { CreationsFolder } from './CreationsFolder';

const plain = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const grid = 'grid grid-cols-1 gap-x-7 gap-y-10 min-[480px]:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4';
const filters = ['all', 'live', 'fix', 'done'] as const;
type Filter = (typeof filters)[number];

/** Where a creation stands: its last render says it, unless a newer video exists. */
const stateOf = (film: Film, last?: Render): Filter =>
  last?.status === 'running' || last?.status === 'queued' ? 'live' : last?.status === 'failed' ? 'fix' : film.videos.length ? 'done' : 'all';

export function CreationsCollection({ films, loading, onCreate }: { films?: Film[]; loading: boolean; onCreate: () => void }) {
  const { queue } = useLive();
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<Filter>('all');
  const all = useMemo(() => {
    const last = new Map<string, Render>();
    // What runs comes first in the queue, then the newest.
    for (const r of queue?.renders ?? []) if (!last.has(r.film_id)) last.set(r.film_id, r);
    return films?.map((film) => { const render = last.get(film.id); return { film, render, state: stateOf(film, render) }; });
  }, [films, queue]);
  if (loading) return <div className={grid}>{Array.from({ length: 8 }, (_, i) => <Bone key={i} className="aspect-[6/5]" />)}</div>;
  if (!all) return null;
  if (!all.length) return (
    <div className="max-w-xl py-4"><h2 className="font-title text-2xl">{t.creations.none}</h2><p className="mt-2 mb-6 text-ink-soft">{t.creations.noneHelp}</p><Button kind="main" onClick={onCreate}><FolderPlus className="size-4" aria-hidden />{t.creations.create}</Button></div>
  );
  const count = (f: Filter) => (f === 'all' ? all.length : all.filter((x) => x.state === f).length);
  const shown = all.filter((x) => (filter === 'all' || x.state === filter) && plain(`${x.film.title} ${x.film.folder}`).includes(plain(query.trim())));
  return (
    <section aria-label={t.home.title}>
      <div className="mb-7 flex flex-wrap items-center gap-x-6 gap-y-3">
        <div role="group" aria-label={t.creations.filter} className="flex flex-wrap items-baseline gap-x-5 gap-y-1">
          {filters.filter((f) => f === 'all' || count(f) > 0).map((f) => (
            <button key={f} type="button" aria-pressed={filter === f} onClick={() => setFilter(f)} className={`py-1 font-title text-xl font-semibold tracking-tight transition-colors ${filter === f ? 'text-ink' : 'text-ink-soft/70 hover:text-ink'}`}>{t.creations.filters[f]}<sup className="ml-1 font-sans text-xs font-semibold tabular-nums">{count(f)}</sup></button>
          ))}
        </div>
        <div className="flex w-full items-center gap-2 sm:ml-auto sm:w-auto">
          {all.length > 4 && <label className="relative min-w-0 flex-1"><Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-ink-soft" aria-hidden /><input type="search" value={query} onChange={(e) => setQuery(e.target.value)} placeholder={t.creations.search} aria-label={t.creations.search} className="h-10 w-full rounded-full bg-sunken pr-3 pl-9 text-sm placeholder:text-ink-soft sm:w-56" /></label>}
          <Button kind="main" onClick={onCreate}><FolderPlus className="size-4" aria-hidden />{t.creations.create}</Button>
        </div>
      </div>
      {shown.length > 0 ? <div className={grid}>{shown.map((x) => <CreationsFolder key={x.film.id} film={x.film} render={x.render} />)}</div>
        : <div className="flex flex-wrap items-center gap-4 py-6"><p>{t.creations.noMatch}</p><Button onClick={() => { setQuery(''); setFilter('all'); }}>{t.creations.showAll}</Button></div>}
    </section>
  );
}
