import { useCallback } from 'react';
import { Link } from 'react-router-dom';
import { Button } from '@components/Button';
import { ago, clock, secondsBetween } from '@components/format';
import { RenderProgress } from '@components/RenderProgress';
import { StatusMark } from '@components/StatusMark';
import { useAction } from '@hooks/useAction';
import { t } from '@locales/fr';
import { api } from '@services/api/client';
import type { Render } from '@services/api/types/Render';

export function RendersRow({ render: r }: { render: Render }) {
  const { run, busy } = useAction(useCallback(() => api.cancelRender(r.id), [r.id]));
  const active = r.status === 'running' || r.status === 'queued';
  return (
    <li className="grid items-center gap-x-6 gap-y-3 py-4 sm:grid-cols-[minmax(0,1fr)_minmax(0,280px)_104px]">
      <div className="min-w-0">
        <Link to={`/rendus/${r.id}`} className="block truncate font-semibold underline-offset-4 hover:underline">{r.film_title}</Link>
        <p className="mt-0.5 text-sm text-ink-soft tabular-nums">{t.profiles[r.profile]} · {ago(r.created_at)}{r.started_at && r.finished_at && ` · ${clock(secondsBetween(r.started_at, r.finished_at))}`}</p>
      </div>
      {r.status === 'running' ? <RenderProgress render={r} /> : <div className="min-w-0"><StatusMark status={r.status} />{r.error && <p className="truncate text-sm text-ink-soft" title={r.error}>{r.error.split('\n').at(-1)}</p>}</div>}
      <div className="sm:text-right">{active && <Button onClick={() => void run()} disabled={busy}>{t.renders.cancel}</Button>}</div>
    </li>
  );
}
