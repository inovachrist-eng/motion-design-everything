import { useRef } from 'react';
import gsap from 'gsap';
import { useGSAP } from '@gsap/react';

gsap.registerPlugin(useGSAP);

export function GsapHero({ title, subtitle }: { title: string; subtitle: string }) {
  const containerRef = useRef<HTMLDivElement | null>(null);

  useGSAP(
    () => {
      gsap.from('.gsap-reveal', {
        y: 22,
        opacity: 0,
        duration: 0.65,
        stagger: 0.1,
        ease: 'power3.out',
      });
    },
    { scope: containerRef },
  );

  return (
    <div ref={containerRef} className="space-y-4">
      <h1 className="gsap-reveal text-3xl font-bold tracking-tight text-white sm:text-5xl">
        {title}
      </h1>
      <p className="gsap-reveal max-w-2xl text-sm leading-relaxed text-[#9CA3AF] sm:text-base">
        {subtitle}
      </p>
    </div>
  );
}
