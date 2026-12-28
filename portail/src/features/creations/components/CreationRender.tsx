import { Clapperboard, Square } from 'lucide-react';
import { useCallback, useState } from 'react';
import { Button } from '@components/Button';
import { ErrorNotice } from '@components/Notice';
import { ago, clock, secondsBetween } from '@components/format';
import { useAction } from '@hooks/useAction';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/index';
import { api } from '@services/api/client';
import type { Film } from '@services/api/types/Film';
import type { Render } from '@services/api/types/Render';

/** Asks for a video, stops it, and says why the last one failed. */
export function CreationRender({ film, last }: { film: Film; last?: Render }) {
  const { preferences } = useLive();
  const [asked, setAsked] = useState<string>();
  const profile = asked ?? preferences?.profile ?? 'preview';
  const start = useAction(useCallback(() => api.startRender(film.id, { profile, priority: null }), [film.id, profile]));
  const id = last?.id ?? '';
  const stop = useAction(useCallback(() => api.cancelRender(id), [id]));
  const active = last?.status === 'running' || last?.status === 'queued';
  if (!film.can_render) return film.videos.length > 0 ? <p className="mt-8 text-sm text-ink-soft">{t.creation.noProject}</p> : null;
  return (
    <section className="mt-8">
      {active ? (
        <div className="flex flex-wrap items-center gap-4"><Button onClick={() => void stop.run()} disabled={stop.busy}><Square className="size-3.5 fill-current" aria-hidden />{t.creation.stop}</Button><p className="text-sm text-ink-soft">{last.status === 'queued' ? t.creations.waiting : `${t.profiles[last.profile]}, ${t.steps[last.step].toLowerCase()}`}</p></div>
      ) : (
        <form onSubmit={(e) => { e.preventDefault(); void start.run(); }} className="flex flex-wrap items-end gap-x-6 gap-y-4">
          <fieldset><legend className="mb-2 text-sm font-semibold">{t.creation.quality}</legend>
            <div className="flex rounded-full bg-sunken p-1">{Object.entries(t.profiles).map(([k, name]) => <label key={k} className="cursor-pointer rounded-full px-4 py-1.5 text-sm font-semibold text-ink-soft transition-colors has-checked:bg-surface has-checked:text-ink has-checked:shadow-sm has-focus-visible:outline-2 has-focus-visible:outline-live"><input type="radio" name="qualite" value={k} checked={profile === k} onChange={() => setAsked(k)} className="sr-only" />{name}</label>)}</div>
          </fieldset>
          <Button kind="main" type="submit" disabled={start.busy} className="!h-11"><Clapperboard className="size-4" aria-hidden />{last?.status === 'failed' ? t.creation.again : t.creation.render}</Button>
          <p className="w-full text-sm text-ink-soft">{t.profileHelp[profile]}{last?.status === 'done' && last.started_at && last.finished_at && `. ${t.profiles[last.profile]} ${ago(last.finished_at)}, ${t.creation.took(clock(secondsBetween(last.started_at, last.finished_at)))}`}</p>
        </form>
      )}
      <div className="mt-4"><ErrorNotice error={start.error ?? stop.error} /></div>
      {last?.status === 'failed' && last.error && <div role="alert" className="mt-4 rounded-panel bg-bad-soft p-4 text-bad"><h2 className="mb-2 text-sm">{t.creation.errorTitle}</h2><pre className="max-h-64 overflow-auto font-mono text-[0.8125rem] leading-relaxed whitespace-pre-wrap">{last.error}</pre></div>}
    </section>
  );
}
