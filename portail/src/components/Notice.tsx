import { CircleAlert } from 'lucide-react';
import { t } from '@locales/index';
import { Button } from './Button';
import { errorText } from './format';

export function ErrorNotice({ error, retry }: { error: unknown; retry?: () => void }) {
  if (!error) return null;
  return (
    <div role="alert" className="flex flex-wrap items-center gap-3 rounded-panel bg-bad-soft px-4 py-3 text-sm text-bad">
      <CircleAlert className="size-4 shrink-0" aria-hidden />
      <span className="min-w-0 flex-1 break-words">{errorText(error)}</span>
      {retry && <Button onClick={retry}>{t.retry}</Button>}
    </div>
  );
}

export function Bone({ className = '' }: { className?: string }) {
  return <div aria-hidden className={`breathe rounded-panel bg-sunken ${className}`} />;
}
