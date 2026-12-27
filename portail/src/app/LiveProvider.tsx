import { useCallback, useEffect, useMemo, useState } from 'react';
import { LiveContext } from '@hooks/useLive';
import { api } from '@services/api/client';
import { openLive } from '@services/api/live';
import type { Load } from '@services/api/types/Load';
import type { QueueState } from '@services/api/types/QueueState';
import type { Render } from '@services/api/types/Render';
import { withRender } from './queue-order';

const over = (r: Render) => r.status === 'done' || r.status === 'failed' || r.status === 'cancelled';

export function LiveProvider({ children }: { children: React.ReactNode }) {
  const [open, setOpen] = useState<boolean>();
  const [load, setLoad] = useState<Load>();
  const [queue, setQueue] = useState<QueueState>();
  const [ended, setEnded] = useState(0);
  const readQueue = useCallback(() => {
    api.queue().then(setQueue, () => {});
  }, []);

  useEffect(
    () =>
      openLive(
        (m) => {
          if (m.type === 'metrics') setLoad(m.data);
          else if (m.type === 'queue') setQueue(m.data);
          else {
            setQueue((q) => (q ? withRender(q, m.data) : q));
            if (over(m.data)) setEnded((n) => n + 1);
          }
        },
        (now) => {
          setOpen(now);
          if (now) readQueue();
        },
      ),
    [readQueue],
  );

  const live = useMemo(() => ({ open, load, queue, ended, setQueue }), [open, load, queue, ended]);
  return <LiveContext value={live}>{children}</LiveContext>;
}
