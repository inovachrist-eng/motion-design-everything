import { useCallback, useState, type Ref } from 'react';
import { useNavigate } from 'react-router-dom';
import { Button } from '@components/Button';
import { field, label } from '@components/field';
import { ErrorNotice } from '@components/Notice';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { t } from '@locales/index';
import { api } from '@services/api/client';

const readWorkspace = () => api.workspace();

export function CreationsCreate({ ref }: { ref: Ref<HTMLDialogElement> }) {
  const go = useNavigate();
  const { data: workspace } = useAsync(readWorkspace);
  const [title, setTitle] = useState('');
  const [idea, setIdea] = useState('');
  const { run, busy, error } = useAction(useCallback(async () => {
    const made = await api.createFilm({ title, idea: idea || null });
    await go(`/creations/${made.id}`);
  }, [title, idea, go]));
  return (
    <dialog ref={ref} aria-labelledby="creer-titre" className="m-auto w-[min(32rem,calc(100vw-2rem))] rounded-panel bg-surface p-6 text-ink shadow-lift backdrop:bg-black/50">
      <form onSubmit={(e) => { e.preventDefault(); void run(); }} className="flex flex-col gap-5">
        <h2 id="creer-titre" className="font-title text-2xl">{t.create.title}</h2>
        <div><label htmlFor="film-titre" className={label}>{t.create.name}</label><input id="film-titre" autoFocus required maxLength={120} value={title} onChange={(e) => setTitle(e.target.value)} placeholder={t.create.namePlaceholder} className={field} /></div>
        <div>
          <label htmlFor="film-idee" className={label}>{t.create.idea}</label>
          <textarea id="film-idee" rows={4} maxLength={4000} value={idea} onChange={(e) => setIdea(e.target.value)} placeholder={t.create.ideaPlaceholder} aria-describedby="film-idee-aide" className={field} />
          <p id="film-idee-aide" className="mt-1.5 text-sm text-ink-soft">{t.create.ideaHelp}</p>
        </div>
        {workspace && <p className="text-sm text-ink-soft">{t.create.where} <span className="font-mono text-[0.8125rem] break-all text-ink">{workspace.path}</span></p>}
        <ErrorNotice error={error} />
        <div className="flex justify-end gap-2">
          <Button kind="quiet" onClick={(e) => e.currentTarget.closest('dialog')?.close()}>{t.create.cancel}</Button>
          <Button kind="main" type="submit" disabled={busy || !title.trim()}>{t.create.go}</Button>
        </div>
      </form>
    </dialog>
  );
}
