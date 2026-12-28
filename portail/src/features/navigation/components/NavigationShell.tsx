import { Menu, X } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { Outlet, useLocation } from 'react-router-dom';
import { Button } from '@components/Button';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/index';
import { NavigationMenu } from './NavigationMenu';

/** The frame of every page: a menu that folds, or a drawer on a phone. */
export function NavigationShell() {
  const { open } = useLive();
  const { pathname } = useLocation();
  const [folded, setFolded] = useState(() => localStorage.getItem('mde-menu') === 'folded');
  const drawer = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    drawer.current?.close();
    window.scrollTo(0, 0);
  }, [pathname]);
  const fold = () => {
    localStorage.setItem('mde-menu', folded ? 'open' : 'folded');
    setFolded(!folded);
  };

  return (
    <div className="flex min-h-dvh">
      <a href="#contenu" className="fixed top-2 left-2 z-50 -translate-y-20 rounded-control bg-primary px-4 py-2 text-sm font-semibold text-on-primary focus:translate-y-0">{t.nav.skip}</a>
      <aside className={`sticky top-0 hidden h-dvh shrink-0 border-r border-line bg-surface transition-[width] duration-300 ease-out md:block ${folded ? 'w-[68px]' : 'w-60'}`}>
        <NavigationMenu folded={folded} onFold={fold} />
      </aside>
      <dialog ref={drawer} aria-label={t.app} onClick={(e) => e.target === drawer.current && drawer.current.close()} className="m-0 h-dvh max-h-none w-72 max-w-[85vw] border-r border-line bg-surface text-ink backdrop:bg-black/50 md:hidden">
        <NavigationMenu folded={false} />
        <Button kind="quiet" className="absolute top-3 right-3" aria-label={t.nav.close} onClick={() => drawer.current?.close()}><X className="size-5" /></Button>
      </dialog>
      <div className="min-w-0 flex-1">
        <div className="flex h-14 items-center gap-2 border-b border-line bg-surface px-3 md:hidden">
          <Button kind="quiet" aria-label={t.nav.open} onClick={() => drawer.current?.showModal()}><Menu className="size-5" /></Button>
          <span className="font-title text-lg font-semibold">{t.app}</span>
        </div>
        {open === false && <p role="status" className="bg-bad-soft px-5 py-3 text-sm font-medium text-bad">{t.offline}</p>}
        <main id="contenu" tabIndex={-1} className="mx-auto max-w-[1360px] px-4 py-7 outline-none has-data-full:max-w-none has-data-full:p-0 sm:px-8 lg:px-10 lg:py-9"><Outlet /></main>
      </div>
    </div>
  );
}
