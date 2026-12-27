import { useCallback } from 'react';
import { Button } from '@components/Button';
import { field, label } from '@components/field';
import { Bone, ErrorNotice } from '@components/Notice';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { useLive } from '@hooks/useLive';
import { t } from '@locales/fr';
import { api } from '@services/api/client';

const readSystem = () => api.system();

export function SettingsMachine() {
  const { queue, setQueue } = useLive();
  const { data, error, reload } = useAsync(readSystem);
  const change = useAction(useCallback(async (n: number) => setQueue(await api.setQueue({ paused: null, max_renders: n })), [setQueue]));
  const fetchBrowser = useAction(useCallback(async () => { await api.fetchBrowser(); reload(); }, [reload]));
  return (
    <>
      {queue && (
        <section>
          <label htmlFor="ensemble" className={`${label} !text-[1.0625rem]`}>{t.settings.queue}</label>
          <select id="ensemble" disabled={change.busy} value={queue.max_renders === queue.advised_renders ? 0 : queue.max_renders} onChange={(e) => void change.run(Number(e.target.value))} className={`${field} max-w-xs`}><option value={0}>{t.settings.auto(queue.advised_renders)}</option>{[1, 2, 3, 4].filter((n) => n !== queue.advised_renders).map((n) => <option key={n} value={n}>{n}</option>)}</select>
          <p className="mt-2 text-sm text-ink-soft">{t.settings.queueHelp}</p>
          <ErrorNotice error={change.error} />
        </section>
      )}
      <ErrorNotice error={error} retry={reload} />
      {!data && !error && <Bone className="h-72" />}
      {data && (
        <section>
          <h2>{t.settings.tools}</h2>
          <p className="mt-1 mb-3 text-ink-soft">{t.settings.toolsHelp}</p>
          <dl className="divide-y divide-line border-y border-line text-sm">
            {data.tools.map((x) => { const found = x.name === 'navigateur' ? x.path : x.version; return <div key={x.name} className="grid gap-1 py-3 sm:grid-cols-[190px_minmax(0,1fr)]"><dt className="font-semibold">{t.settings.toolNames[x.name] ?? x.name}</dt><dd className={found ? 'break-all text-ink-soft' : 'font-semibold text-bad'}>{found ?? t.settings.missing}{!found && x.name === 'navigateur' && <Button className="ml-4" disabled={fetchBrowser.busy} onClick={() => void fetchBrowser.run()}>{fetchBrowser.busy ? t.settings.fetching : t.settings.fetch}</Button>}</dd></div>; })}
            <div className="grid gap-1 py-3 sm:grid-cols-[190px_minmax(0,1fr)]"><dt className="font-semibold">{t.settings.data}</dt><dd className="text-ink-soft"><span className="font-mono text-[0.8125rem] break-all">{data.data_folder}</span><br />{t.settings.dataHelp}</dd></div>
            <div className="grid gap-1 py-3 sm:grid-cols-[190px_minmax(0,1fr)]"><dt className="font-semibold">{t.settings.version}</dt><dd className="text-ink-soft">{data.version}</dd></div>
          </dl>
          <ErrorNotice error={fetchBrowser.error} />
        </section>
      )}
    </>
  );
}
