import { MessageCirclePlus, Radio, X } from 'lucide-react';
import { useState, type RefObject } from 'react';
import { Button } from '@components/Button';
import { ago, clock } from '@components/format';
import { LivePicture } from '@components/LivePicture';
import { ErrorNotice } from '@components/Notice';
import { useAction } from '@hooks/useAction';
import { remaining } from '@hooks/remaining';
import { t } from '@locales/index';
import { api, pictureUrl, videoUrl } from '@services/api/client';
import type { Film } from '@services/api/types/Film';
import type { FilmScene } from '@services/api/types/FilmScene';
import type { Remark } from '@services/api/types/Remark';
import type { Render } from '@services/api/types/Render';

interface Props {
  film: Film; scenes: FilmScene[]; remarks: Remark[]; running?: Render; live: boolean;
  version: number; onVersion: (i: number) => void; onWatch: (video: boolean) => void;
  video: RefObject<HTMLVideoElement | null>; now: number; onTime: (sec: number) => void; onSaid: () => void;
}
/** A remark is shown around its moment. */
const NEAR = 1.2;
const sceneAt = (scenes: FilmScene[], sec: number) => scenes.findLast((s) => s.start_sec !== null && s.start_sec <= sec);

/** What is drawn now, or the finished video. A press on the picture says what is wrong, and where. */
export function CreationStage({ film, scenes, remarks, running, live, version, onVersion, onWatch, video, now, onTime, onSaid }: Props) {
  const [asking, setAsking] = useState(false);
  const [spot, setSpot] = useState<{ x: number; y: number }>();
  const [text, setText] = useState('');
  const close = () => { setAsking(false); setSpot(undefined); setText(''); };
  const say = useAction(async () => {
    const scene = live ? running?.scene : sceneAt(scenes, now)?.key;
    await api.addRemark(film.id, { at_sec: live ? null : now, x: spot?.x ?? null, y: spot?.y ?? null, scene: scene || null, video: live ? null : (film.videos[version]?.name ?? null), text });
    close();
    onSaid();
  });
  const has = film.videos.length > 0;
  const n = scenes.findIndex((s) => s.key === running?.scene);
  const left = running && remaining(running);
  const pins = live ? [] : remarks.filter((r) => !r.done && r.x !== null && r.y !== null && r.at_sec !== null && Math.abs(r.at_sec - now) < NEAR);
  return (
    <section>
      <div className="relative aspect-video overflow-hidden rounded-panel bg-[#07080f]">
        {live && running ? <LivePicture render={running} film={film} className="absolute inset-0" />
          : has ? <video ref={video} key={`${version}-${film.videos[version].updated_ms}`} controls={!asking} playsInline preload="metadata" poster={version === 0 ? pictureUrl(film) : undefined} src={videoUrl(film.id, film.videos[version].index)} onTimeUpdate={(e) => onTime(e.currentTarget.currentTime)} onSeeked={(e) => onTime(e.currentTarget.currentTime)} className="size-full" />
          : <div className="grid size-full place-items-center p-8 text-center"><p className="max-w-md text-white/75">{film.can_render ? t.creation.noVideo : t.creation.notWritten}</p></div>}
        {live && running && (
          <div className="pointer-events-none absolute inset-x-0 bottom-0 flex items-end justify-between gap-4 bg-linear-to-t from-black/80 to-transparent p-5 pt-16 text-white">
            <div className="min-w-0"><p className="flex items-center gap-2 text-sm font-semibold"><span className="breathe size-2.5 rounded-full bg-[#ff5a4e]" aria-hidden />{t.creation.live}</p><p className="mt-0.5 truncate font-title text-xl font-semibold">{n >= 0 ? scenes[n].title : t.steps[running.step]}</p><p className="text-sm text-white/75 tabular-nums">{n >= 0 && t.creation.sceneNow(n + 1, scenes.length)}{left !== undefined && `, ${t.creation.left(clock(left))}`}</p></div>
            <span className="font-title text-4xl leading-none font-semibold tabular-nums">{running.progress} %</span>
          </div>
        )}
        {pins.map((r) => <span key={r.id} title={r.text} style={{ left: `${r.x! * 100}%`, top: `${r.y! * 100}%` }} className="pointer-events-none absolute flex -translate-x-3.5 -translate-y-3.5 items-center gap-2"><span className="size-7 shrink-0 rounded-full border-[3px] border-white bg-live shadow-lift" /><span className="line-clamp-2 max-w-56 rounded-control bg-black/80 px-2.5 py-1 text-sm text-white">{r.text}</span></span>)}
        {asking && (
          <button type="button" aria-label={t.creation.commenting} className="absolute inset-0 cursor-crosshair" onClick={(e) => { const r = e.currentTarget.getBoundingClientRect(); setSpot(e.detail ? { x: (e.clientX - r.x) / r.width, y: (e.clientY - r.y) / r.height } : { x: 0.5, y: 0.5 }); }}>
            {!spot && <span className="absolute top-4 left-1/2 -translate-x-1/2 rounded-full bg-white px-4 py-1.5 text-sm font-semibold whitespace-nowrap text-black shadow-lift">{t.creation.commenting}</span>}
            {spot && <span style={{ left: `${spot.x * 100}%`, top: `${spot.y * 100}%` }} className="absolute size-7 -translate-1/2 rounded-full border-[3px] border-white bg-live shadow-lift" />}
          </button>
        )}
        {asking && spot && (
          <form onSubmit={(e) => { e.preventDefault(); void say.run(); }} onKeyDown={(e) => e.key === 'Escape' && close()} style={{ left: `clamp(8px, calc(${spot.x * 100}% + 22px), calc(100% - 19rem))`, top: `clamp(8px, calc(${spot.y * 100}% - 20px), calc(100% - 9rem))` }} className="atelier-arrive absolute w-72 rounded-panel bg-surface p-3 text-ink shadow-lift">
            <textarea autoFocus required rows={2} maxLength={2000} value={text} onChange={(e) => setText(e.target.value)} onKeyDown={(e) => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); if (text.trim()) void say.run(); } }} placeholder={t.creation.commentPlaceholder} aria-label={t.creation.commentPlaceholder} className="w-full resize-none bg-transparent text-sm outline-none placeholder:text-ink-soft" />
            <div className="mt-1 flex justify-end gap-1"><Button kind="quiet" className="!h-8" onClick={close}>{t.creation.cancel}</Button><Button kind="main" type="submit" className="!h-8" disabled={say.busy || !text.trim()}>{t.creation.send}</Button></div>
          </form>
        )}
      </div>
      <ErrorNotice error={say.error} />
      <div className="mt-3 flex flex-wrap items-center gap-2">
        {(has || live) && <Button aria-pressed={asking} onClick={() => { if (asking) return close(); video.current?.pause(); setAsking(true); }}>{asking ? <X className="size-4" aria-hidden /> : <MessageCirclePlus className="size-4" aria-hidden />}{asking ? t.creation.cancel : t.creation.comment}</Button>}
        {running && has && <Button kind="quiet" onClick={() => onWatch(live)}><Radio className="size-4" aria-hidden />{live ? t.creation.video : t.creation.live}</Button>}
        {film.videos.length > 1 && !live && <label className="ml-auto flex items-center gap-2 text-sm text-ink-soft">{t.creation.versions}<select value={version} onChange={(e) => onVersion(Number(e.target.value))} className="h-9 rounded-control bg-sunken px-2 font-medium text-ink">{film.videos.map((v, i) => <option key={v.name} value={i}>{v.name}, {ago(v.updated_ms)}</option>)}</select></label>}
      </div>
    </section>
  );
}
