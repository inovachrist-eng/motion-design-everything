import { Ban, Check, Clock, LoaderCircle, X } from 'lucide-react';
import { t } from '@locales/fr';
import type { RenderStatus } from '@services/api/types/RenderStatus';

const marks = { queued: [Clock, 'text-ink-soft'], running: [LoaderCircle, 'text-live'], done: [Check, 'text-good'], failed: [X, 'text-bad'], cancelled: [Ban, 'text-ink-soft'] } as const;

export function StatusMark({ status }: { status: RenderStatus }) {
  const [Icon, color] = marks[status];
  return (
    <span className={`inline-flex items-center gap-1.5 text-sm font-medium whitespace-nowrap ${color}`}>
      <Icon className={`size-4 ${status === 'running' ? 'animate-spin [animation-duration:2.4s]' : ''}`} aria-hidden />
      {t.renders.status[status]}
    </span>
  );
}
