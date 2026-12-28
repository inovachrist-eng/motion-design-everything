import { Laptop, LoaderCircle, Volume2, Wifi } from 'lucide-react';
import { useCallback, useState } from 'react';
import { Button } from '@components/Button';
import { ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { useAction } from '@hooks/useAction';
import { useAsync } from '@hooks/useAsync';
import { language, t } from '@locales/index';
import { api } from '@services/api/client';
import type { Speech } from '@services/api/voice-types';
import { VoiceTake } from './VoiceTake';

const sources = [['edge-neural', t.voice.online, t.voice.onlineHelp, Wifi], ['local-offline', t.voice.local, t.voice.localHelp, Laptop]] as const;
/** Words a voice says in a second, at its natural pace. */
const PACE = 2.6;
const pill = 'cursor-pointer rounded-full px-4 py-1.5 text-sm font-semibold text-ink-soft transition-colors has-checked:bg-surface has-checked:text-ink has-checked:shadow-sm has-focus-visible:outline-2 has-focus-visible:outline-live';
/** « Microsoft Vivienne Online (Natural) - French (France) » is « Vivienne » to a person. */
const short = (name: string) => name.replace(/^Microsoft\s+/i, '').replace(/\s*(Online|Desktop|Multilingual)\b.*$/i, '').replace(/\s*(\(|—|–| - ).*$/, '').trim() || name;

const places = new Intl.DisplayNames(language, { type: 'region' });

interface Take { speech: Speech; name: string; note: string }

export function VoiceStudio() {
  const [source, setSource] = useState<string>('edge-neural');
  const [lang, setLang] = useState<string>(language);
  const [chosen, setChosen] = useState('');
  const [rate, setRate] = useState('+0%');
  const [typed, setTyped] = useState<string>();
  const [takes, setTakes] = useState<Take[]>([]);
  const [heard, setHeard] = useState<string>();
  const { data, error, reload } = useAsync(useCallback(() => api.voices('local', lang), [lang]));
  const voices = data?.filter((v) => v.provider === source) ?? [];
  const voice = voices.find((v) => v.id === chosen) ?? voices[0];
  const text = typed ?? t.voice.sample[lang] ?? '';
  const words = text.trim().split(/\s+/).filter(Boolean).length;
  const speak = useAction(async () => {
    if (!voice) return;
    const speech = await api.speak({ text: text.trim(), lang: voice.lang, voice: voice.id, rate, mode: 'local', provider: voice.provider });
    setTakes((all) => [{ speech, name: short(voice.name), note: `${t.voice.langs[lang]}, ${t.voice.rates[rate].toLowerCase()}` }, ...all]);
    setHeard(speech.id);
  });
  const now = sources.find(([id]) => id === source)!;
  return (
    <>
      <PageHead title={t.voice.title} aside={<select aria-label={t.voice.lang} value={lang} onChange={(e) => setLang(e.target.value)} className="h-10 rounded-full bg-sunken px-4 text-sm font-semibold">{Object.entries(t.voice.langs).map(([k, n]) => <option key={k} value={k}>{n}</option>)}</select>}>{t.voice.intro}</PageHead>
      <div className="grid items-start gap-x-12 gap-y-10 lg:grid-cols-[minmax(0,1fr)_340px]">
        <form onSubmit={(e) => { e.preventDefault(); void speak.run(); }}>
          <label htmlFor="v-texte" className="sr-only">{t.voice.text}</label>
          <textarea id="v-texte" dir="auto" rows={4} required value={text} onChange={(e) => setTyped(e.target.value)} placeholder={t.voice.textPlaceholder} className="w-full resize-y rounded-[22px] bg-surface p-6 font-title text-2xl leading-snug font-medium shadow-sm placeholder:text-ink-soft" />
          <div className="mt-4 flex flex-wrap items-center gap-x-5 gap-y-3">
            <Button kind="main" type="submit" disabled={speak.busy || !voice || !words} className="!h-12 !rounded-full !px-6">{speak.busy ? <LoaderCircle className="size-5 animate-spin" aria-hidden /> : <Volume2 className="size-5" aria-hidden />}{speak.busy ? t.voice.going : `${t.voice.go}${voice ? ` ${short(voice.name)}` : ''}`}</Button>
            <fieldset className="flex rounded-full bg-sunken p-1"><legend className="sr-only">{t.voice.rate}</legend>{Object.entries(t.voice.rates).map(([k, n]) => <label key={k} className={pill}><input type="radio" name="rythme" checked={rate === k} onChange={() => setRate(k)} className="sr-only" />{n}</label>)}</fieldset>
            {words > 0 && <span className="text-sm text-ink-soft tabular-nums">{t.voice.words(words)}, {t.voice.seconds(Math.max(1, Math.round(words / (PACE * (1 + Number.parseInt(rate, 10) / 100)))))}</span>}
          </div>
          <div className="mt-4"><ErrorNotice error={error} retry={reload} /><ErrorNotice error={speak.error} /></div>
          <section className="mt-10" aria-live="polite"><h2 className="mb-5 font-title text-xl">{t.voice.takes}</h2>
            {!takes.length && <p className="text-ink-soft">{t.voice.takesNone}</p>}
            <ul className="flex flex-col gap-7">{takes.map((k, i) => <VoiceTake key={k.speech.id} take={k.speech} name={k.name} note={k.note} autoPlay={i === 0} silent={heard !== k.speech.id} onPlay={() => setHeard(k.speech.id)} />)}</ul>
          </section>
        </form>
        <section aria-label={t.voice.title}>
          <div className="flex rounded-full bg-sunken p-1">{sources.map(([id, name, , Icon]) => <label key={id} className={`${pill} flex flex-1 items-center justify-center gap-2`}><input type="radio" name="source" checked={source === id} onChange={() => setSource(id)} className="sr-only" /><Icon className="size-4" aria-hidden />{name}</label>)}</div>
          <p className="mt-3 mb-4 text-sm text-ink-soft">{now[2]}</p>
          {data && !voices.length && <p className="text-sm">{t.voice.none}</p>}
          <ul className="-mx-2 flex max-h-[56dvh] flex-col overflow-auto">{voices.map((v) => { const on = v.id === voice?.id; return (
            <li key={v.id}><button type="button" aria-pressed={on} onClick={() => setChosen(v.id)} className={`flex w-full items-center gap-3 rounded-control px-2 py-2 text-left transition-colors ${on ? 'bg-sunken' : 'hover:bg-sunken/60'}`}>
              <span aria-hidden className={`grid size-10 shrink-0 place-items-center rounded-full font-title text-lg font-semibold text-black ${/^male$/i.test(v.gender) ? 'bg-[#8fb6ff]' : 'bg-[#ffb48a]'}`}>{short(v.name).charAt(0)}</span>
              <span className="min-w-0"><span className="block truncate font-semibold">{short(v.name)}</span><span className="block text-sm text-ink-soft">{[t.voice.genders[v.gender.toLowerCase()], places.of(v.lang.split('-')[1] ?? 'FR')].filter(Boolean).join(', ')}</span></span>
            </button></li>); })}</ul>
        </section>
      </div>
    </>
  );
}
