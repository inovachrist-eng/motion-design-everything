import { useCallback, useState } from 'react';
import { Button } from '@components/Button';
import { field, label } from '@components/field';
import { ErrorNotice } from '@components/Notice';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { t } from '@locales/index';
import { api } from '@services/api/client';
import { SettingsGroup, SettingsRow } from './SettingsRow';

const read = () => api.workspace();

export function SettingsWorkspace() {
  const { data, error, reload } = useAsync(read);
  const [typed, setTyped] = useState<string>();
  const [saved, setSaved] = useState(false);
  const path = typed ?? data?.path ?? '';
  const save = useAction(useCallback(async () => {
    await api.setWorkspace({ path });
    setTyped(undefined);
    setSaved(true);
    reload();
  }, [path, reload]));
  return (
    <SettingsGroup title={t.settings.place}>
      <SettingsRow wide title={t.settings.workspace} help={t.settings.workspaceHelp}>
      <form onSubmit={(e) => { e.preventDefault(); void save.run(); }}>
        <label htmlFor="espace" className={label}>{t.settings.path}</label>
        <div className="flex flex-wrap gap-2"><input id="espace" required value={path} onChange={(e) => { setTyped(e.target.value); setSaved(false); }} spellCheck={false} className={`${field} min-w-64 flex-1 font-mono text-[0.8125rem]`} /><Button kind="main" type="submit" className="!h-auto min-h-11" disabled={save.busy || !path || path === data?.path}>{t.settings.save}</Button></div>
      </form>
      <p aria-live="polite" className="mt-2 text-sm text-good">{saved && t.settings.saved}</p>
      <ErrorNotice error={error ?? save.error} />
      {data && data.others.length > 0 && <p className="mt-2 text-sm text-ink-soft">{t.settings.others} <span className="font-mono text-[0.8125rem] break-all">{data.others.join(', ')}</span></p>}
      </SettingsRow>
    </SettingsGroup>
  );
}
