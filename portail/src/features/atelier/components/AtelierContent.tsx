import { FolderOpen, Network as NetworkIcon, Rows3, Search } from 'lucide-react';
import { useCallback, useDeferredValue, useEffect, useMemo, useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { Button } from '@components/Button';
import { field } from '@components/field';
import { recent } from '@components/format';
import { Bone, ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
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
import { AtelierNetwork, type Thought } from './AtelierNetwork';
import { AtelierThoughts } from './AtelierThoughts';

const PANEL = 380;
/** What the AI does here that is worth a path of light. */
const thinks = (a: Activity) => a.tool.startsWith('atelier_') || a.tool === 'project_create';
const asThought = (a: Activity): Thought => ({ key: `${a.id}`, words: a.words, items: a.items });
const FRESH = 20_000;

export function AtelierContent() {
  const { data, error, reload } = useAsync(api.atelier);
  const [params, setParams] = useSearchParams();
  const [query, setQuery] = useState('');
  const [kind, setKind] = useState<AtelierKind>();
  // Names would be too small to read on a phone.
  const [asList, setAsList] = useState(() => window.matchMedia('(max-width: 640px)').matches);
  const asked = useDeferredValue(query.trim());
  const search = useAsync(useCallback(() => (asked ? api.searchAtelier(asked) : Promise.resolve(undefined)), [asked]));
  const advice = useAsync(useCallback(() => (data ? api.tidyAtelier() : Promise.resolve([])), [data]));
  const open = useAction(useCallback(() => api.openAtelier(), []));
  const { activity } = useLive();
  const thoughts = useMemo(() => activity.filter(thinks).slice(0, 30), [activity]);
  const [again, setAgain] = useState<{ id: number; thought: Thought; after?: number }>();
  const newest = thoughts[0];
  // The latest thought of the AI, unless the person asked to see a former one since.
  const live = useMemo(() => (newest && recent(newest.ms, FRESH) ? { id: newest.id, thought: asThought(newest) } : undefined), [newest]);
  const thinking = again && again.after === newest?.id ? again : live;
  const wrote = thoughts.find((a) => a.tool === 'atelier_save')?.id;
  // Something was kept: it takes its place in the network at once.
  useEffect(() => { if (wrote) reload(); }, [wrote, reload]);

  const known = useMemo(() => new Map(data?.cards.map((c) => [c.id, c])), [data]);
  const chosen = known.get(params.get('fiche') ?? '');
  const choose = useCallback((id?: string) => setParams(id ? { fiche: id } : {}, { replace: true }), [setParams]);
  useEffect(() => {
    const key = (e: KeyboardEvent) => e.key === 'Escape' && choose();
    // The AI may add something while the page is open.
    const back = () => document.visibilityState === 'visible' && reload();
    window.addEventListener('keydown', key);
    document.addEventListener('visibilitychange', back);
    return () => { window.removeEventListener('keydown', key); document.removeEventListener('visibilitychange', back); };
  }, [choose, reload]);

  const found = asked ? search.data : undefined;
  const kept = useMemo(() => {
    if (!found && !kind) return undefined;
    return new Set((found?.map((f) => f.card) ?? data?.cards ?? []).filter((c) => !kind || c.kind === kind).map((c) => c.id));
  }, [found, kind, data]);

  if (!data) return <><PageHead title={t.atelier.title}>{t.atelier.intro}</PageHead><ErrorNotice error={error} retry={reload} />{!error && <Bone className="h-[60dvh]" />}</>;
  const { cards } = data;
  const rows = (found ?? cards.map((card) => ({ card, why: undefined }))).filter((f) => !kept || kept.has(f.card.id));
  return (
    <>
      <PageHead title={t.atelier.title} aside={cards.length > 0 && <>
        <label className="relative"><Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-ink-soft" aria-hidden /><input type="search" value={query} onChange={(e) => { setQuery(e.target.value); choose(); }} placeholder={t.atelier.search} aria-label={t.atelier.search} className={`${field} h-10 w-64 py-0 pl-9`} /></label>
        <Button aria-pressed={asList} onClick={() => setAsList(!asList)}>{asList ? <NetworkIcon className="size-4" aria-hidden /> : <Rows3 className="size-4" aria-hidden />}{asList ? t.atelier.asNetwork : t.atelier.asList}</Button>
        <Button disabled={open.busy} onClick={() => open.run()} title={data.path}><FolderOpen className="size-4" aria-hidden />{t.atelier.open}</Button>
      </>}>{t.atelier.intro}</PageHead>
      <ErrorNotice error={open.error ?? search.error} />
      {cards.length === 0 ? (
        <section className="grid min-h-[56dvh] place-content-center justify-items-center rounded-panel border border-dashed border-line-strong px-6 text-center">
          <div className="mb-6 flex -space-x-2" aria-hidden>{kinds.slice(0, 5).map(({ kind, Icon }) => <span key={kind} className="grid size-12 place-items-center rounded-full border border-line-strong bg-surface"><Icon className="size-5" /></span>)}</div>
          <h2 className="font-title text-2xl">{t.atelier.none}</h2><p className="mt-2 max-w-[52ch] text-ink-soft">{t.atelier.noneHelp}</p>
        </section>
      ) : (
        <div className="relative flex flex-col gap-4 lg:h-[calc(100dvh-10.5rem)] lg:min-h-[480px]">
          <section className="relative flex h-[62dvh] flex-col overflow-hidden rounded-[22px] bg-[radial-gradient(ellipse_at_40%_40%,var(--surface),var(--sunken))] lg:h-full">
            {asList
              ? <ul className="grid min-h-0 flex-1 content-start gap-x-6 overflow-auto bg-surface p-4 lg:pr-[400px] xl:grid-cols-2">{rows.map((r) => <li key={r.card.id}><AtelierCardRow card={r.card} onChoose={choose} /></li>)}</ul>
              : <AtelierNetwork cards={cards} kept={kept} chosen={chosen?.id} thought={thinking?.thought} onChoose={choose} covered={window.matchMedia('(min-width: 1024px)').matches ? PANEL + 16 : 0} />}
            {!asList && live && live === thinking && live.thought.words && <p key={live.id} className="atelier-arrive pointer-events-none absolute top-3 left-1/2 max-w-[60%] -translate-x-1/2 truncate rounded-full bg-primary px-4 py-1.5 text-sm font-semibold text-on-primary shadow-lift lg:left-[calc((100%-396px)/2)]">{live.thought.words}</p>}
            <ul className={`flex flex-wrap gap-1.5 lg:max-w-[calc(100%-26rem)] ${asList ? 'bg-surface p-3' : 'absolute bottom-3 left-3 max-w-[calc(100%-1.5rem)]'}`} aria-label={t.atelier.filter}>
              {kinds.filter((k) => cards.some((c) => c.kind === k.kind)).map(({ kind: k, Icon, color }) => (
                <li key={k}><button type="button" aria-pressed={kind === k} style={{ '--k': color } as React.CSSProperties} onClick={() => setKind(kind === k ? undefined : k)} className={`flex h-8 items-center gap-1.5 rounded-full px-3 text-[0.8125rem] font-medium shadow-sm transition-colors ${kind === k ? 'bg-primary text-on-primary' : 'bg-surface hover:bg-sunken'}`}><span className="grid size-5 place-items-center rounded-full bg-(--k) text-black"><Icon className="size-3" aria-hidden /></span>{t.atelier.kinds[k]}<span className="tabular-nums opacity-65">{cards.filter((c) => c.kind === k).length}</span></button></li>
              ))}
            </ul>
          </section>
          <aside className="rounded-panel bg-surface p-5 lg:absolute lg:inset-y-3 lg:right-3 lg:w-[380px] lg:overflow-auto lg:shadow-lift" aria-live="polite">
              {chosen ? <AtelierDetail card={chosen} known={known} onChoose={choose} onChanged={reload} />
                : asked ? <section><h2>{t.atelier.found}</h2><p className="mb-3 text-sm text-ink-soft">{t.atelier.foundHelp}</p>{rows.length ? rows.map((r) => <AtelierCardRow key={r.card.id} card={r.card} why={r.why} onChoose={choose} />) : found && <p className="text-sm">{t.atelier.nothing}</p>}</section>
                : <div className="flex flex-col gap-8"><AtelierThoughts thoughts={thoughts} current={thinking?.id} onReplay={(a) => { setAsList(false); setAgain({ id: a.id, thought: asThought(a), after: newest?.id }); }} />{(advice.data?.length ?? 0) > 0 && <section><h2>{t.atelier.advice}</h2><p className="mb-3 text-sm text-ink-soft">{t.atelier.adviceHelp}</p><ul className="flex flex-col gap-4">{advice.data?.map((a, i) => <li key={i} className="text-sm"><p className="font-semibold">{t.atelier.problem[a.problem] ?? a.problem}</p><p className="text-ink-soft">{a.advice}</p><p className="mt-1.5 flex flex-wrap gap-x-3">{a.ids.map((id) => <button key={id} type="button" onClick={() => choose(id)} className="font-medium underline decoration-line-strong underline-offset-4 hover:decoration-live">{known.get(id)?.name ?? id}</button>)}</p></li>)}</ul></section>}</div>}
          </aside>
        </div>
      )}
    </>
  );
}
