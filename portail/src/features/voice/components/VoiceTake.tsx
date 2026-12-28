import { Download, Pause, Play } from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { clock } from '@components/format';
import { t } from '@locales/index';
import type { Speech } from '@services/api/voice-types';

const BARS = 120;

/** The loudest point of each slice of the sound. */
async function peaksOf(url: string): Promise<{ peaks: number[]; sec: number }> {
  const bytes = await (await fetch(url)).arrayBuffer();
  const sound = await new OfflineAudioContext(1, 1, 44_100).decodeAudioData(bytes);
  const data = sound.getChannelData(0);
  const part = Math.floor(data.length / BARS) || 1;
  const peaks = Array.from({ length: BARS }, (_, i) => { let top = 0; for (let j = i * part; j < (i + 1) * part; j += 8) top = Math.max(top, Math.abs(data[j] ?? 0)); return top; });
  const most = Math.max(0.01, ...peaks);
  return { peaks: peaks.map((p) => p / most), sec: sound.duration };
}

/** A take as its own shape: press anywhere in it to listen from there. */
export function VoiceTake({ take, name, note, autoPlay, onPlay, silent }: { take: Speech; name: string; note: string; autoPlay: boolean; onPlay: () => void; silent: boolean }) {
  const audio = useRef<HTMLAudioElement>(null);
  const glass = useRef<HTMLCanvasElement>(null);
  const [shape, setShape] = useState<{ peaks: number[]; sec: number }>();
  const [playing, setPlaying] = useState(false);
  useEffect(() => { let on = true; peaksOf(take.url).then((s) => on && setShape(s), () => {}); return () => { on = false; }; }, [take.url]);
  useEffect(() => { if (autoPlay) void audio.current?.play().catch(() => {}); }, [autoPlay]);
  useEffect(() => { if (silent) audio.current?.pause(); }, [silent]);

  const draw = useCallback(() => {
    const el = glass.current; const a = audio.current;
    if (!el || !a) return;
    const g = el.getContext('2d')!;
    const ratio = Math.min(2, devicePixelRatio);
    const [w, h] = [el.clientWidth, el.clientHeight];
    if (el.width !== Math.round(w * ratio)) { el.width = Math.round(w * ratio); el.height = Math.round(h * ratio); }
    g.setTransform(ratio, 0, 0, ratio, 0, 0); g.clearRect(0, 0, w, h);
    const css = getComputedStyle(el);
    const at = (a.currentTime / (a.duration || shape?.sec || 1)) * BARS;
    const step = w / BARS;
    for (let i = 0; i < BARS; i++) {
      const p = shape?.peaks[i] ?? 0.08;
      const close = playing ? Math.max(0, 1 - Math.abs(i - at) / 5) : 0;
      const tall = Math.max(3, p * h * (0.78 + close * 0.22));
      g.fillStyle = i <= at && a.currentTime > 0 ? css.getPropertyValue('--live') : css.getPropertyValue('--line-strong');
      g.beginPath(); g.roundRect(i * step + step * 0.18, (h - tall) / 2, step * 0.64, tall, step * 0.32); g.fill();
    }
  }, [shape, playing]);
  useEffect(() => {
    draw();
    if (!playing) return;
    let id = requestAnimationFrame(function turn() { draw(); id = requestAnimationFrame(turn); });
    return () => cancelAnimationFrame(id);
  }, [draw, playing]);

  const toggle = () => { const a = audio.current!; if (a.paused) void a.play(); else a.pause(); };
  return (
    <li className="atelier-arrive flex items-center gap-5">
      <button type="button" aria-label={`${playing ? t.voice.pause : t.voice.play} ${name}`} onClick={toggle} className="grid size-12 shrink-0 place-items-center rounded-full bg-primary text-on-primary transition-transform active:scale-95">{playing ? <Pause className="size-5 fill-current" aria-hidden /> : <Play className="size-5 translate-x-px fill-current" aria-hidden />}</button>
      <div className="min-w-0 flex-1">
        <p className="flex items-baseline justify-between gap-3 text-sm"><span className="truncate font-semibold">{name} <span className="font-normal text-ink-soft">{note}</span></span><span className="text-ink-soft tabular-nums">{shape && clock(shape.sec)}</span></p>
        <canvas ref={glass} aria-hidden className="mt-1 h-14 w-full cursor-pointer" onClick={(e) => { const a = audio.current!; const r = e.currentTarget.getBoundingClientRect(); a.currentTime = ((e.clientX - r.x) / r.width) * (a.duration || 0); void a.play(); }} />
      </div>
      <a href={take.url} download={take.filename} aria-label={`${t.voice.download} ${name}`} title={t.voice.download} className="grid size-10 shrink-0 place-items-center rounded-full text-ink-soft hover:bg-sunken hover:text-ink"><Download className="size-4" aria-hidden /></a>
      <audio ref={audio} src={take.url} preload="metadata" onPlay={() => { setPlaying(true); onPlay(); }} onPause={() => setPlaying(false)} onEnded={() => setPlaying(false)} onSeeked={draw} />
    </li>
  );
}
