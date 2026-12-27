import { clock } from '@components/format';
import { t } from '@locales/fr';
import type { FilmScene } from '@services/api/types/FilmScene';

/** The scenes in order. A time is a button only when it is known. */
export function FilmDetailScenes({ scenes, videoSeconds, goTo }: { scenes: FilmScene[]; videoSeconds: number | null; goTo?: (sec: number) => void }) {
  // The project may have changed since the video: beyond its end, a scene cannot be shown.
  const reachable = (s: FilmScene) => goTo && s.start_sec !== null && (videoSeconds === null || s.start_sec < videoSeconds);
  return (
    <section>
      <h2 className="mb-2">{t.film.scenes}</h2>
      <ol className="divide-y divide-line">
        {scenes.map((s, i) => {
          const inside = <><span className="w-7 shrink-0 text-right text-ink-soft tabular-nums">{i + 1}</span><span className="min-w-0 flex-1 truncate">{s.title}</span>{s.start_sec !== null && <span className="text-ink-soft tabular-nums">{clock(s.start_sec)}</span>}</>;
          const row = 'flex w-full items-center gap-4 rounded-control px-3 py-2.5 text-left text-sm';
          return <li key={`${s.key}-${i}`}>{reachable(s) ? <button type="button" onClick={() => goTo?.(s.start_sec ?? 0)} className={`${row} transition-colors hover:bg-sunken/60`}>{inside}</button> : <div className={row}>{inside}</div>}</li>;
        })}
      </ol>
    </section>
  );
}
