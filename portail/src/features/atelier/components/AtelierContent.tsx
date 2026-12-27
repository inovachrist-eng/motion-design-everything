import { FolderOpen, Network as NetworkIcon, Rows3, Search } from 'lucide-react';
import { useCallback, useDeferredValue, useEffect, useMemo, useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { Button } from '@components/Button';
import { field } from '@components/field';
import { Bone, ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { t } from '@locales/fr';
import { api } from '@services/api/client';
import type { AtelierKind } from '@services/api/types/AtelierKind';
import { kinds } from '../data/kinds';
import { AtelierCardRow } from './AtelierCardRow';
import { AtelierDetail } from './AtelierDetail';
import { AtelierNetwork } from './AtelierNetwork';

const PANEL = 380;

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
  const side = chosen || asked || (advice.data?.length ?? 0) > 0;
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
          <section className="relative h-[62dvh] overflow-hidden rounded-panel border border-line bg-[radial-gradient(circle,var(--line)_1px,transparent_1.2px)] [background-size:22px_22px] lg:h-full">
            {asList
              ? <ul className={`grid h-full content-start gap-x-6 overflow-auto bg-surface p-4 pb-20 xl:grid-cols-2 ${side ? 'lg:pr-[400px]' : ''}`}>{rows.map((r) => <li key={r.card.id}><AtelierCardRow card={r.card} onChoose={choose} /></li>)}</ul>
              : <AtelierNetwork cards={cards} kept={kept} chosen={chosen?.id} onChoose={choose} covered={side && window.matchMedia('(min-width: 1024px)').matches ? PANEL + 16 : 0} />}
            <ul className="absolute bottom-3 left-3 flex max-w-[calc(100%-1.5rem)] flex-wrap gap-1.5 lg:max-w-[calc(100%-26rem)]" aria-label={t.atelier.filter}>
              {kinds.filter((k) => cards.some((c) => c.kind === k.kind)).map(({ kind: k, Icon }) => (
                <li key={k}><button type="button" aria-pressed={kind === k} onClick={() => setKind(kind === k ? undefined : k)} className={`flex h-8 items-center gap-1.5 rounded-full border px-3 text-[0.8125rem] font-medium transition-colors ${kind === k ? 'border-primary bg-primary text-on-primary' : 'border-line-strong bg-surface hover:bg-sunken'}`}><Icon className="size-3.5" aria-hidden />{t.atelier.kinds[k]}<span className="tabular-nums opacity-65">{cards.filter((c) => c.kind === k).length}</span></button></li>
              ))}
            </ul>
          </section>
          {side && (
            <aside className="rounded-panel border border-line bg-surface p-5 lg:absolute lg:inset-y-3 lg:right-3 lg:w-[380px] lg:overflow-auto lg:shadow-lift" aria-live="polite">
              {chosen ? <AtelierDetail card={chosen} known={known} onChoose={choose} onChanged={reload} />
                : asked ? <section><h2>{t.atelier.found}</h2><p className="mb-3 text-sm text-ink-soft">{t.atelier.foundHelp}</p>{rows.length ? rows.map((r) => <AtelierCardRow key={r.card.id} card={r.card} why={r.why} onChoose={choose} />) : found && <p className="text-sm">{t.atelier.nothing}</p>}</section>
                : <section><h2>{t.atelier.advice}</h2><p className="mb-3 text-sm text-ink-soft">{t.atelier.adviceHelp}</p><ul className="flex flex-col divide-y divide-line">{advice.data?.map((a, i) => <li key={i} className="py-3 text-sm"><p className="font-semibold">{t.atelier.problem[a.problem] ?? a.problem}</p><p className="text-ink-soft">{a.advice}</p><p className="mt-1.5 flex flex-wrap gap-x-3">{a.ids.map((id) => <button key={id} type="button" onClick={() => choose(id)} className="font-medium underline decoration-line-strong underline-offset-4 hover:decoration-live">{known.get(id)?.name ?? id}</button>)}</p></li>)}</ul></section>}
            </aside>
          )}
        </div>
      )}
    </>
  );
}
