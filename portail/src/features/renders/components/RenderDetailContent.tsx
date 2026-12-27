import { ChevronLeft } from 'lucide-react';
import { useCallback } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { Button, ButtonLink } from '@components/Button';
import { ago, clock, secondsBetween } from '@components/format';
import { Bone, ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { RenderProgress } from '@components/RenderProgress';
import { StatusMark } from '@components/StatusMark';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/fr';
import { api } from '@services/api/client';
import { RenderDetailTrace } from './RenderDetailTrace';

export function RenderDetailContent({ id }: { id: string }) {
  const go = useNavigate();
  const { queue } = useLive();
  const now = queue?.renders.find((r) => r.id === id);
  const step = now?.step;
  // eslint-disable-next-line react-hooks/exhaustive-deps -- a new step is the reason to read the trace again
  const { data, error, reload } = useAsync(useCallback(() => api.render(id), [id, step]));
  const cancel = useAction(useCallback(() => api.cancelRender(id), [id]));
  const again = useAction(useCallback(async (film: string, profile: string) => {
    const r = await api.startRender(film, { profile, priority: null });
    await go(`/rendus/${r.id}`);
  }, [go]));
  const back = <Link to="/rendus" className="mb-3 inline-flex items-center gap-1 text-sm font-medium text-ink-soft hover:text-ink"><ChevronLeft className="size-4" aria-hidden />{t.renders.back}</Link>;
  if (!data) return <>{back}<ErrorNotice error={error} retry={reload} />{!error && <Bone className="h-72 max-w-3xl" />}</>;
  const r = now ?? data.render;
  const active = r.status === 'running' || r.status === 'queued';
  return (
    <>
      {back}
      <PageHead title={r.film_title} aside={<>
        {active && <Button onClick={() => void cancel.run()} disabled={cancel.busy}>{t.renders.cancel}</Button>}
        {(r.status === 'failed' || r.status === 'cancelled') && <Button kind="main" disabled={again.busy} onClick={() => void again.run(r.film_id, r.profile)}>{t.renders.again}</Button>}
        <ButtonLink kind={r.status === 'done' ? 'main' : 'plain'} to={`/films/${r.film_id}`}>{t.renders.result}</ButtonLink>
      </>}>
        {t.profiles[r.profile]} · {ago(r.created_at)}
      </PageHead>
      <div className="flex max-w-3xl flex-col gap-10">
        <ErrorNotice error={cancel.error ?? again.error} />
        {active ? <RenderProgress render={r} /> : <div className="flex flex-wrap items-center gap-x-6 gap-y-2"><StatusMark status={r.status} />{r.output_name && <span className="text-sm"><span className="text-ink-soft">{t.renders.output}</span> {r.output_name}</span>}{r.started_at && r.finished_at && <span className="text-sm tabular-nums"><span className="text-ink-soft">{t.renders.took}</span> {clock(secondsBetween(r.started_at, r.finished_at))}</span>}</div>}
        {r.error && <section><h2 className="mb-2">{t.renders.error}</h2><pre className="max-h-80 overflow-auto rounded-panel bg-bad-soft p-4 font-mono text-[0.8125rem] leading-relaxed whitespace-pre-wrap text-bad">{r.error}</pre></section>}
        <RenderDetailTrace events={data.events} active={active} />
      </div>
    </>
  );
}
