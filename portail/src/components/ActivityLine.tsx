import { Sparkles } from 'lucide-react';
import { t } from '@locales/index';
import type { Activity } from '@services/api/types/Activity';

/** One step of the AI, in words a person uses. */
export function ActivityLine({ activity: a }: { activity: Activity }) {
  return (
    <>
      <Sparkles className={`mt-0.5 size-4 shrink-0 ${a.ok ? 'text-live' : 'text-bad'}`} aria-hidden />
      <span className="min-w-0"><span className="font-semibold">{t.acts[a.tool] ?? a.tool.replaceAll('_', ' ')}</span>{a.words && <span className="line-clamp-2 break-words text-ink-soft">{a.words}</span>}</span>
    </>
  );
}
