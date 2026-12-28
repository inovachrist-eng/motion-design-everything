import { useEffect } from 'react';
import { t } from '@locales/index';

export function PageHead({ title, children, aside }: { title: string; children?: React.ReactNode; aside?: React.ReactNode }) {
  useEffect(() => {
    document.title = `${title} · ${t.app}`;
  }, [title]);
  return (
    <header className="mb-7 flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
      <div className="min-w-0">
        <h1 className="break-words">{title}</h1>
        {children && <div className="mt-1.5 max-w-[68ch] text-ink-soft">{children}</div>}
      </div>
      {aside && <div className="flex flex-wrap items-center gap-2">{aside}</div>}
    </header>
  );
}
