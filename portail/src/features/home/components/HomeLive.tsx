import { ArrowRight, Pause, Play } from 'lucide-react';
import { useCallback, useEffect, useRef } from 'react';
import { gsap } from 'gsap';
import { Link } from 'react-router-dom';
import { LivePicture } from '@components/LivePicture';
import { clock } from '@components/format';
import { ErrorNotice } from '@components/Notice';
import { useAction } from '@hooks/useAction';
import { useLive } from '@hooks/useLive';
import { moves } from '@hooks/useMotion';
import { remaining } from '@hooks/remaining';
import { t } from '@locales/index';
import { api } from '@services/api/client';
import type { Film } from '@services/api/types/Film';
import type { Render } from '@services/api/types/Render';

/** A video is being drawn: the page opens on it, as large as it can. */
export function HomeLive({ render, film }: { render: Render; film?: Film }) {
  const { queue, setQueue } = useLive();
  const box = useRef<HTMLElement>(null);
  const waiting = queue?.renders.filter((r) => r.status === 'queued').length ?? 0;
  const paused = queue?.paused ?? false;
  const hold = useAction(useCallback(async () => setQueue(await api.setQueue({ paused: !paused, max_renders: null })), [paused, setQueue]));
  useEffect(() => {
    if (!moves()) return;
    const scope = gsap.context(() => { gsap.from('[data-in]', { opacity: 0, y: 26, duration: 0.9, stagger: 0.08, ease: 'expo.out' }); }, box);
    return () => scope.revert();
  }, [render.id]);
  const left = remaining(render);
  return (
    <section ref={box} aria-label={t.home.drawing} className="relative isolate h-[clamp(25rem,64dvh,40rem)] overflow-hidden rounded-[22px] bg-[#07080f] text-white">
      <LivePicture render={render} film={film} className="absolute inset-0 -z-10" cover />
      <div className="absolute inset-0 -z-10 bg-[linear-gradient(0deg,rgb(5_6_14/88%),rgb(5_6_14/30%)_45%,transparent_72%)]" aria-hidden />
      <div className="flex h-full flex-col justify-end p-6 sm:p-10">
        <p data-in className="flex items-center gap-2.5 text-sm font-semibold"><span className="breathe size-2.5 rounded-full bg-[#ff5a4e]" aria-hidden />{t.home.drawing}</p>
        <div className="mt-2 flex flex-wrap items-end justify-between gap-x-8 gap-y-5">
          <div data-in className="min-w-0">
            <h1 className="text-[clamp(2rem,4.2vw,3.4rem)] leading-[1.03] break-words">{render.film_title}</h1>
            <p className="mt-2 text-white/80 tabular-nums">{render.scene ? `${t.steps.scene} « ${render.scene} »` : t.steps[render.step]}{left !== undefined && `, ${t.creation.left(clock(left))}`}</p>
          </div>
          <div data-in className="flex items-end gap-6">
            <span className="font-title text-6xl leading-none font-semibold tabular-nums">{render.progress}<span className="text-2xl"> %</span></span>
            <Link to={`/creations/${render.film_id}`} className="inline-flex h-11 items-center gap-2 rounded-control bg-white px-5 text-sm font-semibold text-black transition-colors hover:bg-white/85">{t.home.follow}<ArrowRight className="size-4" aria-hidden /></Link>
          </div>
        </div>
        {(waiting > 0 || paused) && <p data-in className="mt-5 flex flex-wrap items-center gap-3 text-sm text-white/75">{paused ? t.home.paused : t.home.next(waiting)}<button type="button" disabled={hold.busy} onClick={() => void hold.run()} className="inline-flex items-center gap-1.5 font-semibold text-white underline-offset-4 hover:underline">{paused ? <Play className="size-3.5 fill-current" aria-hidden /> : <Pause className="size-3.5 fill-current" aria-hidden />}{paused ? t.home.resume : t.home.hold}</button></p>}
        <ErrorNotice error={hold.error} />
      </div>
    </section>
  );
}
