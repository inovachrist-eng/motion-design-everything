import { Link } from 'react-router-dom';
import { ago } from '@components/format';
import { RenderProgress } from '@components/RenderProgress';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/fr';

/** What is being drawn now, and what failed since its film was last drawn well. */
export function HomeNow() {
  const { queue } = useLive();
  if (!queue) return null;
  const running = queue.renders.filter((r) => r.status === 'running');
  const waiting = queue.renders.filter((r) => r.status === 'queued').length;
  const seen = new Set<string>();
  const failed = queue.renders.filter((r) => r.finished_at && !seen.has(r.film_id) && seen.add(r.film_id) && r.status === 'failed').slice(0, 3);
  return (
    <div className="flex flex-col gap-8">
      <section>
        <h2 className="mb-3">{t.home.now}</h2>
        {running.length === 0 && !waiting && <div className="rounded-panel bg-sunken p-5"><p className="font-semibold">{t.home.idle}</p><p className="mt-1 text-sm text-ink-soft">{t.home.idleHelp}</p></div>}
        <ul className="flex flex-col gap-3">
          {running.map((r) => (
            <li key={r.id}><Link to={`/rendus/${r.id}`} className="block rounded-panel border border-line bg-surface p-4 transition-colors hover:border-line-strong"><p className="mb-3 line-clamp-2 font-semibold">{r.film_title}</p><RenderProgress render={r} /></Link></li>
          ))}
        </ul>
        {(waiting > 0 || queue.paused) && <p className="mt-3 text-sm text-ink-soft">{queue.paused && `${t.home.paused} `}{waiting > 0 && <Link to="/rendus" className="underline decoration-line-strong underline-offset-4 hover:decoration-ink">{t.home.waiting(waiting)}</Link>}</p>}
      </section>
      {failed.length > 0 && (
        <section>
          <h2 className="mb-1">{t.home.failed}</h2>
          <ul className="divide-y divide-line">
            {failed.map((r) => (
              <li key={r.id}><Link to={`/rendus/${r.id}`} className="block py-3 hover:[&_p:first-child]:underline"><p className="truncate font-semibold underline-offset-4">{r.film_title}</p><p className="mt-0.5 line-clamp-2 text-sm text-bad">{r.error?.split('\n').at(-1)}</p><p className="mt-0.5 text-sm text-ink-soft">{ago(r.finished_at ?? r.created_at)}</p></Link></li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}
