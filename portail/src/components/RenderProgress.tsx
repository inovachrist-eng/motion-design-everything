import { t } from '@locales/fr';
import type { Render } from '@services/api/types/Render';

/** Where a render stands. The width moves by `scale`: nothing is laid out again while the computer draws. */
export function RenderProgress({ render }: { render: Render }) {
  const live = render.status === 'running';
  return (
    <div>
      <div className="mb-1.5 flex items-baseline justify-between gap-3 text-sm">
        <span className="text-ink-soft">{live ? t.renders.steps[render.step] : t.renders.status[render.status]}</span>
        <span className="font-semibold tabular-nums">{render.progress} %</span>
      </div>
      <div role="progressbar" aria-valuenow={render.progress} aria-valuemin={0} aria-valuemax={100} aria-label={render.film_title} className="h-1.5 overflow-hidden rounded-full bg-sunken">
        <div className={`size-full origin-left rounded-full transition-[scale] duration-700 ease-out ${live ? 'bg-live' : 'bg-ink-soft'}`} style={{ scale: `${render.progress / 100} 1` }} />
      </div>
    </div>
  );
}
