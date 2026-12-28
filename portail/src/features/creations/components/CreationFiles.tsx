import { File, Folder, FolderOpen } from 'lucide-react';
import { size } from '@components/format';
import { t } from '@locales/index';
import type { FilmFile } from '@services/api/types/FilmFile';

const parent = (p: string) => p.slice(0, Math.max(0, p.lastIndexOf('/')));

function Branch({ files, of }: { files: FilmFile[]; of: string }) {
  const here = files.filter((f) => parent(f.path) === of).sort((a, b) => Number(b.is_dir) - Number(a.is_dir) || a.path.localeCompare(b.path));
  return (
    <ul className={of ? 'ml-2 border-l border-line pl-3' : ''}>
      {here.map((f) => {
        const name = f.path.slice(of ? of.length + 1 : 0);
        return (
          <li key={f.path}>
            {f.is_dir ? (
              <details className="group/dir">
                <summary className="flex cursor-pointer list-none items-center gap-2 rounded-control px-1 py-1 text-sm font-medium hover:bg-sunken/60"><Folder className="size-4 shrink-0 group-open/dir:hidden" aria-hidden /><FolderOpen className="hidden size-4 shrink-0 group-open/dir:block" aria-hidden /><span className="truncate">{name}</span></summary>
                <Branch files={files} of={f.path} />
              </details>
            ) : (
              <div className="flex items-center gap-2 px-1 py-1 text-sm text-ink-soft"><File className="size-4 shrink-0" aria-hidden /><span className="min-w-0 flex-1 truncate" title={name}>{name}</span><span className="text-xs tabular-nums">{size(f.size_bytes)}</span></div>
            )}
          </li>
        );
      })}
    </ul>
  );
}

export function CreationFiles({ files, cut }: { files: FilmFile[]; cut: boolean }) {
  return <section><Branch files={files} of="" />{cut && <p className="mt-2 text-sm text-ink-soft">{t.creation.filesCut}</p>}</section>;
}
