import { Download, Volume2 } from 'lucide-react';
import { useCallback, useState } from 'react';
import { Button } from '@components/Button';
import { field, label } from '@components/field';
import { ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { t } from '@locales/fr';
import { api } from '@services/api/client';
import type { Speech } from '@services/api/voice-types';

const sources = [['edge-neural', t.voice.online, t.voice.onlineHelp], ['local-offline', t.voice.local, t.voice.localHelp]] as const;

export function VoiceStudio() {
  const [source, setSource] = useState<string>('edge-neural');
  const [lang, setLang] = useState('fr');
  const [chosen, setChosen] = useState('');
  const [rate, setRate] = useState('+0%');
  const [text, setText] = useState('');
  const [takes, setTakes] = useState<Speech[]>([]);
  const { data, error, reload } = useAsync(useCallback(() => api.voices('local', lang), [lang]));
  const voices = data?.filter((v) => v.provider === source) ?? [];
  const voice = voices.find((v) => v.id === chosen) ?? voices[0];
  const speak = useAction(async () => {
    if (!voice) return;
    const take = await api.speak({ text: text.trim(), lang: voice.lang, voice: voice.id, rate, mode: 'local', provider: voice.provider });
    setTakes((all) => [take, ...all]);
  });
  return (
    <div className="max-w-3xl">
      <PageHead title={t.voice.title} />
      <form onSubmit={(e) => { e.preventDefault(); void speak.run(); }} className="flex flex-col gap-6">
        <fieldset className="grid gap-3 sm:grid-cols-2">
          {sources.map(([id, name, help]) => (
            <label key={id} className="flex cursor-pointer items-start gap-3 rounded-panel border border-line-strong bg-surface p-4 has-checked:border-ink has-checked:ring-1 has-checked:ring-ink"><input type="radio" name="source" checked={source === id} onChange={() => setSource(id)} className="mt-1 accent-[var(--ink)]" /><span><span className="font-semibold">{name}</span><span className="mt-0.5 block text-sm text-ink-soft">{help}</span></span></label>
          ))}
        </fieldset>
        <div className="grid gap-4 sm:grid-cols-3">
          <div><label htmlFor="v-langue" className={label}>{t.voice.lang}</label><select id="v-langue" value={lang} onChange={(e) => setLang(e.target.value)} className={field}>{Object.entries(t.voice.langs).map(([k, n]) => <option key={k} value={k}>{n}</option>)}</select></div>
          <div><label htmlFor="v-voix" className={label}>{t.voice.voice}</label><select id="v-voix" value={voice?.id ?? ''} disabled={!voices.length} onChange={(e) => setChosen(e.target.value)} className={field}>{voices.map((v) => <option key={v.id} value={v.id}>{v.name}</option>)}</select></div>
          <div><label htmlFor="v-rythme" className={label}>{t.voice.rate}</label><select id="v-rythme" value={rate} onChange={(e) => setRate(e.target.value)} className={field}>{Object.entries(t.voice.rates).map(([k, n]) => <option key={k} value={k}>{n}</option>)}</select></div>
        </div>
        {data && !voices.length && <p className="text-sm text-ink-soft">{t.voice.none}</p>}
        <div><label htmlFor="v-texte" className={label}>{t.voice.text}</label><textarea id="v-texte" rows={4} required value={text} onChange={(e) => setText(e.target.value)} placeholder={t.voice.textPlaceholder} className={field} /></div>
        <ErrorNotice error={error} retry={reload} /><ErrorNotice error={speak.error} />
        <Button kind="main" type="submit" disabled={speak.busy || !voice || !text.trim()} className="self-start"><Volume2 className="size-4" aria-hidden />{speak.busy ? t.voice.going : t.voice.go}</Button>
      </form>
      {takes.length > 0 && <section className="mt-10"><h2 className="mb-2">{t.voice.takes}</h2><ul className="divide-y divide-line">{takes.map((k) => <li key={k.id} className="flex flex-wrap items-center gap-4 py-3"><span className="w-44 truncate text-sm font-medium">{k.voice}</span><audio controls src={k.url} className="h-10 min-w-0 flex-1" /><a href={k.url} download={k.filename} aria-label={`${t.voice.download} ${k.voice}`} className="grid size-10 place-items-center rounded-control hover:bg-sunken"><Download className="size-4" aria-hidden /></a></li>)}</ul></section>}
    </div>
  );
}
