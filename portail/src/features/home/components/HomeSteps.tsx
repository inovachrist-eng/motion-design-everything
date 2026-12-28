import { gsap } from 'gsap';
import { MapPin, Plug, Sparkles } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { moves } from '@hooks/useMotion';
import { t } from '@locales/index';

const signs = [[Plug, 'bg-[#2f6bff]'], [Sparkles, 'bg-[#ff7a45]'], [MapPin, 'bg-[#7a4df0]']] as const;

/** For someone who has just installed the program: what to do, in the order it is done. */
export function HomeSteps() {
  const box = useRef<HTMLOListElement>(null);
  useEffect(() => {
    if (!moves()) return;
    const scope = gsap.context(() => {
      gsap.timeline({ defaults: { ease: 'expo.out' }, delay: 0.25 })
        .from('[data-sign]', { scale: 0, rotation: -40, duration: 0.9, stagger: 0.16, ease: 'back.out(2.2)' })
        .from('[data-words]', { opacity: 0, x: -18, duration: 0.7, stagger: 0.16 }, 0.15);
    }, box);
    return () => scope.revert();
  }, []);
  return (
    <ol ref={box} className="mt-10 grid gap-8 md:grid-cols-3">
      {t.home.steps.map((s, i) => {
        const [Icon, color] = signs[i];
        return (
          <li key={s.title} className="flex items-start gap-4">
            <span data-sign className={`grid size-12 shrink-0 place-items-center rounded-full text-white ${color}`}><Icon className="size-5" aria-hidden /></span>
            <span data-words><span className="block font-title text-lg leading-tight font-semibold">{s.title}</span><span className="mt-1 block text-ink-soft">{s.text}</span></span>
          </li>
        );
      })}
    </ol>
  );
}
