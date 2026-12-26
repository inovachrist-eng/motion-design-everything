import { useEffect, useState } from 'react';
import { NavLink, Outlet } from 'react-router-dom';
import { BookOpen, Bot, Clapperboard, Home, Mic } from 'lucide-react';
import { LottiePulse } from './LottiePulse';
import { api, type LiveMetricsSnapshot } from '../lib/api';

const LINKS = [
  { to: '/', label: 'Accueil', icon: Home, end: true },
  { to: '/studio', label: 'Atelier Vidéo', icon: Clapperboard, end: false },
  { to: '/docs', label: 'Motion Docs', icon: BookOpen, end: false },
  { to: '/voice', label: 'Voix IA', icon: Mic, end: false },
  { to: '/agents', label: 'Agents MCP', icon: Bot, end: false },
];

export function Layout() {
  const [metrics, setMetrics] = useState<LiveMetricsSnapshot | null>(null);

  useEffect(() => {
    let active = true;
    const poll = () => {
      api
        .metricsLive()
        .then((m) => {
          if (active) setMetrics(m);
        })
        .catch(() => {});
    };
    poll();
    const id = window.setInterval(poll, 4000);
    return () => {
      active = false;
      window.clearInterval(id);
    };
  }, []);

  return (
    <div className="min-h-screen bg-[#06070A] text-[#F3F4F6]">
      <header className="sticky top-0 z-30 border-b border-white/8 bg-[#06070A]/85 backdrop-blur-md">
        <div className="mx-auto flex h-16 max-w-6xl items-center justify-between px-6">
          <NavLink to="/" className="flex items-center gap-2.5">
            <LottiePulse size={26} />
            <span className="text-sm font-semibold tracking-tight text-white">Motion Studio</span>
          </NavLink>

          <nav className="flex items-center gap-1" aria-label="Navigation principale">
            {LINKS.map((item) => {
              const Icon = item.icon;
              return (
                <NavLink
                  key={item.to}
                  to={item.to}
                  end={item.end}
                  className={({ isActive }) =>
                    `flex h-9 items-center gap-2 rounded-[6px] px-3 text-xs font-medium transition-colors ${
                      isActive
                        ? 'border border-[#3B82F6]/40 bg-[#3B82F6]/15 text-white'
                        : 'border border-transparent text-[#9CA3AF] hover:bg-white/5 hover:text-white'
                    }`
                  }
                >
                  <Icon className="h-3.5 w-3.5" aria-hidden="true" />
                  <span>{item.label}</span>
                </NavLink>
              );
            })}
          </nav>

          <div className="hidden items-center gap-2 rounded-full border border-white/10 bg-[#0E1016] px-3 py-1 font-mono text-[11px] text-[#9CA3AF] tabular-nums sm:flex">
            <span className="h-2 w-2 rounded-full bg-[#10B981]" />
            <span>{metrics ? `Rust ${metrics.process_ram_mb} Mo` : '127.0.0.1:4789'}</span>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-6xl px-6 py-10">
        <Outlet />
      </main>
    </div>
  );
}
