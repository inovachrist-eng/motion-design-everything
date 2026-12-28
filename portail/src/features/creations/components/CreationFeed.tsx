import { useCallback, useMemo } from 'react';
import { ActivityLine } from '@components/ActivityLine';
import { ago } from '@components/format';
import { useAsync } from '@hooks/useAsync';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/index';
import { api } from '@services/api/client';
import type { FilmScene } from '@services/api/types/FilmScene';
import type { RenderEvent } from '@services/api/types/RenderEvent';

/** What the AI does and what the engine draws, on one thread, the newest first. */
export function CreationFeed({ filmId, events, scenes }: { filmId: string; events: RenderEvent[]; scenes: FilmScene[] }) {
  const { activity } = useLive();
  const before = useAsync(useCallback(() => api.activity(filmId), [filmId]));
  const lines = useMemo(() => {
    const own = new Map([...(before.data ?? []), ...activity.filter((a) => a.film_id === filmId)].map((a) => [a.id, a]));
    const name = (key: string | null) => scenes.find((s) => s.key === key)?.title ?? key ?? '';
    return [
      ...[...own.values()].map((a) => ({ key: `ia-${a.id}`, ms: a.ms, node: <ActivityLine activity={a} /> })),
      // A scene that starts is already on the picture: only those that are ready are worth a line.
      ...events.filter((e) => e.step !== 'scene').map((e, i) => ({ key: `rendu-${i}`, ms: new Date(e.at).getTime(), node: <><span className={`mt-1.5 size-2.5 shrink-0 rounded-full ${e.step === 'echec' ? 'bg-bad' : e.step === 'termine' ? 'bg-good' : 'bg-line-strong'}`} aria-hidden /><span className="min-w-0"><span className="font-semibold">{t.steps[e.step] ?? e.step}</span>{e.step === 'scene-prete' && <span className="text-ink-soft"> {name(e.detail)}</span>}</span></> })),
    ].sort((a, b) => b.ms - a.ms).slice(0, 120);
  }, [before.data, activity, events, scenes, filmId]);
  if (!lines.length) return <p className="text-sm text-ink-soft">{t.creation.feedNone}</p>;
  return <ol className="flex flex-col gap-3.5 text-sm">{lines.map((l) => <li key={l.key} className="atelier-arrive flex items-start gap-3">{l.node}<time className="ml-auto shrink-0 text-xs leading-5 text-ink-soft tabular-nums">{ago(l.ms)}</time></li>)}</ol>;
}
