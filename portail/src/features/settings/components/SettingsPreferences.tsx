import { useCallback, useState } from 'react';
import { Button } from '@components/Button';
import { size } from '@components/format';
import { ErrorNotice } from '@components/Notice';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { useLive } from '@hooks/useLive';
import { setMoves } from '@hooks/useMotion';
import { useTheme } from '@hooks/useTheme';
import { languages, t } from '@locales/index';
import { api } from '@services/api/client';
import type { ChangePreferences } from '@services/api/types/ChangePreferences';
import { Choice, SettingsGroup, SettingsRow } from './SettingsRow';

const s = t.settings;
const yesNo = [['oui', s.on], ['non', s.off]] as const;
const powers = [['discret', s.powers.discret], ['normal', s.powers.normal], ['maximum', s.powers.maximum]] as const;

export function SettingsPreferences() {
  const { preferences: p, prefer, queue, setQueue } = useLive();
  const [theme, toggleTheme] = useTheme();
  const [moving, setMoving] = useState(() => document.documentElement.dataset.motion !== 'off');
  const [notify, setNotify] = useState(() => localStorage.getItem('mde-notify') === '1');
  const [refused, setRefused] = useState(false);
  const [room, setRoom] = useState<number>();
  const [sure, setSure] = useState(false);
  const cache = useAsync(api.cache);
  const change = useAction(useCallback((ask: Partial<ChangePreferences>) => prefer(ask), [prefer]));
  const together = useAction(useCallback(async (n: number) => setQueue(await api.setQueue({ paused: null, max_renders: n })), [setQueue]));
  const { reload } = cache;
  const clear = useAction(useCallback(async () => { await api.clearCache(); setSure(false); reload(); }, [reload]));
  const tell = async (on: boolean) => {
    const allowed = !on || (typeof Notification !== 'undefined' && (await Notification.requestPermission()) === 'granted');
    setRefused(!allowed);
    const now = on && allowed;
    localStorage.setItem('mde-notify', now ? '1' : '0');
    setNotify(now);
  };
  const gb = room ?? p?.cache_gb ?? 4;
  return (
    <>
      <ErrorNotice error={change.error ?? together.error ?? clear.error} />
      <SettingsGroup title={s.look}>
        <SettingsRow title={s.lang} help={s.langHelp}><Choice name="langue" label={s.lang} value={p?.language} options={Object.entries(languages)} onPick={(language) => void change.run({ language })} busy={!p} /></SettingsRow>
        <SettingsRow title={s.theme}><Choice name="theme" label={s.theme} value={theme} options={[['light', s.themes.light], ['dark', s.themes.dark]]} onPick={(v) => v !== theme && toggleTheme()} /></SettingsRow>
        <SettingsRow title={s.motion} help={s.motionHelp}><Choice name="mouvement" label={s.motion} value={moving ? 'oui' : 'non'} options={yesNo} onPick={(v) => { setMoves(v === 'oui'); setMoving(v === 'oui'); }} /></SettingsRow>
      </SettingsGroup>
      <SettingsGroup title={s.machine}>
        <SettingsRow title={s.power} help={p && s.powerHelp[p.power]}><Choice name="puissance" label={s.power} value={p?.power} options={powers} onPick={(power) => void change.run({ power })} busy={!p} /></SettingsRow>
        <SettingsRow title={s.profile} help={s.profileHelp}><Choice name="qualite" label={s.profile} value={p?.profile} options={Object.entries(t.profiles)} onPick={(profile) => void change.run({ profile })} busy={!p} /></SettingsRow>
        {queue && <SettingsRow title={s.queue} help={s.queueHelp}><Choice name="ensemble" label={s.queue} value={queue.max_renders === queue.advised_renders ? '0' : String(queue.max_renders)} options={[['0', s.auto(queue.advised_renders)], ...['1', '2', '3', '4'].filter((n) => Number(n) !== queue.advised_renders).map((n) => [n, n] as const)]} onPick={(n) => void together.run(Number(n))} busy={together.busy} /></SettingsRow>}
        <SettingsRow title={s.cache} help={s.cacheHelp}>
          <div className="w-full sm:w-64">
            <input type="range" min={1} max={50} value={gb} disabled={!p} aria-label={s.cache} aria-valuetext={s.cacheRoom(gb)} onChange={(e) => setRoom(Number(e.target.value))} onPointerUp={() => room && void change.run({ cache_gb: room })} onKeyUp={() => room && void change.run({ cache_gb: room })} className="w-full accent-(--live)" />
            <p className="flex justify-between gap-3 text-sm text-ink-soft tabular-nums"><span className="font-semibold text-ink">{s.cacheRoom(gb)}</span>{cache.data && s.cacheUsed(size(cache.data.bytes))}</p>
            <div className="mt-2 flex items-center gap-2"><Button className="!h-8" disabled={clear.busy || !cache.data?.bytes} onClick={() => (sure ? void clear.run() : setSure(true))}>{sure ? s.clearSure : s.clear}</Button>{sure && <Button kind="quiet" className="!h-8" onClick={() => setSure(false)}>{t.create.cancel}</Button>}</div>
            {sure && <p role="status" className="mt-2 text-sm text-ink-soft">{s.clearHelp}</p>}
          </div>
        </SettingsRow>
      </SettingsGroup>
      <SettingsGroup title={s.ai}>
        <SettingsRow title={s.saving} help={s.savingHelp}><Choice name="jetons" label={s.saving} value={p && (p.ai_saving ? 'oui' : 'non')} options={yesNo} onPick={(v) => void change.run({ ai_saving: v === 'oui' })} busy={!p} /></SettingsRow>
        <SettingsRow title={s.notify} help={refused ? s.notifyNo : s.notifyHelp}><Choice name="prevenir" label={s.notify} value={notify ? 'oui' : 'non'} options={yesNo} onPick={(v) => void tell(v === 'oui')} /></SettingsRow>
        <SettingsRow title={s.start}><Choice name="demarrage" label={s.start} value={p && (p.open_portal ? 'oui' : 'non')} options={yesNo} onPick={(v) => void change.run({ open_portal: v === 'oui' })} busy={!p} /></SettingsRow>
      </SettingsGroup>
    </>
  );
}
