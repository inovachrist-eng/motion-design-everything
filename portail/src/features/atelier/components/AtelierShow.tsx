import { Pause, Play } from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { useAsync } from '@hooks/useAsync';
import { useSeen } from '@hooks/useSeen';
import { t } from '@locales/index';
import { api, atelierFileUrl, pictureUrl } from '@services/api/client';
import type { AtelierCard } from '@services/api/types/AtelierCard';
import type { AtelierFilm } from '@services/api/types/AtelierFilm';
import { iconOf } from '../data/kinds';
import { acts, heart, heights, inks, type Ink } from '../data/shows';

interface Shown { card: AtelierCard; films: AtelierFilm[]; large?: boolean }
const PICTURE = /\.(webp|jpe?g|png|svg)$/i;
const fill = 'absolute inset-0 size-full';

/** The picture that shows an item: its own, else that of the last film it served in. */
export function pictureOf(card: AtelierCard, films: AtelierFilm[]): string | undefined {
  if (card.show && PICTURE.test(card.show)) return atelierFileUrl(card);
  const film = films.find((f) => f.has_video && card.films.includes(f.id));
  return film && card.kind === 'composant' ? pictureUrl(film) : undefined;
}

const ink: Record<Ink, string> = { word: 'font-semibold text-ink', text: 'text-ink underline decoration-line-strong underline-offset-3', note: 'text-ink-soft italic', plain: 'text-ink-soft' };
/** The code itself, from what it offers. It fades where the file goes on. */
function Code({ card, large, seen }: { card: AtelierCard; large?: boolean; seen: boolean }) {
  const { data } = useAsync(useCallback(() => (seen && card.show ? api.atelierText(card) : Promise.resolve(undefined)), [card, seen]));
  return (
    <pre aria-hidden={!large} className={`${fill} overflow-hidden p-4 font-mono leading-relaxed [mask-image:linear-gradient(#000_55%,transparent)] ${large ? 'text-xs' : 'text-[0.6875rem]'}`}>
      {data && heart(data, large ? 14 : 9).map((line, i) => <div key={i} className="min-h-[1.6em] whitespace-pre">{inks(line).map(([kind, said], j) => <span key={j} className={ink[kind]}>{said}</span>)}</div>)}
    </pre>
  );
}

/** Heard on the spot. The bars are the real sound, and fill as it plays. */
function Sound({ card, large, seen }: { card: AtelierCard; large?: boolean; seen: boolean }) {
  const url = atelierFileUrl(card);
  const count = large ? 72 : 48;
  const audio = useRef<HTMLAudioElement>(null);
  const [part, setPart] = useState(0);
  const [on, setOn] = useState(false);
  const { data, error } = useAsync(useCallback(async () => {
    if (!seen) return undefined;
    const file = await (await fetch(url)).arrayBuffer();
    return heights((await new OfflineAudioContext(1, 1, 22_050).decodeAudioData(file)).getChannelData(0), count);
  }, [seen, url, count]));
  useEffect(() => {
    if (!on) return;
    let next = 0;
    const follow = () => { const a = audio.current; if (a?.duration) setPart(a.currentTime / a.duration); next = requestAnimationFrame(follow); };
    follow();
    return () => cancelAnimationFrame(next);
  }, [on]);
  return (
    <div className={`${fill} flex items-center gap-4 px-4`}>
      <button type="button" aria-label={`${on ? t.atelier.pause : t.atelier.play} : ${card.name}`} disabled={Boolean(error)} onClick={() => { if (on) audio.current?.pause(); else audio.current?.play().catch(() => setOn(false)); }} className="relative z-10 grid size-11 shrink-0 place-items-center rounded-full bg-primary text-on-primary transition-colors hover:bg-primary-hover disabled:opacity-40">
        {on ? <Pause className="size-5" aria-hidden /> : <Play className="ml-0.5 size-5" aria-hidden />}
      </button>
      <svg viewBox={`0 0 ${count * 4} 100`} preserveAspectRatio="none" className="h-3/5 min-w-0 flex-1" aria-hidden>
        {(data ?? Array.from({ length: count }, () => 0.02)).map((h, i) => <rect key={i} x={i * 4} y={50 - Math.max(2, h * 48)} width="2.4" height={Math.max(4, h * 96)} className={i / count < part ? 'fill-ink' : 'fill-ink/30'} />)}
      </svg>
      <audio ref={audio} src={seen ? url : undefined} preload="none" onPlay={() => setOn(true)} onPause={() => setOn(false)} onEnded={() => setPart(0)} />
    </div>
  );
}

/** The colours at work, one on the other, as a film would use them. */
function Colours({ card, large }: { card: AtelierCard; large?: boolean }) {
  const { fond, plan = fond, texte, second = texte, accent = texte } = card.colours;
  return (
    <div className={`${fill} overflow-hidden`} style={{ background: fond }}>
      <span className="absolute -right-[12%] -bottom-[46%] aspect-square w-[62%] rounded-full" style={{ background: plan }} />
      <span className="absolute right-[13%] bottom-[17%] aspect-square w-[17%] rounded-full" style={{ background: accent }} />
      <span className={`absolute top-[14%] left-[8%] font-title leading-none font-bold ${large ? 'text-7xl' : 'text-6xl'}`} style={{ color: texte }}>Aa</span>
      <span className="absolute bottom-[14%] left-[8%] max-w-[48%] text-sm leading-snug font-medium" style={{ color: second }}>{t.atelier.pangram}</span>
    </div>
  );
}

/** A model of film is a shape in time: each act takes its real part of it. */
function Acts({ card, seen, large }: { card: AtelierCard; seen: boolean; large?: boolean }) {
  const { data } = useAsync(useCallback(() => (seen ? api.atelierItem(card.id) : Promise.resolve(undefined)), [card.id, seen]));
  const all = data ? acts(data.body) : [];
  if (data && all.length < 2) return <Said card={card} large={large} />;
  const end = Math.max(...all.map((a) => a.to ?? 0), 1);
  return (
    <ol className={`${fill} flex items-stretch gap-1.5 p-4`}>
      {all.map((a, i) => (
        <li key={i} className="flex min-w-0 flex-col justify-end" style={{ flexGrow: Math.max(0.16, ((a.to ?? end * 1.12) - a.from) / end), flexBasis: 0 }}>
          {large && <span className="mb-2 line-clamp-4 text-xs leading-snug break-words hyphens-auto">{a.words}</span>}
          <span className="block rounded-control bg-ink" style={{ height: `${large ? 34 : 38 + 46 * Math.sin(((i + 0.6) / all.length) * Math.PI)}%`, opacity: 0.35 + (0.65 * (i + 1)) / all.length }} />
          <span className="mt-1.5 text-[0.6875rem] text-ink-soft tabular-nums">{a.from} s</span>
        </li>
      ))}
    </ol>
  );
}

/** A lesson is a sentence: it is shown as one. */
function Said({ card, large }: { card: AtelierCard; large?: boolean }) {
  const Icon = iconOf[card.kind];
  return (
    <div className={`${fill} flex flex-col justify-between p-4`}>
      <Icon className="size-5 shrink-0 text-ink-soft" aria-hidden />
      <p className={`font-title leading-snug font-semibold text-balance ${large ? 'line-clamp-5 text-xl' : 'line-clamp-4 text-[0.9375rem]'}`}>{card.summary}</p>
    </div>
  );
}

/** Its summary is already written in the picture: no need to say it twice. */
export const saysItself = (card: AtelierCard) => card.kind === 'lecon' || card.kind === 'skill';

/** What an item looks, sounds or reads like. Each kind has its own way to be recognised at a glance. */
export function AtelierShow({ card, films, large }: Shown) {
  const [ref, seen] = useSeen<HTMLDivElement>();
  const picture = pictureOf(card, films);
  const [lost, setLost] = useState<string>();
  return (
    <div ref={ref} className={`relative overflow-hidden rounded-panel bg-sunken ${card.kind === 'son' && large ? 'h-28' : 'aspect-video'}`}>
      {picture && lost !== picture
        ? <img src={picture} alt="" width={720} height={405} loading="lazy" decoding="async" onError={() => setLost(picture)} className={`${fill} object-cover transition-transform duration-500 ease-out group-hover:scale-[1.035]`} />
        : card.kind === 'son' && card.show ? <Sound card={card} large={large} seen={seen} />
          : card.kind === 'style' && card.colours.fond && card.colours.texte ? <Colours card={card} large={large} />
            : card.kind === 'modele' ? <Acts card={card} seen={seen} large={large} />
              : card.show && !PICTURE.test(card.show) && card.kind !== 'son' ? <Code card={card} large={large} seen={seen} />
                : <Said card={card} large={large} />}
    </div>
  );
}

/** The colours of a style by name, ready to copy. */
export function Swatches({ card }: { card: AtelierCard }) {
  const [copied, setCopied] = useState<string>();
  return (
    <ul className="flex flex-wrap gap-x-5 gap-y-2">
      {Object.entries(card.colours).map(([role, colour]) => colour && (
        <li key={role}><button type="button" title={t.atelier.copyColour} onClick={() => navigator.clipboard.writeText(colour).then(() => setCopied(role), () => undefined)} className="group/c flex min-h-9 items-center gap-2 text-left text-[0.8125rem]">
          <span className="size-6 rounded-full border border-line-strong transition-transform group-hover/c:scale-110" style={{ background: colour }} />
          <span><span className="font-medium">{role}</span> <span className="font-mono text-ink-soft" aria-live="polite">{copied === role ? t.atelier.copied : colour}</span></span>
        </button></li>
      ))}
    </ul>
  );
}
