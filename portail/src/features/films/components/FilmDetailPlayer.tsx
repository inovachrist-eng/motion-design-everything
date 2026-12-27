import type { Ref } from 'react';
import { FilmStrip } from '@components/FilmStrip';
import { ago, clock, size } from '@components/format';
import { t } from '@locales/fr';
import { pictureUrl, videoUrl } from '@services/api/client';
import type { Film } from '@services/api/types/Film';

export function FilmDetailPlayer({ ref, film, version, onVersion, goTo }: { ref: Ref<HTMLVideoElement>; film: Film; version: number; onVersion: (i: number) => void; goTo: (sec: number) => void }) {
  if (!film.videos.length) return <div className="grid aspect-video place-items-center rounded-panel bg-sunken p-8 text-center"><p className="max-w-md text-ink-soft">{film.can_render ? t.film.noVideo : t.film.notWritten}</p></div>;
  const length = film.duration_sec;
  const newest = version === 0;
  return (
    <section>
      <video ref={ref} key={`${film.id}-${version}-${film.updated_ms}`} controls playsInline preload="metadata" poster={newest ? pictureUrl(film) : undefined} src={videoUrl(film.id, film.videos[version].index)} className="aspect-video w-full rounded-panel bg-black" />
      {/* The strip shows the newest video: another version may not have the same moments. */}
      {newest && <div className="mt-2"><FilmStrip film={film} onPick={length ? (p) => goTo(p * length) : undefined} label={(p) => t.film.from(clock(p * (length ?? 0)))} /></div>}
      {film.videos.length > 1 && (
        <div className="mt-6">
          <h2 className="mb-2">{t.film.versions}</h2>
          <ul className="divide-y divide-line">
            {film.videos.map((v, i) => (
              <li key={v.name}><button type="button" aria-pressed={i === version} onClick={() => onVersion(i)} className={`flex w-full items-center gap-4 rounded-control px-3 py-2.5 text-left text-sm transition-colors ${i === version ? 'bg-sunken font-semibold' : 'hover:bg-sunken/60'}`}><span className="min-w-0 flex-1 truncate">{v.name}</span><span className="text-ink-soft tabular-nums">{size(v.size_bytes)}</span><span className="hidden w-28 text-right text-ink-soft sm:block">{ago(v.updated_ms)}</span></button></li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}
