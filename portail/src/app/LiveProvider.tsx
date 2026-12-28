import { useCallback, useEffect, useMemo, useState } from 'react';
import { LiveContext, type Live } from '@hooks/useLive';
import { language, speak, t } from '@locales/index';
import { api } from '@services/api/client';
import { openLive } from '@services/api/live';
import type { Activity } from '@services/api/types/Activity';
import type { Load } from '@services/api/types/Load';
import type { Preferences } from '@services/api/types/Preferences';
import type { QueueState } from '@services/api/types/QueueState';
import type { Render } from '@services/api/types/Render';
import { withRender } from './queue-order';

const KEPT = 120;
/** After these, a project is no longer what the page shows. */
const WRITES = new Set(['project_create', 'project_write']);
const over = (r: Render) => r.status === 'done' || r.status === 'failed' || r.status === 'cancelled';

/** Someone who went to another tab learns that the video is there. */
function announce(r: Render) {
  if (!document.hidden || r.status === 'cancelled' || localStorage.getItem('mde-notify') !== '1' || typeof Notification === 'undefined' || Notification.permission !== 'granted') return;
  const said = new Notification(r.status === 'done' ? t.ready(r.film_title) : t.readyFailed(r.film_title), { icon: '/favicon.svg', tag: r.id });
  said.onclick = () => { window.focus(); location.assign(`/creations/${r.film_id}`); };
}

export function LiveProvider({ children }: { children: React.ReactNode }) {
  const [open, setOpen] = useState<boolean>();
  const [load, setLoad] = useState<Load>();
  const [queue, setQueue] = useState<QueueState>();
  const [activity, setActivity] = useState<Activity[]>([]);
  const [preferences, setPreferences] = useState<Preferences>();
  const [ended, setEnded] = useState(0);
  const [remarked, setRemarked] = useState(0);
  const catchUp = useCallback(() => {
    api.queue().then(setQueue, () => {});
    api.activity().then(setActivity, () => {});
    api.preferences().then((p) => { setPreferences(p); speak(p.language); }, () => {});
  }, []);

  useEffect(
    () =>
      openLive(
        (m) => {
          if (m.type === 'metrics') setLoad(m.data);
          else if (m.type === 'queue') setQueue(m.data);
          else if (m.type === 'activity') {
            setActivity((all) => [m.data, ...all.filter((a) => a.id !== m.data.id)].slice(0, KEPT));
            if (WRITES.has(m.data.tool)) setEnded((n) => n + 1);
          } else if (m.type === 'remarks') setRemarked((n) => n + 1);
          else if (m.type === 'preferences') setPreferences(m.data);
          else {
            setQueue((q) => (q ? withRender(q, m.data) : q));
            if (over(m.data)) { setEnded((n) => n + 1); announce(m.data); }
          }
        },
        (now) => {
          setOpen(now);
          if (now) catchUp();
        },
      ),
    [catchUp],
  );

  const prefer = useCallback<Live['prefer']>(async (ask) => {
    const now = await api.setPreferences(ask);
    setPreferences(now);
    if (now.language !== language) speak(now.language);
  }, []);
  const live = useMemo(() => ({ open, load, queue, activity, preferences, ended, remarked, setQueue, prefer }), [open, load, queue, activity, preferences, ended, remarked, prefer]);
  return <LiveContext value={live}>{children}</LiveContext>;
}
