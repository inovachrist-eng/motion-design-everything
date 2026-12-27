import { FolderPlus, Search } from 'lucide-react';
import { useRef, useState } from 'react';
import { Button } from '@components/Button';
import { Bone, ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { useFilms } from '@hooks/useFilms';
import { t } from '@locales/fr';
import { FilmsCreate } from './FilmsCreate';
import { FilmsFolder } from './FilmsFolder';

const plain = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
export const grid = 'grid grid-cols-1 gap-x-6 gap-y-8 min-[480px]:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4';

export function FilmsList() {
  const { data: films, error, reload } = useFilms();
  const [query, setQuery] = useState('');
  const create = useRef<HTMLDialogElement>(null);
  const shown = films?.filter((f) => plain(`${f.title} ${f.folder}`).includes(plain(query)));
  const newProject = <Button kind="main" onClick={() => create.current?.showModal()}><FolderPlus className="size-4" aria-hidden />{t.films.create}</Button>;
  return (
    <>
      <PageHead title={t.films.title} aside={films?.length ? newProject : undefined}>{films && films.length > 0 && t.films.count(films.length)}</PageHead>
      <FilmsCreate ref={create} />
      {films && films.length > 6 && (
        <label className="mb-8 flex h-11 max-w-md items-center gap-2.5 rounded-control border border-line-strong bg-surface px-3 focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-live">
          <Search className="size-4 text-ink-soft" aria-hidden />
          <input type="search" value={query} onChange={(e) => setQuery(e.target.value)} placeholder={t.films.search} aria-label={t.films.search} className="min-w-0 flex-1 bg-transparent outline-none placeholder:text-ink-soft" />
        </label>
      )}
      <ErrorNotice error={error} retry={reload} />
      {!films && !error && <div className={grid}>{Array.from({ length: 8 }, (_, i) => <Bone key={i} className="aspect-[4/3]" />)}</div>}
      {films?.length === 0 && (
        <div className="max-w-xl py-10">
          <h2 className="text-xl">{t.films.none}</h2>
          <p className="mt-2 mb-6 text-ink-soft">{t.films.noneHelp}</p>
          {newProject}
        </div>
      )}
      {shown && shown.length > 0 && <div className={grid}>{shown.map((f) => <FilmsFolder key={f.id} film={f} />)}</div>}
      {films && films.length > 0 && shown?.length === 0 && (
        <div className="flex flex-wrap items-center gap-4 py-8"><p>{t.films.noMatch(query)}</p><Button onClick={() => setQuery('')}>{t.films.showAll}</Button></div>
      )}
    </>
  );
}
