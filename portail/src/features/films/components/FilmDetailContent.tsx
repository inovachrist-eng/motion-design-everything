import { ChevronLeft, FolderOpen } from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { Link, useSearchParams } from 'react-router-dom';
import { Button } from '@components/Button';
import { CopyButton } from '@components/CopyButton';
import { Bone, ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { useAction } from '@hooks/useAction';
import { useFilm } from '@hooks/useFilms';
import { t } from '@locales/fr';
import { api } from '@services/api/client';
import { FilmDetailFiles } from './FilmDetailFiles';
import { FilmDetailPlayer } from './FilmDetailPlayer';
import { FilmDetailRender } from './FilmDetailRender';
import { FilmDetailScenes } from './FilmDetailScenes';

export function FilmDetailContent({ id }: { id: string }) {
  const { data, error, reload } = useFilm(id);
  const [params] = useSearchParams();
  const [version, setVersion] = useState(0);
  const video = useRef<HTMLVideoElement>(null);
  const open = useAction(useCallback(() => api.openFolder(id), [id]));
  const goTo = useCallback((sec: number) => {
    const v = video.current;
    if (!v) return;
    v.currentTime = sec;
    // The browser may refuse to play before a first press: the controls stay there.
    void v.play().catch(() => {});
    v.scrollIntoView({ block: 'nearest' });
  }, []);
  const asked = params.get('a');
  const ready = Boolean(data);
  useEffect(() => {
    if (ready && asked !== null) goTo(Number(asked) || 0);
  }, [ready, asked, goTo]);

  const back = <Link to="/films" className="mb-3 inline-flex items-center gap-1 text-sm font-medium text-ink-soft hover:text-ink"><ChevronLeft className="size-4" aria-hidden />{t.film.back}</Link>;
  if (!data) return <>{back}<ErrorNotice error={error} retry={reload} />{!error && <Bone className="aspect-video max-w-4xl" />}</>;
  const { film } = data;
  const seconds = film.duration_sec;
  return (
    <>
      {back}
      <PageHead title={film.title} aside={<><Button onClick={() => void open.run()}><FolderOpen className="size-4" aria-hidden />{t.film.openFolder}</Button><CopyButton text={data.path} label={t.film.copyPath} /></>}>
        {film.engine && `${t.film.engine[film.engine]} · ${t.films.scenes(film.scene_count)}`}
      </PageHead>
      <ErrorNotice error={open.error} />
      <div className="grid gap-10 lg:grid-cols-[minmax(0,1fr)_300px]">
        <div className="flex min-w-0 flex-col gap-10">
          <FilmDetailPlayer ref={video} film={film} version={Math.min(version, Math.max(0, film.videos.length - 1))} onVersion={setVersion} goTo={goTo} />
          {data.scenes.length > 0 && <FilmDetailScenes scenes={data.scenes} videoSeconds={seconds} goTo={film.videos.length ? goTo : undefined} />}
        </div>
        <div className="flex min-w-0 flex-col gap-10">
          <FilmDetailRender film={film} renders={data.renders} />
          <FilmDetailFiles files={data.files} cut={data.files_cut} />
        </div>
      </div>
    </>
  );
}
