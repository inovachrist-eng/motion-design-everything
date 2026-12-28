import { gsap } from 'gsap';
import { Pause, Play } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { moves } from '@hooks/useMotion';
import { t } from '@locales/index';
import { shade, worlds } from '../data/worlds';

const DEPTH = 1300;
const LASTS = 6.4;

/**
 * A sentence is typed, gathers into a point of light, and that point becomes a world. Then the next one.
 * Only `transform` and `opacity` move: the graphics card does it all, the page is never laid out again.
 */
export function HomeHero({ tall, children }: { tall: boolean; children: React.ReactNode }) {
  const box = useRef<HTMLElement>(null);
  const line = useRef<gsap.core.Timeline>(undefined);
  const [playing, setPlaying] = useState(moves);

  useEffect(() => {
    const root = box.current!;
    const scope = gsap.context(() => {
      const one = gsap.utils.selector(root);
      const camera = one('[data-camera]')[0];
      const disc = one('[data-disc]')[0];
      const phrase = one('[data-phrase]')[0];
      const phase = one('[data-phase]')[0];
      const satellite = one('[data-satellite]')[0];
      const stage = one('[data-stage]')[0] as HTMLElement;
      // The drawing covers its frame like a photograph: same rule here for the circle.
      const cover = () => { const [w, h] = [stage.clientWidth, stage.clientHeight]; const k = Math.max(w / 1600, h / 900); return { k, x: (w - 1600 * k) / 2, y: (h - 900 * k) / 2 }; };
      const place = (i: number) => { const c = cover(); const d = worlds[i].disc; return { x: c.x + d.x * c.k, y: c.y + d.y * c.k, scale: (d.r * c.k) / 100 }; };

      gsap.set(one('[data-world]'), { autoAlpha: 0 });
      gsap.set(disc, { xPercent: -50, yPercent: -50, x: () => place(0).x, y: () => place(0).y, scale: 0 });
      const tl = gsap.timeline({ repeat: -1, defaults: { ease: 'power3.out' } });

      worlds.forEach((w, i) => {
        const world = one(`[data-world="${w.id}"]`);
        const planes = one(`[data-world="${w.id}"] [data-plane]`);
        const [back, ...front] = planes;
        const words = t.home.prompts[i].split(' ');
        const start = tl.duration();
        tl.addLabel(w.id, start);
        // The sentence.
        tl.call(() => { phrase.replaceChildren(...words.flatMap((word) => { const s = document.createElement('span'); s.textContent = word; s.style.display = 'inline-block'; s.style.opacity = '0'; return [s, document.createTextNode(' ')]; })); }, undefined, start);
        words.forEach((_, n) => tl.call(() => { const s = phrase.children[n]; if (s) gsap.fromTo(s, { opacity: 0, y: 14 }, { opacity: 1, y: 0, duration: 0.35 }); }, undefined, start + 0.15 + n * 0.13));
        const sent = start + 0.95 + words.length * 0.13;
        // It gathers into the circle.
        tl.call(() => {
          const c = disc.getBoundingClientRect();
          for (const [n, s] of [...phrase.children].entries()) { const r = s.getBoundingClientRect(); gsap.to(s, { x: c.x + c.width / 2 - r.x - r.width / 2, y: c.y + c.height / 2 - r.y - r.height / 2, scale: 0.1, opacity: 0, duration: 0.62, delay: n * 0.035, ease: 'power3.in' }); }
        }, undefined, sent);
        const born = sent + 0.62;
        if (i === 0) tl.fromTo(disc, { scale: 0 }, { scale: 0.16, duration: 0.3, ease: 'back.out(3)' }, sent + 0.2);
        else tl.to(disc, { scale: '*=0.86', duration: 0.2, yoyo: true, repeat: 1, ease: 'sine.inOut' }, sent + 0.1);
        tl.to(disc, { x: () => place(i).x, y: () => place(i).y, scale: () => place(i).scale, duration: 1.5, ease: 'expo.inOut' }, born - 0.1);
        tl.to(one('[data-look]'), { opacity: (n: number) => (n === i ? 1 : 0), duration: 0.9, ease: 'none' }, born + 0.1);
        // The world unfolds, the far first.
        tl.set(world, { autoAlpha: 1 }, born);
        tl.fromTo(back, { opacity: 0 }, { opacity: 1, duration: 1.1, ease: 'none' }, born);
        tl.fromTo(front, { opacity: 0, y: (n: number) => 120 + n * 46 }, { opacity: 1, y: 0, duration: 1.35, stagger: 0.11, ease: 'expo.out' }, born + 0.3);
        tl.fromTo(camera, { rotationY: i % 2 ? 7 : -7, rotationX: i === 1 ? 4 : 1.5, z: -210 }, { rotationY: i % 2 ? -6 : 6, rotationX: i === 1 ? -2 : 0, z: 70, duration: LASTS, ease: 'sine.inOut' }, born);
        // What lives in it.
        if (w.id === 'mer') {
          tl.fromTo(one('[data-boat]'), { x: -170, rotation: -2.4, svgOrigin: '806 690' }, { x: 120, duration: LASTS, ease: 'none' }, born);
          tl.to(one('[data-boat]'), { rotation: 2.4, duration: 1.3, repeat: 4, yoyo: true, ease: 'sine.inOut' }, born);
          tl.fromTo(one('[data-glint]'), { scaleX: 0.55, transformOrigin: '50% 50%' }, { scaleX: 1.35, duration: 0.7, repeat: 8, yoyo: true, stagger: { each: 0.09, from: 'random' }, ease: 'sine.inOut' }, born + 0.6);
          tl.fromTo(one('[data-bird]'), { x: '-=120' }, { x: '+=420', y: '-=90', duration: LASTS, ease: 'none' }, born);
          tl.fromTo(one('[data-world="mer"] [data-stars]'), { opacity: 1 }, { opacity: 0, duration: 3.6, ease: 'none' }, born + 0.4);
        }
        if (w.id === 'gourde') {
          tl.fromTo(one('[data-bottle]'), { y: -760 }, { y: 0, duration: 1.15, ease: 'bounce.out' }, born + 0.45);
          tl.fromTo(one('[data-print]'), { x: 0 }, { x: 380, duration: LASTS, ease: 'none' }, born);
          tl.fromTo(one('[data-shine]'), { x: 0 }, { x: 120, duration: LASTS / 2, repeat: 1, yoyo: true, ease: 'sine.inOut' }, born);
          tl.to(one('[data-float]'), { y: '-=34', rotation: '+=16', duration: 1.9, repeat: 2, yoyo: true, stagger: { each: 0.17, from: 'random' }, ease: 'sine.inOut' }, born + 0.4);
        }
        if (w.id === 'lune') {
          const month = { a: 0.35 };
          tl.fromTo(month, { a: 0.35 }, { a: Math.PI * 2 + 0.1, duration: LASTS, ease: 'none', onUpdate: () => {
            phase.setAttribute('d', shade(month.a, 101));
            satellite.setAttribute('transform', `translate(${700 + Math.cos(month.a) * 330} ${640 + Math.sin(month.a) * 92}) scale(${1 + Math.sin(month.a) * 0.28})`);
            satellite.setAttribute('opacity', Math.sin(month.a) < -0.2 && Math.abs(Math.cos(month.a)) < 0.42 ? '0' : '1');
          } }, born);
          tl.fromTo(one('[data-lands]'), { x: 0 }, { x: -430, duration: LASTS, ease: 'none' }, born);
          tl.fromTo(phase, { opacity: 0 }, { opacity: 0.93, duration: 0.8 }, born + 0.7);
          tl.to(phase, { opacity: 0, duration: 0.5 }, born + LASTS - 0.7);
        }
        // It leaves, the near first; the circle stays for the next one.
        const end = born + LASTS;
        tl.to([...front].reverse(), { opacity: 0, y: i === 1 ? -160 : 130, duration: 0.6, stagger: 0.05, ease: 'power2.in' }, end - 0.75);
        tl.to(back, { opacity: 0, duration: 0.6, ease: 'none' }, end - 0.35);
        tl.to(disc, { scale: () => place(i).scale * [0.5, 0.3, 0][i], duration: 0.7, ease: 'power2.inOut' }, end - 0.45);
        tl.set(world, { autoAlpha: 0 }, end + 0.3);
      });
      line.current = tl;
      // At rest, a finished picture rather than an empty stage.
      if (!moves()) { tl.pause(tl.labels.mer + 5.4); setPlaying(false); }

      // The scene leans toward the pointer, a little.
      const lean = one('[data-lean]')[0];
      const [x, y] = [gsap.quickTo(lean, 'rotationY', { duration: 0.9, ease: 'power3' }), gsap.quickTo(lean, 'rotationX', { duration: 0.9, ease: 'power3' })];
      const look = (e: PointerEvent) => { if (!moves()) return; const r = root.getBoundingClientRect(); x(((e.clientX - r.x) / r.width - 0.5) * 6); y(((e.clientY - r.y) / r.height - 0.5) * -4); };
      root.addEventListener('pointermove', look);
      const watch = new ResizeObserver(() => { const now = tl.time(); tl.invalidate().time(0, true).time(now, true); });
      watch.observe(stage);
      return () => { root.removeEventListener('pointermove', look); watch.disconnect(); };
    }, root);
    return () => scope.revert();
  }, []);

  // Out of sight, it costs nothing.
  useEffect(() => {
    const seen = new IntersectionObserver(([e]) => { if (e.isIntersecting && playing) line.current?.play(); else line.current?.pause(); });
    seen.observe(box.current!);
    return () => seen.disconnect();
  }, [playing]);

  return (
    <section ref={box} className={`relative isolate overflow-hidden rounded-[22px] bg-[#07080f] text-white ${tall ? 'h-[clamp(30rem,72dvh,44rem)]' : 'h-[clamp(25rem,54dvh,34rem)]'}`}>
      <div data-stage className="absolute inset-0 -z-10" style={{ perspective: DEPTH }} aria-hidden>
        <div data-lean className="absolute inset-0 [transform-style:preserve-3d]">
          <div data-camera className="absolute inset-0 [transform-style:preserve-3d]">
            {worlds.map((w) => (
              <div key={w.id} data-world={w.id} className="invisible absolute inset-0 [transform-style:preserve-3d]">
                {w.planes.map((p) => (
                  <div key={p.id} className="absolute -inset-[7%] [transform-style:preserve-3d]" style={{ transform: `translateZ(${p.z}px) scale(${1 - p.z / DEPTH})` }}>
                    <div data-plane className="size-full will-change-transform" style={{ filter: p.blur ? `blur(${p.blur}px)` : undefined }}>
                      <svg viewBox="0 0 1600 900" preserveAspectRatio="xMidYMid slice" className="size-full overflow-visible">{p.art}</svg>
                    </div>
                  </div>
                ))}
              </div>
            ))}
          </div>
        </div>
      </div>
      <div className="absolute inset-0 -z-10 overflow-hidden" aria-hidden>
        <div data-disc className="absolute top-0 left-0 size-[200px] will-change-transform">
          <span data-look className="absolute inset-0 rounded-full bg-[radial-gradient(circle,#fffbe9,#ffdf9e_62%,#ffc06d)] shadow-[0_0_90px_34px_rgb(255_190_110/55%)]" />
          <span data-look className="absolute inset-0 rounded-full bg-[radial-gradient(circle_at_40%_30%,#ffe9c9,#ffc58a_60%,#ffab70)] opacity-0" />
          <span data-look className="absolute inset-0 rounded-full bg-[radial-gradient(circle_at_62%_36%,#fbf8f0,#d6d1c6_64%,#a7a297)] opacity-0 shadow-[0_0_60px_10px_rgb(190_205_255/28%)]"><svg viewBox="-100 -100 200 200" className="absolute inset-0 size-full overflow-visible"><g fill="#8d887d" opacity=".5"><circle cx="-34" cy="-30" r="19" /><circle cx="20" cy="-46" r="11" /><circle cx="36" cy="14" r="23" /><circle cx="-22" cy="38" r="14" /><circle cx="-58" cy="12" r="8" /><circle cx="8" cy="66" r="9" /></g><path data-phase fill="#0b0e24" opacity="0" /></svg></span>
        </div>
      </div>
      <div className="pointer-events-none absolute inset-0 -z-10 bg-[linear-gradient(90deg,rgb(5_6_14/82%),rgb(5_6_14/38%)_42%,transparent_66%)]" aria-hidden />
      <div className="flex h-full max-w-[36rem] flex-col justify-end p-6 sm:p-10">
        <p data-phrase aria-hidden className="mb-auto min-h-[2lh] max-w-[24rem] font-title text-lg leading-snug font-medium text-white/90 sm:text-xl" />
        {children}
      </div>
      <button type="button" aria-label={playing ? t.home.pause : t.home.play} onClick={() => setPlaying(!playing)} className="absolute right-4 bottom-4 grid size-10 place-items-center rounded-full bg-black/45 text-white transition-colors hover:bg-black/70">{playing ? <Pause className="size-4 fill-current" aria-hidden /> : <Play className="size-4 translate-x-px fill-current" aria-hidden />}</button>
    </section>
  );
}
