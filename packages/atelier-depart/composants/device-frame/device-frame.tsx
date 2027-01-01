import { useLayoutEffect, useRef } from 'react';
import { arrive, voyage } from '../rhythm/rhythm.ts';

interface Clip { url: string; count: number; fps: number }
const mix = (a: number, b: number, k: number) => a + (b - a) * k;

function Film({ clip, sec }: { clip: Clip; sec: number }) {
  const toile = useRef<HTMLCanvasElement>(null);
  const fin = clip.count / clip.fps - 0.02;
  useLayoutEffect(() => { (window as unknown as { MDE: { play(c: HTMLCanvasElement, v: Clip, s: number): void } }).MDE.play(toile.current!, clip, Math.min(sec, fin)); });
  return <canvas ref={toile} style={{ width: '100%', height: '100%', objectFit: 'cover', objectPosition: '50% 0' }} />;
}

/** Un vrai écran, tenu comme un objet, où l'on s'approche de ce dont on parle. */
export default function DeviceFrame({ t, image, video, debutVideo = 0, appareil = 'ordinateur', regards = [], x = 0.5, y = 0.5, size: taille = 0.74, inclinaison = 1, start: debut = 0, accent = '#ff5a1f', coque = '#15181d' }: {
  t: number; image?: string; video?: Clip; debutVideo?: number; appareil?: 'ordinateur' | 'telephone' | 'nu'; regards?: { a: number; x: number; y: number; zoom?: number; clic?: boolean }[]; x?: number; y?: number; size?: number; inclinaison?: number; start?: number; accent?: string; coque?: string;
}) {
  const [L, H] = [window.innerWidth, window.innerHeight];
  const tel = appareil === 'telephone';
  const ratio = tel ? 9 / 19.2 : 16 / 10;
  const h = tel ? Math.min(H * taille * 1.12, (L * 0.9) / ratio) : Math.min((L * taille) / ratio, H * 0.94);
  const l = h * ratio;
  const bord = appareil === 'nu' ? 0 : l * (tel ? 0.032 : 0.012);
  const rond = appareil === 'nu' ? l * 0.012 : l * (tel ? 0.13 : 0.018);
  let [cx, cy, z] = [0.5, 0.5, 1];
  for (const r of regards) { const k = voyage(t, r.a, 0.85); cx = mix(cx, r.x, k); cy = mix(cy, r.y, k); z = mix(z, r.zoom ?? 1.9, k); }
  const entree = arrive(t, debut, 1);
  if (entree <= 0) return null;
  // De près, l'écran se redresse : on lit, on ne contemple plus.
  const biais = (1 - Math.min(1, (z - 1) / 0.6)) * inclinaison;
  const derive = Math.sin(t * 0.5) * 1.2 * biais;
  return (
    <div style={{ position: 'absolute', inset: 0, perspective: L * 1.25, opacity: Math.min(1, entree * 2) }}>
      <div style={{ position: 'absolute', left: x * L - l / 2, top: y * H - h / 2, width: l, height: h, transformOrigin: `${cx * 100}% ${cy * 100}%`, transform: `translate(${(0.5 - cx) * l * Math.min(1, z - 1)}px, ${(0.5 - cy) * h * Math.min(1, z - 1) + (1 - entree) * H * 0.18}px) scale(${z}) rotateY(${biais * (tel ? -17 : -11) + derive}deg) rotateX(${biais * 6 + (1 - entree) * 26}deg)` }}>
        <div style={{ position: 'absolute', inset: -bord, borderRadius: rond + bord, background: `linear-gradient(155deg, color-mix(in srgb, ${coque} 62%, white), ${coque} 34%, color-mix(in srgb, ${coque} 72%, black))`, boxShadow: `0 ${h * 0.07}px ${h * 0.17}px rgba(0,0,0,.5), 0 ${h * 0.012}px ${h * 0.03}px rgba(0,0,0,.4)` }} />
        <div style={{ position: 'absolute', inset: 0, borderRadius: rond, overflow: 'hidden', background: '#000' }}>
          {video ? <Film clip={video} sec={debutVideo + t} /> : <img src={image} alt="" style={{ width: '100%', height: '100%', objectFit: 'cover', objectPosition: '50% 0' }} />}
          {regards.filter((r) => r.clic).map((r, i) => {
            const c = t - r.a - 0.75;
            if (c < 0 || c > 0.75) return null;
            const k = c / 0.75;
            return <div key={i} style={{ position: 'absolute', left: `${r.x * 100}%`, top: `${r.y * 100}%`, width: l * 0.1, height: l * 0.1, margin: -l * 0.05, borderRadius: '50%', border: `${l * 0.006 * (1 - k)}px solid ${accent}`, background: `radial-gradient(circle, ${accent} 0 ${22 * (1 - k)}%, transparent ${24 * (1 - k)}%)`, transform: `scale(${0.3 + arrive(c, 0, 0.75)})`, opacity: 1 - k * k }} />;
          })}
        </div>
      </div>
    </div>
  );
}
