import { CopyButton } from '@components/CopyButton';
import { Bone, ErrorNotice } from '@components/Notice';
import { PageHead } from '@components/PageHead';
import { useAsync } from '@hooks/useAsync';
import { t } from '@locales/fr';
import { api } from '@services/api/client';
import { commandsFor } from '../data/commands';

const readSystem = () => api.system();

function Code({ text }: { text: string }) {
  return <div className="mt-3 rounded-panel bg-[#0a0a0b] p-4 ring-1 ring-line"><pre className="overflow-x-auto pb-3 font-mono text-[0.8125rem] leading-relaxed text-zinc-100">{text}</pre><CopyButton text={text} label={t.connection.copy} /></div>;
}

export function ConnectionGuide() {
  const { data, error, reload } = useAsync(readSystem);
  // The program itself serves the page, except in development.
  const url = import.meta.env.DEV ? 'http://127.0.0.1:4789' : location.origin;
  const c = data && commandsFor(data, url);
  return (
    <div className="max-w-3xl">
      <PageHead title={t.connection.title}>{t.connection.intro}</PageHead>
      <ErrorNotice error={error} retry={reload} />
      {!c && !error && <Bone className="h-52" />}
      {c && (
        <>
          <ol className="flex list-inside list-decimal flex-col gap-8 marker:font-semibold">
            <li className="font-semibold">{t.connection.one}<div className="font-normal"><Code text={c.claude} /></div></li>
            <li className="font-semibold">{t.connection.two}<blockquote className="mt-3 rounded-panel bg-sunken px-4 py-3 font-normal">{t.connection.example}</blockquote></li>
          </ol>
          <p className="mt-8 text-ink-soft">{t.connection.keep}</p>
          <details className="mt-8 border-t border-line pt-5"><summary className="cursor-pointer font-semibold">{t.connection.other}</summary><p className="mt-3 text-ink-soft">{t.connection.otherHelp}</p><Code text={c.json} /></details>
        </>
      )}
    </div>
  );
}
