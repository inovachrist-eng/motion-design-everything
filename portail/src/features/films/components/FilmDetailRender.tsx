import { Clapperboard } from 'lucide-react';
import { useCallback, useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { Button } from '@components/Button';
import { field, label } from '@components/field';
import { ago } from '@components/format';
import { ErrorNotice } from '@components/Notice';
import { RenderProgress } from '@components/RenderProgress';
import { StatusMark } from '@components/StatusMark';
import { useAction } from '@hooks/useAction';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/fr';
import { api } from '@services/api/client';
import type { Film } from '@services/api/types/Film';
import type { Render } from '@services/api/types/Render';

export function FilmDetailRender({ film, renders }: { film: Film; renders: Render[] }) {
  const go = useNavigate();
  const { queue } = useLive();
  const [profile, setProfile] = useState('preview');
  const { run, busy, error } = useAction(useCallback(async () => {
    const r = await api.startRender(film.id, { profile, priority: null });
    await go(`/rendus/${r.id}`);
  }, [film.id, profile, go]));
  const live = queue?.renders.find((r) => r.film_id === film.id && r.status === 'running');
  const past = renders.filter((r) => r.status !== 'running').slice(0, 5);
  return (
    <section>
      {film.can_render ? (
        <form onSubmit={(e) => { e.preventDefault(); void run(); }} className="flex flex-col gap-3">
          <div><label htmlFor="qualite" className={label}>{t.film.profile}</label><select id="qualite" value={profile} onChange={(e) => setProfile(e.target.value)} className={field}>{Object.entries(t.profiles).map(([k, name]) => <option key={k} value={k}>{name}</option>)}</select></div>
          <Button kind="main" type="submit" disabled={busy}><Clapperboard className="size-4" aria-hidden />{t.film.render}</Button>
          <ErrorNotice error={error} />
        </form>
      ) : film.videos.length > 0 && <p className="text-sm text-ink-soft">{t.film.noProject}</p>}
      {live && <Link to={`/rendus/${live.id}`} className="mt-5 block"><RenderProgress render={live} /></Link>}
      {past.length > 0 && (
        <div className="mt-7"><h2 className="mb-1">{t.film.renders}</h2><ul className="divide-y divide-line">{past.map((r) => <li key={r.id}><Link to={`/rendus/${r.id}`} className="flex items-center justify-between gap-3 py-2.5 text-sm hover:text-ink"><StatusMark status={r.status} /><span className="text-ink-soft">{ago(r.created_at)}</span></Link></li>)}</ul></div>
      )}
    </section>
  );
}
