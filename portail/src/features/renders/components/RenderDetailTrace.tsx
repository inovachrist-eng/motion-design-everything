import { clock, secondsBetween } from '@components/format';
import { t } from '@locales/fr';
import type { RenderEvent } from '@services/api/types/RenderEvent';

/** Each step with the time it took, on a line that grows while the film is drawn. */
export function RenderDetailTrace({ events, active }: { events: RenderEvent[]; active: boolean }) {
  return (
    <section>
      <h2 className="mb-4">{t.renders.trace}</h2>
      <ol>
        {events.map((e, i) => {
          const last = i === events.length - 1;
          const next = events[i + 1]?.at;
          const dot = last && active ? 'bg-live breathe' : e.step === 'echec' ? 'bg-bad' : 'bg-ink';
          return (
            <li key={`${e.at}-${e.step}`} className="grid grid-cols-[12px_minmax(0,1fr)_auto] gap-x-4">
              <span className="flex flex-col items-center" aria-hidden><span className={`mt-1.5 size-2.5 shrink-0 rounded-full ${dot}`} />{!last && <span className="mt-1.5 w-px flex-1 bg-line-strong" />}</span>
              <div className={last ? '' : 'pb-6'}><p className="font-semibold">{t.renders.steps[e.step] ?? e.step}</p><p className="text-sm text-ink-soft tabular-nums">{new Date(e.at).toLocaleTimeString('fr-FR')}</p></div>
              <span className="text-sm text-ink-soft tabular-nums">{next && clock(secondsBetween(e.at, next))}</span>
            </li>
          );
        })}
      </ol>
    </section>
  );
}
