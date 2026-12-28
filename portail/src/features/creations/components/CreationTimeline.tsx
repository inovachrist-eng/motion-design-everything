import { useState } from 'react';
import { FilmMoment, MOMENTS } from '@components/FilmStrip';
import { clock } from '@components/format';
import { t } from '@locales/index';
import type { Film } from '@services/api/types/Film';
import type { FilmScene } from '@services/api/types/FilmScene';
import type { Remark } from '@services/api/types/Remark';
import type { Render } from '@services/api/types/Render';

interface Props { film: Film; scenes: FilmScene[]; remarks: Remark[]; running?: Render; drawn: Set<string>; now?: number; onGo?: (sec: number) => void }

/** The scenes side by side, as wide as they last. While they are drawn, each one lights up when it is ready. */
export function CreationTimeline({ film, scenes, remarks, running, drawn, now, onGo }: Props) {
  const [over, setOver] = useState<number>();
  const total = scenes.reduce((n, s) => n + (s.duration_sec ?? 4), 0);
  const starts = scenes.map((_, i) => scenes.slice(0, i).reduce((n, s) => n + (s.duration_sec ?? 4), 0));
  const here = now === undefined ? scenes.findIndex((s) => s.key === running?.scene) : starts.findLastIndex((s) => s <= now);
  const told = scenes[over ?? here];
  const pictured = film.videos.length > 0;
  return (
    <section aria-label={t.creation.scenes} className="mt-5">
      <p className="mb-2 flex min-h-6 items-baseline justify-between gap-4 text-sm"><span className="truncate font-semibold">{told ? told.title : t.creation.scenes}</span><span className="shrink-0 text-ink-soft tabular-nums">{told ? `${clock(starts[over ?? here])} / ` : ''}{clock(total)}</span></p>
      <div className="relative">
        <ol className="flex h-16 gap-0.5" onPointerLeave={() => setOver(undefined)}>
          {scenes.map((s, i) => {
            const isNow = i === here;
            const waits = running && now === undefined && !drawn.has(s.key) && !isNow;
            const moment = Math.min(MOMENTS - 1, Math.floor(((starts[i] + (s.duration_sec ?? 4) / 2) / total) * MOMENTS));
            const look = `relative block size-full overflow-hidden rounded-[5px] transition-[opacity,translate] duration-300 ease-out ${over === i ? '-translate-y-1.5' : ''} ${waits ? 'opacity-30' : ''}`;
            const inside = <>{pictured ? <span className="absolute top-0 left-1/2 block aspect-video h-full min-w-full -translate-x-1/2"><FilmMoment film={film} index={moment} className="size-full" /></span> : <span className="grid size-full place-items-center bg-sunken text-xs font-semibold text-ink-soft tabular-nums">{i + 1}</span>}{isNow && <span className={`absolute inset-0 rounded-[5px] ring-[3px] ring-live ring-inset ${running && now === undefined ? 'breathe' : ''}`} />}</>;
            return (
              <li key={`${s.key}-${i}`} style={{ flexGrow: over === i ? Math.max((s.duration_sec ?? 4), total / 12) : (s.duration_sec ?? 4), flexBasis: 0 }} className="min-w-0 transition-[flex-grow] duration-300 ease-out" onPointerEnter={() => setOver(i)}>
                {onGo ? <button type="button" aria-label={`${s.title}, ${t.creation.from(clock(starts[i]))}`} className={look} onFocus={() => setOver(i)} onBlur={() => setOver(undefined)} onClick={() => onGo(starts[i])}>{inside}</button> : <span className={look}>{inside}</span>}
              </li>
            );
          })}
        </ol>
        {remarks.filter((r) => !r.done && r.at_sec !== null).map((r) => <span key={r.id} title={r.text} style={{ left: `${Math.min(100, (r.at_sec! / total) * 100)}%` }} className="pointer-events-none absolute -bottom-1.5 size-3 -translate-x-1/2 rounded-full border-2 border-page bg-live" />)}
      </div>
    </section>
  );
}
