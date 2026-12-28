import { useEffect, useState } from 'react';
import { t } from '@locales/index';
import { livePictureUrl, pictureUrl } from '@services/api/client';
import type { Film } from '@services/api/types/Film';
import type { Render } from '@services/api/types/Render';

const EVERY = 1500;

/** The picture the engine has just drawn. The next one is read before it is shown: never a blank between two. */
export function LivePicture({ render, film, cover = false, className = '' }: { render: Render; film?: Film; cover?: boolean; className?: string }) {
  const { id } = render;
  /** Nothing is drawn while the project is read: asking then only fills the log with refusals. */
  const draws = !['attente', 'preparation'].includes(render.step);
  const [shown, setShown] = useState<{ of: string; src: string }>();
  useEffect(() => {
    if (!draws) return;
    let turn = 0;
    let timer: ReturnType<typeof setTimeout>;
    let gone = false;
    const next = () => {
      if (document.hidden) { timer = setTimeout(next, EVERY); return; }
      const src = livePictureUrl(id, ++turn);
      const img = new Image();
      const again = () => { if (!gone) timer = setTimeout(next, EVERY); };
      img.onload = () => { if (!gone) setShown({ of: id, src }); again(); };
      img.onerror = again;
      img.src = src;
    };
    next();
    return () => { gone = true; clearTimeout(timer); };
  }, [id, draws]);
  const src = shown?.of === id ? shown.src : undefined;
  const fit = cover ? 'object-cover' : 'object-contain';
  return (
    <div className={`overflow-hidden bg-[#07080f] ${className}`}>
      {src ? <img src={src} alt="" className={`size-full ${fit}`} />
        : film?.videos.length ? <img src={pictureUrl(film)} alt="" className={`size-full ${fit} opacity-35`} />
        : <div className="grid size-full place-items-center"><p className="breathe text-sm text-white/70">{t.creation.liveWait}</p></div>}
    </div>
  );
}
