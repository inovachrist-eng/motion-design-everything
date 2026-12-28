import { useCallback } from 'react';
import { Button } from '@components/Button';
import { Bone, ErrorNotice } from '@components/Notice';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { t } from '@locales/index';
import { api } from '@services/api/client';
import { SettingsGroup } from './SettingsRow';

const readSystem = () => api.system();

/** What the program works with. */
export function SettingsMachine() {
  const { data, error, reload } = useAsync(readSystem);
  const fetchBrowser = useAction(useCallback(async () => { await api.fetchBrowser(); reload(); }, [reload]));
  const facts = data && [...data.tools.map((x) => ({ name: x.name, title: t.settings.toolNames[x.name] ?? x.name, found: x.name === 'navigateur' ? x.path : x.version })), { name: 'version', title: t.settings.version, found: data.version }, { name: 'data', title: t.settings.data, found: data.data_folder }];
  return (
    <SettingsGroup title={t.settings.tools}>
      <ErrorNotice error={error ?? fetchBrowser.error} retry={error ? reload : undefined} />
      {!facts && !error && <Bone className="h-40" />}
      {facts && <dl className="grid gap-x-8 gap-y-3 text-sm sm:grid-cols-[auto_minmax(0,1fr)]">{facts.map((x) => <div key={x.name} className="contents"><dt className="font-semibold">{x.title}</dt><dd className={x.found ? 'break-all text-ink-soft' : 'font-semibold text-bad'}>{x.found ?? t.settings.missing}{!x.found && x.name === 'navigateur' && <Button className="ml-4" disabled={fetchBrowser.busy} onClick={() => void fetchBrowser.run()}>{fetchBrowser.busy ? t.settings.fetching : t.settings.fetch}</Button>}</dd></div>)}</dl>}
    </SettingsGroup>
  );
}
