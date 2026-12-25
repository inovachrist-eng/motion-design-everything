import { Link } from 'react-router-dom';
import { motion } from 'motion/react';
import { ArrowRight, Bot, Clapperboard, Mic } from 'lucide-react';
import { GsapHero } from '../components/GsapHero';
import { ThreeStage } from '../components/ThreeStage';

const DOORS = [
  {
    to: '/studio',
    title: 'Atelier Vidéo & Rendus',
    desc: 'Créez vos projets, scènes 9:16 TikTok ou 16:9 et générez des MP4 immuables.',
    icon: Clapperboard,
    accent: 'text-[#3B82F6]',
  },
  {
    to: '/voice',
    title: 'Synthèse Vocale Multilingue',
    desc: 'Basculer entre voix locale gratuite (offline) et API externe (OpenAI / ElevenLabs).',
    icon: Mic,
    accent: 'text-[#10B981]',
  },
  {
    to: '/agents',
    title: 'Agents IA & Serveur MCP',
    desc: '19 outils MCP compacts + 12 Skills progressifs pour piloter Motion Studio par IA.',
    icon: Bot,
    accent: 'text-[#3B82F6]',
  },
];

export function HomePage() {
  return (
    <div className="space-y-12">
      <section className="grid grid-cols-1 items-center gap-10 lg:grid-cols-2">
        <div className="space-y-6">
          <GsapHero
            title="Le studio de motion design piloté par Rust & l’IA."
            subtitle="Assemblez Three.js, GSAP, Motion, Lottie et la synthèse vocale multilingue dans un environnement local rapide, lisible et contrôlable."
          />
          <div className="flex flex-wrap gap-3">
            <Link
              to="/studio"
              className="inline-flex h-10 items-center gap-2 rounded-[6px] bg-[#3B82F6] px-4 text-sm font-medium text-white hover:bg-[#2563EB]"
            >
              Ouvrir l&apos;Atelier
              <ArrowRight className="h-4 w-4" aria-hidden="true" />
            </Link>
            <Link
              to="/voice"
              className="inline-flex h-10 items-center gap-2 rounded-[6px] border border-white/16 bg-[#0E1016] px-4 text-sm font-medium text-[#F3F4F6] hover:bg-[#151821]"
            >
              Tester la Voix IA
            </Link>
          </div>
        </div>

        <ThreeStage />
      </section>

      <section className="grid grid-cols-1 gap-5 md:grid-cols-3">
        {DOORS.map((door) => {
          const Icon = door.icon;
          return (
            <motion.div
              key={door.to}
              whileHover={{ y: -3 }}
              transition={{ duration: 0.16 }}
              className="rounded-[12px] border border-white/8 bg-[#0E1016] p-5"
            >
              <Icon className={`h-5 w-5 ${door.accent}`} aria-hidden="true" />
              <h2 className="mt-4 text-base font-semibold text-white">{door.title}</h2>
              <p className="mt-2 text-xs leading-relaxed text-[#9CA3AF]">{door.desc}</p>
              <Link
                to={door.to}
                className="mt-4 inline-flex items-center gap-1.5 text-xs font-medium text-[#3B82F6] hover:underline"
              >
                Accéder
                <ArrowRight className="h-3.5 w-3.5" aria-hidden="true" />
              </Link>
            </motion.div>
          );
        })}
      </section>
    </div>
  );
}
