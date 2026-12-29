import { Archive, ArchiveRestore, FolderOpen, X } from 'lucide-react';
import { useCallback } from 'react';
import { Button } from '@components/Button';
import { ago } from '@components/format';
import { Bone, ErrorNotice } from '@components/Notice';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { t } from '@locales/index';
import { api } from '@services/api/client';
import type { AtelierCard } from '@services/api/types/AtelierCard';
import type { AtelierFilm } from '@services/api/types/AtelierFilm';
import { iconOf } from '../data/kinds';
import { AtelierShow, Swatches } from './AtelierShow';
import { AtelierSettings } from './AtelierSettings';

/** The note as written, its [[links]] ready to follow. */
function Note({ text, known, onChoose }: { text: string; known: Map<string, AtelierCard>; onChoose: (id: string) => void }) {
  return (
    <div className="text-sm leading-relaxed break-words whitespace-pre-wrap">
      {text.split(/(\n*```[\s\S]*?```\n*|`[^`\n]+`|\*\*[^*\n]+\*\*|\[\[[^\]]+\]\])/).map((part, i) => {
        if (part.trimStart().startsWith('```')) return <pre key={i} className="my-3 overflow-x-auto rounded-control bg-sunken p-3 font-mono text-xs leading-relaxed whitespace-pre">{part.trim().replace(/^```\w*\n|\n?```$/g, '')}</pre>;
        if (part.startsWith('`')) return <code key={i} className="rounded-sm bg-sunken px-1 font-mono text-[0.8125rem]">{part.slice(1, -1)}</code>;
        if (part.startsWith('**')) return <strong key={i}>{part.slice(2, -2)}</strong>;
        if (!part.startsWith('[[')) return part;
        const [id, said] = part.slice(2, -2).split('|');
        const card = known.get(id.trim());
        return card ? <button key={i} type="button" onClick={() => onChoose(card.id)} className="font-semibold underline decoration-line-strong underline-offset-4 hover:decoration-live">{said ?? card.name}</button> : <span key={i} className="text-ink-soft">{said ?? id}</span>;
      })}
    </div>
  );
}

export function AtelierDetail({ card, known, films, onChoose, onChanged }: { card: AtelierCard; known: Map<string, AtelierCard>; films: AtelierFilm[]; onChoose: (id?: string) => void; onChanged: () => void }) {
  const { id } = card;
  const { data, error, reload } = useAsync(useCallback(() => api.atelierItem(id), [id]));
  const open = useAction(useCallback(() => api.openAtelier(id), [id]));
  const away = card.state !== 'archive';
  const move = useAction(useCallback(async () => { await api.archiveAtelier(id, { archive: away, note: null }); onChanged(); reload(); }, [id, away, onChanged, reload]));
  const Icon = iconOf[card.kind];
  const item = data?.card.id === id ? data : undefined;
  const learnt = (['conditions', 'limits', 'proof'] as const).flatMap((k) => (card[k] ? [[k, card[k]] as const] : []));
  const near = [...new Set([...card.needs, ...card.links, ...card.linked_by])].flatMap((l) => known.get(l) ?? []);
  const from = films.filter((f) => card.films.includes(f.id));
  return (
    <article key={id} className="flex flex-col gap-6">
      <header>
        <div className="mb-3 flex items-center gap-3">
          <span className={`grid size-11 place-items-center rounded-full ${card.given ? 'border border-line-strong' : 'bg-primary text-on-primary'}`}><Icon className="size-5" aria-hidden /></span>
          <span className="text-sm text-ink-soft">{t.atelier.kind[card.kind]}<br />{card.given ? t.atelier.given : t.atelier.state[card.state]}{card.version > 1 && `, ${t.atelier.version(card.version)}`}</span>
          <Button kind="quiet" className="-mr-2 ml-auto self-start" aria-label={t.atelier.close} onClick={() => onChoose()}><X className="size-5" aria-hidden /></Button>
        </div>
        <h2 className="font-title text-2xl leading-tight break-words">{card.name}</h2>
        <p className="mt-2 text-ink-soft">{card.summary}</p>
      </header>
      {/* Its summary was just read: a lesson has nothing more to show. */}
      {card.kind !== 'lecon' && card.kind !== 'skill' && <div className="-mt-1 flex flex-col gap-3"><AtelierShow card={card} films={films} large />{card.kind === 'style' && <Swatches card={card} />}</div>}
      <div>
        <p className="text-sm"><span className="font-semibold">{t.atelier.life(card.life)}.</span> <span className="text-ink-soft">{t.atelier.uses(card.uses)}.</span></p>
        {from.length > 0 && <p className="mt-1 flex flex-wrap gap-x-3 text-sm"><span className="text-ink-soft">{t.atelier.seenIn}</span>{from.map((f) => <button key={f.id} type="button" onClick={() => onChoose(`film:${f.id}`)} className="font-medium underline decoration-line-strong underline-offset-4 hover:decoration-live">{f.title}</button>)}</p>}
      </div>
      <ErrorNotice error={error ?? move.error ?? open.error} retry={error ? reload : undefined} />
      {near.length > 0 && (
        <section><h3 className="mb-2 text-sm font-semibold">{t.atelier.links}</h3>
          <ul className="flex flex-wrap gap-1.5">{near.map((c) => { const I = iconOf[c.kind]; return <li key={c.id}><button type="button" onClick={() => onChoose(c.id)} className="flex h-8 items-center gap-1.5 rounded-full border border-line-strong px-3 text-[0.8125rem] font-medium hover:bg-sunken"><I className="size-3.5" aria-hidden />{c.name}</button></li>; })}</ul>
        </section>
      )}
      {!item ? !error && <Bone className="h-32" /> : (
        <>
          {item.body && <section><h3 className="mb-2 text-sm font-semibold">{t.atelier.note}</h3><Note text={item.body} known={known} onChoose={onChoose} /></section>}
          {learnt.length > 0 && (
            <dl className="flex flex-col gap-3 text-sm">{learnt.map(([k, text]) => <div key={k}><dt className="font-semibold">{t.atelier.knowledge[k]}</dt><dd className="text-ink-soft">{text}</dd></div>)}</dl>
          )}
          <AtelierSettings rules={item.settings} />
          {item.files.length > 0 && <section><h3 className="mb-2 text-sm font-semibold">{t.atelier.files}</h3><ul className="font-mono text-[0.8125rem] text-ink-soft">{item.files.map((f) => <li key={f} className="py-0.5 break-all">{f}</li>)}</ul></section>}
          {card.licence && <p className="text-sm text-ink-soft">{t.atelier.licence} : {card.licence}{card.origin && <span className="block break-all">{card.origin}</span>}</p>}
          <section><h3 className="mb-2 text-sm font-semibold">{t.atelier.history}</h3>
            <ol className="flex flex-col gap-2 text-sm">{item.history.map((h, i) => <li key={i}><span>{t.atelier.act[h.act] ?? h.act}{h.project && ` : ${h.project}`}</span><span className="text-ink-soft">, {ago(h.ms)}</span>{h.note && <p className="text-ink-soft">{h.note}</p>}</li>)}</ol>
          </section>
        </>
      )}
      <div className="flex flex-wrap gap-2">
        <Button disabled={open.busy} onClick={() => open.run()}><FolderOpen className="size-4" aria-hidden />{t.atelier.openItem}</Button>
        <Button kind="quiet" disabled={move.busy} onClick={() => move.run()}>{away ? <Archive className="size-4" aria-hidden /> : <ArchiveRestore className="size-4" aria-hidden />}{away ? t.atelier.archive : t.atelier.restore}</Button>
      </div>
    </article>
  );
}
