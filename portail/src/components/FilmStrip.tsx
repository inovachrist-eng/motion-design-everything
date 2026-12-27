import { useState } from 'react';
import { pictureUrl } from '@services/api/client';
import type { Film } from '@services/api/types/Film';

/** Moments the program draws side by side (`STRIP` in pictures.rs). */
export const MOMENTS = 12;

/** One moment of a film, cut out of its strip. */
export function FilmMoment({ film, index, className = '' }: { film: Film; index: number; className?: string }) {
  return (
    <div
      aria-hidden
      className={`bg-black bg-no-repeat ${className}`}
      style={{ backgroundImage: `url("${pictureUrl(film, true)}")`, backgroundSize: `${MOMENTS * 100}% 100%`, backgroundPosition: `${(index / (MOMENTS - 1)) * 100}% 0` }}
    />
  );
}

/** The whole film laid flat: move over it to look, press to go there. */
export function FilmStrip({ film, onPick, label }: { film: Film; onPick?: (part: number) => void; label?: (part: number) => string }) {
  const [over, setOver] = useState<number>();
  return (
    <div className="flex h-14 gap-px overflow-hidden rounded-control" onPointerLeave={() => setOver(undefined)}>
      {Array.from({ length: MOMENTS }, (_, i) => {
        const look = `h-full min-w-0 transition-[flex-grow,opacity] duration-300 ease-out ${over === undefined || over === i ? 'opacity-100' : 'opacity-55'}`;
        const grow = { flexGrow: over === i ? 2.6 : 1, flexBasis: 0 };
        return onPick ? (
          <button key={i} type="button" aria-label={label?.((i + 0.5) / MOMENTS)} className={look} style={grow} onPointerEnter={() => setOver(i)} onFocus={() => setOver(i)} onBlur={() => setOver(undefined)} onClick={() => onPick((i + 0.5) / MOMENTS)}>
            <StripCell film={film} index={i} />
          </button>
        ) : (
          <div key={i} className={look} style={grow} onPointerEnter={() => setOver(i)}><StripCell film={film} index={i} /></div>
        );
      })}
    </div>
  );
}

/** Keeps the 16:9 shape of a moment while its cell widens, showing the middle of it. */
function StripCell({ film, index }: { film: Film; index: number }) {
  return (
    <span className="relative block size-full overflow-hidden bg-black">
      <span className="absolute top-0 left-1/2 block aspect-video h-full min-w-full -translate-x-1/2">
        <FilmMoment film={film} index={index} className="size-full" />
      </span>
    </span>
  );
}
