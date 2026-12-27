import { Clapperboard, Folder, House, LayoutTemplate, Mic, Moon, PanelLeft, Plug, Settings, Sun, Waypoints } from 'lucide-react';
import { NavLink } from 'react-router-dom';
import { useLive } from '@hooks/useLive';
import { useTheme } from '@hooks/useTheme';
import { t } from '@locales/fr';
import { NavigationMachine } from './NavigationMachine';

const groups = [
  [['/', House, t.nav.home], ['/films', Folder, t.nav.films], ['/rendus', Clapperboard, t.nav.renders]],
  [['/atelier', Waypoints, t.nav.atelier], ['/voix', Mic, t.nav.voice], ['/bibliotheque', LayoutTemplate, t.nav.library]],
  [['/connexion', Plug, t.nav.connection], ['/reglages', Settings, t.nav.settings]],
] as const;
const row = 'flex h-10 w-full items-center gap-3 rounded-control px-3 text-sm font-medium whitespace-nowrap transition-colors duration-150';

export function NavigationMenu({ folded, onFold }: { folded: boolean; onFold?: () => void }) {
  const { queue } = useLive();
  const [theme, toggleTheme] = useTheme();
  const busy = queue?.renders.filter((r) => r.status === 'running' || r.status === 'queued').length ?? 0;
  const word = (s: string) => <span className={`transition-opacity duration-200 ${folded ? 'sr-only' : ''}`}>{s}</span>;
  return (
    <div className="flex h-full flex-col overflow-hidden p-3">
      <NavLink to="/" className="mb-6 flex h-10 items-center gap-3 px-1.5" aria-label={t.app}>
        <img src="/favicon.svg" alt="" className="size-8 shrink-0 dark:rounded-[7px] dark:ring-1 dark:ring-white/20" />
        {!folded && <span className="font-title text-[1.0625rem] font-semibold tracking-tight whitespace-nowrap">{t.app}</span>}
      </NavLink>
      <nav className="flex flex-col gap-5">
        {groups.map((links, i) => (
          <ul key={i} className="flex flex-col gap-0.5">
            {links.map(([to, Icon, name]) => (
              <li key={to}>
                <NavLink to={to} end={to === '/'} title={folded ? name : undefined} className={({ isActive }) => `${row} ${isActive ? 'bg-sunken text-ink' : 'text-ink-soft hover:bg-sunken/60 hover:text-ink'}`}>
                  <span className="relative shrink-0">
                    <Icon className="size-[18px]" aria-hidden />
                    {folded && to === '/rendus' && busy > 0 && <span className="absolute -top-1 -right-1 size-2 rounded-full bg-live" />}
                  </span>
                  {word(name)}
                  {!folded && to === '/rendus' && busy > 0 && <span className="ml-auto rounded-full bg-live px-2 text-xs leading-5 font-semibold text-page tabular-nums">{busy}</span>}
                </NavLink>
              </li>
            ))}
          </ul>
        ))}
      </nav>
      <div className="mt-auto flex flex-col gap-0.5">
        {!folded && <NavigationMachine />}
        <button type="button" onClick={toggleTheme} title={folded ? (theme === 'dark' ? t.nav.light : t.nav.dark) : undefined} className={`${row} text-ink-soft hover:bg-sunken/60 hover:text-ink`}>
          {theme === 'dark' ? <Sun className="size-[18px] shrink-0" aria-hidden /> : <Moon className="size-[18px] shrink-0" aria-hidden />}
          {word(theme === 'dark' ? t.nav.light : t.nav.dark)}
        </button>
        {onFold && (
          <button type="button" onClick={onFold} aria-expanded={!folded} title={folded ? t.nav.unfold : undefined} className={`${row} text-ink-soft hover:bg-sunken/60 hover:text-ink`}>
            <PanelLeft className="size-[18px] shrink-0" aria-hidden />
            {word(folded ? t.nav.unfold : t.nav.fold)}
          </button>
        )}
      </div>
    </div>
  );
}
