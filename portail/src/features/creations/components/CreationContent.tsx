import { ChevronLeft, FolderOpen } from 'lucide-react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Link, useSearchParams } from 'react-router-dom';
import { Button } from '@components/Button';
import { CopyButton } from '@components/CopyButton';
import { Bone, ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { useFilm } from '@hooks/useFilms';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/index';
import { api } from '@services/api/client';
import { CreationFeed } from './CreationFeed';
import { CreationFiles } from './CreationFiles';
import { CreationRemarks } from './CreationRemarks';
import { CreationRender } from './CreationRender';
import { CreationStage } from './CreationStage';
import { CreationTimeline } from './CreationTimeline';

const tabs = ['feed', 'remarks', 'files'] as const;
type Tab = (typeof tabs)[number];

export function CreationContent({ id }: { id: string }) {
  const { data, error, reload } = useFilm(id);
  const { queue } = useLive();
  const [params] = useSearchParams();
  const [version, setVersion] = useState(0);
  const [watching, setWatching] = useState(false);
  const [now, setNow] = useState(0);
  const [tab, setTab] = useState<Tab>('feed');
  const video = useRef<HTMLVideoElement>(null);
  const open = useAction(useCallback(() => api.openFolder(id), [id]));
  const goTo = useCallback((sec: number) => {
    const v = video.current;
    if (!v) return;
    v.currentTime = sec;
    setNow(sec);
    v.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  }, []);
  const asked = params.get('a');
  const ready = Boolean(data);
  useEffect(() => { if (ready && asked !== null) goTo(Number(asked) || 0); }, [ready, asked, goTo]);

  // The queue is told live; the page only read its renders once.
  const last = queue?.renders.find((r) => r.film_id === id) ?? data?.renders[0];
  const running = last?.status === 'running' ? last : undefined;
  const turn = `${last?.step} ${last?.scene} ${last?.status}`;
  const renderId = last?.id;
  // eslint-disable-next-line react-hooks/exhaustive-deps -- a new step is the reason to read the trace again
  const trace = useAsync(useCallback(() => (renderId ? api.render(renderId) : Promise.resolve(undefined)), [renderId, turn]));
  const events = useMemo(() => (trace.data?.render.id === renderId ? (trace.data?.events ?? []) : []), [trace.data, renderId]);
  const drawn = useMemo(() => new Set(events.filter((e) => e.step === 'scene-prete').map((e) => e.detail ?? '')), [events]);

  const back = <Link to="/" className="mb-3 inline-flex items-center gap-1 text-sm font-medium text-ink-soft hover:text-ink"><ChevronLeft className="size-4" aria-hidden />{t.creation.back}</Link>;
  if (!data) return <>{back}<ErrorNotice error={error} retry={reload} />{!error && <Bone className="aspect-video max-w-4xl" />}</>;
  const { film, scenes, remarks } = data;
  const live = Boolean(running) && !watching;
  const toDo = remarks.filter((r) => !r.done).length;
  return (
    <>
      {back}
      <PageHead title={film.title} aside={<><Button onClick={() => void open.run()}><FolderOpen className="size-4" aria-hidden />{t.creation.openFolder}</Button><CopyButton text={data.path} label={t.creation.copyPath} /></>}>
        {film.engine && `${t.creation.engine[film.engine]}, ${t.creations.scenes(film.scene_count)}`}
      </PageHead>
      <ErrorNotice error={open.error} />
      <div className="grid gap-x-10 gap-y-10 lg:grid-cols-[minmax(0,1fr)_340px]">
        <div className="min-w-0">
          <CreationStage film={film} scenes={scenes} remarks={remarks} running={running} live={live} version={Math.min(version, Math.max(0, film.videos.length - 1))} onVersion={setVersion} onWatch={setWatching} video={video} now={now} onTime={setNow} onSaid={reload} />
          {scenes.length > 0 && <CreationTimeline film={film} scenes={scenes} remarks={remarks} running={running} drawn={drawn} now={live ? undefined : now} onGo={!live && film.videos.length ? goTo : undefined} />}
          <CreationRender film={film} last={last} />
        </div>
        <div className="min-w-0">
          <div role="tablist" aria-label={film.title} className="mb-5 flex gap-5">
            {tabs.map((k) => <button key={k} type="button" role="tab" id={`onglet-${k}`} aria-selected={tab === k} aria-controls="volet" onClick={() => setTab(k)} className={`font-title text-lg font-semibold tracking-tight transition-colors ${tab === k ? 'text-ink' : 'text-ink-soft/70 hover:text-ink'}`}>{t.creation.tabs[k]}{k === 'remarks' && toDo > 0 && <span className="ml-1.5 inline-grid h-5 min-w-5 place-items-center rounded-full bg-live px-1.5 align-middle font-sans text-xs text-page tabular-nums">{toDo}</span>}</button>)}
          </div>
          <div id="volet" role="tabpanel" aria-labelledby={`onglet-${tab}`} className="lg:max-h-[72dvh] lg:overflow-auto">
            {tab === 'feed' && <CreationFeed filmId={id} events={events} scenes={scenes} />}
            {tab === 'remarks' && <CreationRemarks film={film} path={data.path} remarks={remarks} onGo={film.videos.length && !live ? goTo : undefined} onChanged={reload} />}
            {tab === 'files' && <CreationFiles files={data.files} cut={data.files_cut} />}
          </div>
        </div>
      </div>
    </>
  );
}
