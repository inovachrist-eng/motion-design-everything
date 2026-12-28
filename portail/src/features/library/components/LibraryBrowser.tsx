import { useState } from 'react';
import { CopyButton } from '@components/CopyButton';
import { field } from '@components/field';
import { PageHead } from '@components/PageHead';
import { t } from '@locales/index';
import catalog from '../../../../../packages/artistique/catalog.json';

const layouts = catalog.layouts;
const families: string[] = catalog.families;
const title = (id: string) => id.replaceAll('-', ' ').replace(/^./, (c) => c.toUpperCase());

export function LibraryBrowser() {
  const [family, setFamily] = useState('');
  const [query, setQuery] = useState('');
  const [chosen, setChosen] = useState(layouts[0].id);
  const shown = layouts.filter((l) => (!family || l.family === family) && `${l.id} ${l.description} ${l.intentTags.join(' ')}`.toLowerCase().includes(query.toLowerCase()));
  const layout = shown.find((l) => l.id === chosen) ?? shown[0];
  return (
    <>
      <PageHead title={t.library.title}>{t.library.intro}</PageHead>
      <div className="mb-6 flex flex-wrap gap-3">
        <input type="search" value={query} onChange={(e) => setQuery(e.target.value)} placeholder={t.library.search} aria-label={t.library.search} className={`${field} max-w-xs`} />
        <select value={family} onChange={(e) => setFamily(e.target.value)} aria-label={t.library.all} className={`${field} max-w-52`}><option value="">{t.library.all}</option>{families.map((f) => <option key={f} value={f}>{title(f)}</option>)}</select>
      </div>
      {!layout ? <p>{t.library.none}</p> : (
        <div className="grid items-start gap-8 lg:grid-cols-[300px_minmax(0,1fr)]">
          <ul className="max-h-72 overflow-auto lg:sticky lg:top-8 lg:max-h-[calc(100dvh-8rem)]">{shown.map((l) => <li key={l.id}><button type="button" aria-pressed={l.id === layout.id} onClick={() => setChosen(l.id)} className={`w-full rounded-control px-3 py-2 text-left text-sm transition-colors ${l.id === layout.id ? 'bg-sunken font-semibold' : 'text-ink-soft hover:bg-sunken/60 hover:text-ink'}`}>{title(l.id)}</button></li>)}</ul>
          <article className="min-w-0">
            <h2 className="font-title text-2xl">{title(layout.id)}</h2>
            <p className="mt-2 max-w-[68ch]">{layout.description}</p>
            <dl className="mt-6 grid gap-x-8 gap-y-5 sm:grid-cols-2">
              {[[t.library.when, layout.whenToUse], [t.library.avoid, layout.avoidWhen], [t.library.fields, layout.requiredContentFields.join(', ')], [t.library.length, t.library.range(layout.durationSec.min, layout.durationSec.max)]].filter(([, v]) => v).map(([k, v]) => <div key={k}><dt className="text-sm font-semibold">{k}</dt><dd className="mt-0.5 text-ink-soft">{v}</dd></div>)}
            </dl>
            <div className="mt-8 mb-3 flex items-center justify-between"><h3 className="font-semibold">{t.library.sample}</h3><CopyButton text={JSON.stringify(layout.sampleScene, null, 2)} label={t.connection.copy} /></div>
            <pre className="max-h-96 overflow-auto rounded-panel bg-[#0a0a0b] p-4 font-mono text-[0.8125rem] leading-relaxed text-zinc-100 ring-1 ring-line">{JSON.stringify(layout.sampleScene, null, 2)}</pre>
          </article>
        </div>
      )}
    </>
  );
}
