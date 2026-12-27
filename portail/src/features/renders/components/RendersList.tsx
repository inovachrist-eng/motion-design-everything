import { Pause, Play } from 'lucide-react';
import { useCallback } from 'react';
import { Button, ButtonLink } from '@components/Button';
import { Bone, ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { useAction } from '@hooks/useAction';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/fr';
import { api } from '@services/api/client';
import { RendersRow } from './RendersRow';

export function RendersList() {
  const { queue, setQueue, open } = useLive();
  const paused = queue?.paused ?? false;
  const pause = useAction(useCallback(async () => setQueue(await api.setQueue({ paused: !paused, max_renders: null })), [paused, setQueue]));
  return (
    <>
      <PageHead title={t.renders.title} aside={queue && queue.renders.length > 0 && <Button onClick={() => void pause.run()} disabled={pause.busy}>{paused ? <Play className="size-4" aria-hidden /> : <Pause className="size-4" aria-hidden />}{paused ? t.renders.resume : t.renders.pause}</Button>}>
        {paused && t.renders.pausedHelp}
      </PageHead>
      <ErrorNotice error={pause.error} />
      {!queue && open !== false && <Bone className="h-64" />}
      {queue?.renders.length === 0 && <div className="max-w-xl py-6"><h2 className="text-xl">{t.renders.none}</h2><p className="mt-2 mb-6 text-ink-soft">{t.renders.noneHelp}</p><ButtonLink kind="main" to="/films">{t.renders.chooseFilm}</ButtonLink></div>}
      {queue && queue.renders.length > 0 && <ul className="divide-y divide-line border-y border-line">{queue.renders.map((r) => <RendersRow key={r.id} render={r} />)}</ul>}
    </>
  );
}
