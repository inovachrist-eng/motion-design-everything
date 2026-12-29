import { Crosshair, FolderOpen, LayoutGrid, Search, Waypoints, X } from 'lucide-react';
import { useCallback, useDeferredValue, useEffect, useMemo, useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { Button } from '@components/Button';
import { field } from '@components/field';
import { ago, recent } from '@components/format';
import { Bone, ErrorNotice } from '@components/Notice';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/index';
import { api } from '@services/api/client';
import type { Activity } from '@services/api/types/Activity';
import type { AtelierKind } from '@services/api/types/AtelierKind';
import { kinds } from '../data/kinds';
import { AtelierCardRow } from './AtelierCardRow';
import { AtelierDetail } from './AtelierDetail';
import { AtelierFilmPanel } from './AtelierFilmPanel';
import { AtelierGallery } from './AtelierGallery';
import { AtelierNetwork, type Cover, type Thought } from './AtelierNetwork';
import { AtelierThoughts } from './AtelierThoughts';

/** What the AI does here that is worth a path of light. */
const thinks = (a: Activity) => a.tool.startsWith('atelier_') || a.tool === 'project_create';
const asThought = (a: Activity): Thought => ({ key: `${a.id}`, words: a.words, items: a.items });
const FRESH = 20_000;
const matches = (q: string) => window.matchMedia(q).matches;
const pill = 'flex h-9 shrink-0 items-center gap-1.5 rounded-full px-3 text-[0.8125rem] font-medium transition-colors';

export function AtelierContent() {
  const { data, error, reload } = useAsync(api.atelier);
  const [params, setParams] = useSearchParams();
  const [query, setQuery] = useState('');
  const [kind, setKind] = useState<AtelierKind>();
  const [asList, setAsList] = useState(false);
  const [lent, setLent] = useState(false);
  const [thread, setThread] = useState(false);
  const [away, setAway] = useState(false);
  const [whole, setWhole] = useState(0);
  const asked = useDeferredValue(query.trim());
  const search = useAsync(useCallback(() => (asked ? api.searchAtelier(asked) : Promise.resolve(undefined)), [asked]));
  const advice = useAsync(useCallback(() => (data ? api.tidyAtelier() : Promise.resolve([])), [data]));
  const open = useAction(useCallback(() => api.openAtelier(), []));
  const { activity, ended } = useLive();
  const thoughts = useMemo(() => activity.filter(thinks).slice(0, 30), [activity]);
  const [again, setAgain] = useState<{ id: number; thought: Thought; after?: number }>();
  const newest = thoughts[0];
  // The latest thought of the AI, unless the person asked to see a former one since.
  const live = useMemo(() => (newest && recent(newest.ms, FRESH) ? { id: newest.id, thought: asThought(newest) } : undefined), [newest]);
  const thinking = again && again.after === newest?.id ? again : live;
  const wrote = thoughts.find((a) => a.tool !== 'atelier_search')?.id;
  // A project was written, or something kept: it is born on screen at once.
  useEffect(() => { if (wrote || ended) reload(); }, [wrote, ended, reload]);

  const known = useMemo(() => new Map(data?.cards.map((c) => [c.id, c])), [data]);
  const aimed = params.get('fiche') ?? '';
  const card = known.get(aimed);
  const film = data?.films.find((f) => `film:${f.id}` === aimed);
  const chosen = card || film ? aimed : undefined;
  const choose = useCallback((id?: string) => { setThread(false); setParams(id ? { fiche: id } : {}, { replace: true }); }, [setParams]);
  useEffect(() => {
    const key = (e: KeyboardEvent) => e.key === 'Escape' && choose();
    // The AI may add something while the page is open.
    const back = () => document.visibilityState === 'visible' && reload();
    window.addEventListener('keydown', key);
    document.addEventListener('visibilitychange', back);
    return () => { window.removeEventListener('keydown', key); document.removeEventListener('visibilitychange', back); };
  }, [choose, reload]);

  const found = asked ? search.data : undefined;
  // What was learnt, and what the library lent to a film. The rest of the library only comes when it is called.
  const shown = useMemo(() => {
    const called = new Set([...(found?.map((f) => f.card.id) ?? []), ...(thinking?.thought.items ?? []), aimed]);
    return (data?.cards ?? []).filter((c) => lent || !c.given || c.films.length > 0 || called.has(c.id));
  }, [data, lent, found, thinking, aimed]);
  // A project that taught nothing yet has nothing to show here; its place is the page of creations.
  const films = useMemo(() => { const full = new Set(data?.cards.flatMap((c) => c.films)); return (data?.films ?? []).filter((f) => full.has(f.id)); }, [data]);
  const kept = useMemo(() => {
    if (!found && !kind) return undefined;
    return new Set((found?.map((f) => f.card) ?? data?.cards ?? []).filter((c) => !kind || c.kind === kind).map((c) => c.id));
  }, [found, kind, data]);

  const wide = matches('(min-width: 1024px)');
  const panel = Boolean(chosen || asked || thread);
  const cover = useMemo<Cover>(() => ({ top: wide ? 92 : 150, right: wide && panel ? 412 : 20, bottom: wide ? 84 : panel ? Math.round(window.innerHeight * 0.52) : 120, left: 20 }), [wide, panel]);

  if (!data) return <div data-full className="relative h-[calc(100dvh-3.5rem)] p-6 md:h-dvh"><h1 className="mb-4">{t.atelier.title}</h1><ErrorNotice error={error} retry={reload} />{!error && <Bone className="h-[70dvh]" />}</div>;
  const learnt = data.cards.filter((c) => !c.given);
  const empty = !learnt.length && !films.length && !lent;
  const rows = (found ?? shown.map((c) => ({ card: c, why: undefined }))).filter((f) => !kept || kept.has(f.card.id));
  const present = kinds.filter((k) => shown.some((c) => c.kind === k.kind));
  const close = () => { setQuery(''); choose(); };
  return (
    <div data-full className="relative h-[calc(100dvh-3.5rem)] overflow-hidden md:h-dvh">
      <title>{`${t.atelier.title} · ${t.app}`}</title>
      {empty ? (
        <section className="grid h-full place-content-center justify-items-center px-6 text-center">
          <span aria-hidden className="breathe mb-8 size-4 rounded-full bg-ink" />
          <h2 className="font-title text-3xl">{t.atelier.none}</h2><p className="mt-3 max-w-[46ch] text-ink-soft">{t.atelier.noneHelp}</p>
        </section>
      ) : asList
        ? <div className={`h-full overflow-auto px-4 pt-40 pb-24 sm:px-8 lg:pt-28 ${panel ? 'lg:pr-[430px]' : ''}`}><AtelierGallery cards={rows.map((r) => r.card)} films={data.films} chosen={chosen} onChoose={choose} /></div>
        : <AtelierNetwork films={films} cards={shown} bonds={data.bonds} kept={kept} chosen={chosen} thought={thinking?.thought} cover={cover} whole={whole} onChoose={choose} onAway={setAway} />}

      <header className="pointer-events-none absolute inset-x-0 top-0 flex flex-wrap items-start justify-between gap-x-6 gap-y-3 p-4 sm:px-8 sm:pt-6">
        <div><h1>{t.atelier.title}</h1>{!empty && <p className="mt-1 text-ink-soft">{t.atelier.learnt(learnt.length, films.length)}</p>}</div>
        <div className="pointer-events-auto flex max-w-full items-center gap-2">
          <label className="relative min-w-0"><Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-ink-soft" aria-hidden /><input type="search" value={query} onChange={(e) => { setQuery(e.target.value); choose(); }} placeholder={t.atelier.search} aria-label={t.atelier.search} className={`${field} h-10 w-60 max-w-full py-0 pl-9`} /></label>
          <Button className="px-3" aria-pressed={asList} aria-label={asList ? t.atelier.asNetwork : t.atelier.asList} title={asList ? t.atelier.asNetwork : t.atelier.asList} onClick={() => { if (!asList) setLent(true); setAsList(!asList); }}>{asList ? <Waypoints className="size-4" aria-hidden /> : <LayoutGrid className="size-4" aria-hidden />}</Button>
          <Button className="px-3" disabled={open.busy} onClick={() => open.run()} aria-label={t.atelier.open} title={`${t.atelier.open} : ${data.path}`}><FolderOpen className="size-4" aria-hidden /></Button>
        </div>
        <div className="pointer-events-auto w-full empty:hidden"><ErrorNotice error={open.error ?? search.error} /></div>
      </header>

      {!asList && live && live === thinking && live.thought.words && <p key={live.id} role="status" className="atelier-arrive pointer-events-none absolute bottom-20 left-1/2 max-w-[min(80%,34rem)] -translate-x-1/2 truncate rounded-full bg-primary px-4 py-2 text-sm font-semibold text-on-primary shadow-lift">{live.thought.words}{!live.thought.items.length && `, ${t.atelier.reached(0)}`}</p>}

      <footer className={`absolute inset-x-0 bottom-0 flex flex-wrap items-center gap-x-4 gap-y-1 px-3 pb-3 sm:px-6 sm:pb-4 ${panel ? 'max-lg:hidden lg:right-[404px]' : ''}`}>
        <ul className="flex max-w-full items-center overflow-x-auto [scrollbar-width:none]" aria-label={t.atelier.filter}>
          {present.map(({ kind: k, Icon }) => (
            <li key={k}><button type="button" aria-pressed={kind === k} onClick={() => setKind(kind === k ? undefined : k)} className={`${pill} ${kind === k ? 'bg-primary text-on-primary' : 'text-ink-soft hover:bg-sunken hover:text-ink'}`}><Icon className="size-4" aria-hidden />{t.atelier.kinds[k]}<span className="tabular-nums opacity-65">{shown.filter((c) => c.kind === k).length}</span></button></li>
          ))}
        </ul>
        <button type="button" aria-pressed={lent} onClick={() => setLent(!lent)} title={t.atelier.libraryHelp} className={`${pill} ${lent ? 'bg-primary text-on-primary' : 'text-ink-soft hover:bg-sunken hover:text-ink'}`}><span aria-hidden className="size-3 rounded-full border-[1.5px] border-current" />{lent ? t.atelier.libraryHide : t.atelier.libraryShow}</button>
        <span className="ml-auto flex items-center gap-1">
          {away && !asList && <button type="button" onClick={() => setWhole(whole + 1)} className={`${pill} text-ink hover:bg-sunken`}><Crosshair className="size-4" aria-hidden />{t.atelier.center}</button>}
          {!panel && <button type="button" onClick={() => setThread(true)} className={`${pill} max-w-[22rem] text-ink lg:max-w-[13rem] hover:bg-sunken`}><span className="truncate">{newest ? `${newest.words || t.atelier.thoughts}, ${ago(newest.ms)}` : t.atelier.thoughts}</span></button>}
        </span>
      </footer>

      {panel && (
        <aside key={chosen ?? (asked ? 'found' : 'thread')} aria-live="polite" className="atelier-arrive absolute inset-x-2 bottom-2 max-h-[50%] overflow-auto rounded-panel bg-surface p-5 shadow-lift lg:inset-x-auto lg:top-24 lg:right-4 lg:bottom-4 lg:max-h-none lg:w-[380px]">
          {card ? <AtelierDetail card={card} known={known} films={films} onChoose={choose} onChanged={reload} />
            : film ? <AtelierFilmPanel film={film} known={known} onChoose={choose} />
              : asked ? <section><Head title={t.atelier.found} onClose={close} />{rows.length ? rows.map((r) => <AtelierCardRow key={r.card.id} card={r.card} films={data.films} why={r.why} onChoose={choose} />) : found && <p className="text-sm">{t.atelier.nothing}</p>}</section>
                : (
                  <div className="flex flex-col gap-8">
                    <div><Head title={t.atelier.thoughts} onClose={close} /><AtelierThoughts thoughts={thoughts} current={thinking?.id} onReplay={(a) => { setAsList(false); setAgain({ id: a.id, thought: asThought(a), after: newest?.id }); }} /></div>
                    {data.gaps.length > 0 && <section><h2>{t.atelier.gaps}</h2><p className="mb-2 text-sm text-ink-soft">{t.atelier.gapsHelp}</p><ul className="flex flex-col gap-2 text-sm">{data.gaps.map((g) => <li key={g.words}>{g.words}<span className="text-ink-soft">, {t.atelier.times(g.times)}</span></li>)}</ul></section>}
                    {(advice.data?.length ?? 0) > 0 && <section><h2>{t.atelier.advice}</h2><p className="mb-3 text-sm text-ink-soft">{t.atelier.adviceHelp}</p><ul className="flex flex-col gap-4">{advice.data?.map((a, i) => <li key={i} className="text-sm"><p className="font-semibold">{t.atelier.problem[a.problem] ?? a.problem}</p><p className="text-ink-soft">{a.advice}</p><p className="mt-1.5 flex flex-wrap gap-x-3">{a.ids.map((id) => <button key={id} type="button" onClick={() => choose(id)} className="font-medium underline decoration-line-strong underline-offset-4 hover:decoration-live">{known.get(id)?.name ?? id}</button>)}</p></li>)}</ul></section>}
                  </div>
                )}
        </aside>
      )}
    </div>
  );
}

const Head = ({ title, onClose }: { title: string; onClose: () => void }) => <div className="mb-2 flex items-center justify-between"><h2>{title}</h2><Button kind="quiet" className="-mr-2" aria-label={t.atelier.close} onClick={onClose}><X className="size-5" aria-hidden /></Button></div>;
