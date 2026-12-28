import { AppWindow, Braces, Check, SquareTerminal, Unplug } from 'lucide-react';
import { useMemo, useState } from 'react';
import { CopyButton } from '@components/CopyButton';
import { ago, recent } from '@components/format';
import { Bone, ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { useAsync } from '@hooks/useAsync';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/index';
import { api } from '@services/api/client';
import { clientsFor, type Kind } from '../data/clients';

const readSystem = () => api.system();
const kinds: [Kind, typeof Braces][] = [['terminal', SquareTerminal], ['editeur', Braces], ['bureau', AppWindow], ['autre', Unplug]];
/** An AI that worked less than this long ago is still there. */
const HERE = 10 * 60_000;

export function ConnectionGuide() {
  const { data, error, reload } = useAsync(readSystem);
  const { activity } = useLive();
  const [chosen, setChosen] = useState('claude-code');
  // The program itself serves the page, except in development.
  const url = import.meta.env.DEV ? 'http://127.0.0.1:4789' : location.origin;
  const clients = useMemo(() => (data ? clientsFor(data, url) : []), [data, url]);
  const seen = useMemo(() => new Map([...activity].reverse().flatMap((a) => { const c = clients.find((x) => x.said?.test(a.client)); return c ? [[c.id, a.ms] as const] : []; })), [activity, clients]);
  const c = clients.find((x) => x.id === chosen);
  const latest = seen.get(chosen);
  return (
    <>
      <PageHead title={t.connection.title}>{t.connection.intro}</PageHead>
      <ErrorNotice error={error} retry={reload} />
      {data?.moved_from && <p role="status" className="mb-8 max-w-[70ch] rounded-panel bg-bad-soft p-4 text-sm"><strong className="block font-semibold">{t.connection.moved}</strong>{t.connection.movedHelp(data.moved_from)}</p>}
      {!c && !error && <Bone className="h-80" />}
      {c && (
        <div className="grid items-start gap-x-12 gap-y-8 lg:grid-cols-[280px_minmax(0,1fr)]">
          <nav aria-label={t.connection.title} className="flex flex-col gap-6">
            {kinds.map(([kind, Icon]) => (
              <section key={kind}><h2 className="mb-2 flex items-center gap-2 text-sm text-ink-soft"><Icon className="size-4" aria-hidden />{t.connection.kinds[kind]}</h2>
                <ul className="flex flex-wrap gap-1.5">{clients.filter((x) => x.kind === kind).map((x) => { const at = seen.get(x.id); return <li key={x.id}><button type="button" aria-pressed={x.id === chosen} onClick={() => setChosen(x.id)} className={`flex h-9 items-center gap-2 rounded-full px-4 text-sm font-semibold transition-colors ${x.id === chosen ? 'bg-primary text-on-primary' : 'bg-sunken hover:bg-line-strong'}`}>{x.name}{at !== undefined && <Check className="size-4 text-good" aria-label={t.connection.live} />}</button></li>; })}</ul>
              </section>
            ))}
          </nav>
          <article key={c.id} className="atelier-arrive min-w-0 max-w-3xl">
            <h2 className="font-title text-3xl tracking-tight">{c.name}</h2>
            <p className={`mt-1 flex items-center gap-2 text-sm font-medium ${latest ? 'text-good' : 'text-ink-soft'}`}><span className={`size-2 rounded-full ${latest ? 'bg-good' : 'breathe bg-ink-soft'}`} aria-hidden />{latest ? (recent(latest, HERE) ? t.connection.heard(c.name) : t.connection.seen(ago(latest))) : t.connection.waiting}</p>
            <p className="mt-7 font-semibold">{c.way === 'command' ? t.connection.command : c.way === 'file' ? t.connection.file : t.connection.click}{c.where && <span className="mt-1 block font-mono text-sm font-normal break-all text-ink-soft">{c.where}</span>}</p>
            <div className="mt-3 rounded-panel bg-[#0a0a0f] p-5"><pre className={`overflow-x-auto pb-4 font-mono text-[0.8125rem] leading-relaxed text-zinc-100 ${c.way === 'command' ? 'break-all whitespace-pre-wrap' : ''}`}>{c.text}</pre><CopyButton text={c.text} label={t.connection.copy} /></div>
            {c.way === 'command' && <p className="mt-3 max-w-[62ch] text-sm text-ink-soft">{t.connection.notFound(c.name)}</p>}
            {c.way !== 'command' && <p className="mt-3 text-sm text-ink-soft">{t.connection.fileMerge}</p>}
            <p className="mt-8 font-semibold">{t.connection.then}</p>
            <div className="mt-2 flex flex-wrap items-center gap-3"><p className="font-title text-xl">« {t.connection.example} »</p><CopyButton kind="quiet" text={t.connection.example} label={t.connection.copy} /></div>
            <p className="mt-8 max-w-[62ch] text-sm text-ink-soft">{t.connection.models} {t.connection.keep}</p>
          </article>
        </div>
      )}
    </>
  );
}
