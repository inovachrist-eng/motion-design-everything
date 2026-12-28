import { Check, RotateCcw, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@components/Button';
import { CopyButton } from '@components/CopyButton';
import { field } from '@components/field';
import { clock } from '@components/format';
import { ErrorNotice } from '@components/Notice';
import { useAction } from '@hooks/useAction';
import { t } from '@locales/index';
import { api } from '@services/api/client';
import type { Film } from '@services/api/types/Film';
import type { Remark } from '@services/api/types/Remark';

/** What the person wants changed, and what the AI answered. */
export function CreationRemarks({ film, path, remarks, onGo, onChanged }: { film: Film; path: string; remarks: Remark[]; onGo?: (sec: number) => void; onChanged: () => void }) {
  const [text, setText] = useState('');
  const act = useAction(async (work: () => Promise<unknown>) => { await work(); onChanged(); });
  const sorted = [...remarks].sort((a, b) => Number(a.done) - Number(b.done) || (a.at_sec ?? -1) - (b.at_sec ?? -1));
  const open = sorted.filter((r) => !r.done);
  const list = open.map((r) => `- ${r.at_sec === null ? t.creation.overall : clock(r.at_sec)}${r.scene ? ` (${r.scene})` : ''} : ${r.text}`).join('\n');
  return (
    <>
      <form onSubmit={(e) => { e.preventDefault(); void act.run(() => api.addRemark(film.id, { at_sec: null, x: null, y: null, scene: null, video: film.videos[0]?.name ?? null, text })).then((ok) => ok && setText('')); }} className="mb-5 flex gap-2">
        <input value={text} maxLength={2000} onChange={(e) => setText(e.target.value)} placeholder={t.creation.overallPlaceholder} aria-label={t.creation.overallPlaceholder} className={`${field} !py-2 text-sm`} /><Button type="submit" disabled={act.busy || !text.trim()}>{t.creation.send}</Button>
      </form>
      <ErrorNotice error={act.error} />
      {!sorted.length && <p className="text-sm text-ink-soft">{t.creation.remarksNone}</p>}
      <ul className="flex flex-col gap-5">
        {sorted.map((r) => (
          <li key={r.id} className={`group/r text-sm ${r.done ? 'opacity-60' : ''}`}>
            <div className="flex items-center gap-2">
              {r.at_sec !== null && onGo ? <button type="button" onClick={() => onGo(r.at_sec!)} className="font-semibold text-live tabular-nums underline-offset-4 hover:underline">{clock(r.at_sec)}</button> : <span className="font-semibold text-ink-soft tabular-nums">{r.at_sec === null ? t.creation.overall : clock(r.at_sec)}</span>}
              <span className="ml-auto flex">
                <button type="button" aria-label={r.done ? t.creation.reopen : t.creation.done} title={r.done ? t.creation.reopen : t.creation.done} onClick={() => void act.run(() => api.changeRemark(film.id, r.id, { done: !r.done }))} className="grid size-8 place-items-center rounded-full text-ink-soft hover:bg-sunken hover:text-ink">{r.done ? <RotateCcw className="size-4" aria-hidden /> : <Check className="size-4" aria-hidden />}</button>
                <button type="button" aria-label={t.creation.remove} title={t.creation.remove} onClick={() => void act.run(() => api.removeRemark(film.id, r.id))} className="grid size-8 place-items-center rounded-full text-ink-soft hover:bg-sunken hover:text-bad"><Trash2 className="size-4" aria-hidden /></button>
              </span>
            </div>
            <p className={`break-words ${r.done ? 'line-through decoration-ink-soft/60' : ''}`}>{r.text}</p>
            {r.answer && <p className="mt-1.5 rounded-control bg-sunken px-3 py-2"><span className="font-semibold">{t.creation.answered} : </span>{r.answer}</p>}
          </li>
        ))}
      </ul>
      {open.length > 0 && <div className="mt-6"><CopyButton text={t.creation.askAi(film.title, path, list)} label={t.creation.copyRemarks} /><p className="mt-2 text-sm text-ink-soft">{t.creation.remarksHelp}</p></div>}
    </>
  );
}
