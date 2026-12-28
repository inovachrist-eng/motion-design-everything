import { ActivityLine } from '@components/ActivityLine';
import { ago } from '@components/format';
import { t } from '@locales/index';
import type { Activity } from '@services/api/types/Activity';

/** What the AI looked for, newest first. Press one to see its path light up again. */
export function AtelierThoughts({ thoughts, current, onReplay }: { thoughts: Activity[]; current?: number; onReplay: (a: Activity) => void }) {
  return (
    <section aria-label={t.atelier.thoughts}>
      <h2 className="mb-3">{t.atelier.thoughts}</h2>
      {!thoughts.length && <p className="text-sm text-ink-soft">{t.atelier.thoughtsNone}</p>}
      <ol className="flex flex-col gap-1">
        {thoughts.map((a) => (
          <li key={a.id}><button type="button" title={t.atelier.replay} aria-pressed={current === a.id} onClick={() => onReplay(a)} className={`atelier-arrive flex w-full items-start gap-3 rounded-control px-2.5 py-2 text-left text-sm transition-colors ${current === a.id ? 'bg-sunken' : 'hover:bg-sunken/70'}`}><ActivityLine activity={a} /><span className="ml-auto shrink-0 text-right text-xs leading-5 text-ink-soft tabular-nums">{ago(a.ms)}<br />{t.atelier.reached(a.items.length)}</span></button></li>
        ))}
      </ol>
    </section>
  );
}
