import { ButtonLink } from '@components/Button';
import { Bone, ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { useFilms } from '@hooks/useFilms';
import { t } from '@locales/fr';
import { HomeLatest } from './HomeLatest';
import { HomeNow } from './HomeNow';
import { HomeStage } from './HomeStage';

export function HomeContent() {
  const { data: films, error, reload } = useFilms();
  const latest = films?.find((f) => f.videos.length > 0);
  const others = films?.filter((f) => f !== latest && f.videos.length > 0).slice(0, 4) ?? [];
  return (
    <>
      <PageHead title={t.home.title} />
      <ErrorNotice error={error} retry={reload} />
      <div className="grid gap-10 xl:grid-cols-[minmax(0,1fr)_320px]">
        <div>
          {!films && !error && <Bone className="aspect-video" />}
          {latest && <HomeStage film={latest} />}
          {films && !latest && <div className="max-w-xl"><h2 className="text-xl">{t.films.none}</h2><p className="mt-2 mb-6 text-ink-soft">{t.films.noneHelp}</p><ButtonLink kind="main" to="/films">{t.films.create}</ButtonLink></div>}
        </div>
        <div className="flex flex-col gap-10"><HomeNow />{others.length > 0 && <HomeLatest films={others} />}</div>
      </div>
    </>
  );
}
