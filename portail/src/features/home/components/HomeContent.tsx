import { FolderPlus, Plug } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { Button, ButtonLink } from '@components/Button';
import { ErrorNotice } from '@components/Notice';
import { CreationsCollection } from '@features/creations/components/CreationsCollection';
import { CreationsCreate } from '@features/creations/components/CreationsCreate';
import { useFilms } from '@hooks/useFilms';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/index';
import { HomeHero } from './HomeHero';
import { HomeLive } from './HomeLive';
import { HomeSteps } from './HomeSteps';

/** One page for all there is: what is being drawn, what is finished, what waits for a correction. */
export function HomeContent() {
  const { data: films, error, reload } = useFilms();
  const { queue, activity } = useLive();
  const create = useRef<HTMLDialogElement>(null);
  useEffect(() => { document.title = `${t.home.title} · ${t.app}`; }, []);
  const running = queue?.renders.find((r) => r.status === 'running');
  const newcomer = films !== undefined && !films.some((f) => f.videos.length > 0);
  const open = () => create.current?.showModal();
  return (
    <>
      {running ? <HomeLive render={running} film={films?.find((f) => f.id === running.film_id)} /> : (
        <HomeHero tall={newcomer}>
          <h1 className="text-[clamp(2.1rem,4.4vw,3.6rem)] leading-[1.02]">{t.home.headline}</h1>
          <p className="mt-4 max-w-[30rem] text-white/80">{t.home.lead}</p>
          <div className="mt-6 flex flex-wrap gap-2.5">
            <Button onClick={open} className="!border-transparent !bg-white !text-black hover:!bg-white/85"><FolderPlus className="size-4" aria-hidden />{t.creations.create}</Button>
            {activity.length === 0 && <ButtonLink to="/connexion" className="!border-white/35 !bg-white/10 !text-white hover:!bg-white/20"><Plug className="size-4" aria-hidden />{t.home.connect}</ButtonLink>}
          </div>
        </HomeHero>
      )}
      <CreationsCreate ref={create} />
      {newcomer && <HomeSteps />}
      <div className="mt-10"><ErrorNotice error={error} retry={reload} /><CreationsCollection films={films} loading={!films && !error} onCreate={open} /></div>
    </>
  );
}
