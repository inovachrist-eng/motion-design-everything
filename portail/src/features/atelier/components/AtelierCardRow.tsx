import { t } from '@locales/index';
import type { AtelierCard } from '@services/api/types/AtelierCard';
import { colorOf, iconOf } from '../data/kinds';

/** One item in a list, with its life as a short bar. */
export function AtelierCardRow({ card, why, onChoose }: { card: AtelierCard; why?: string; onChoose: (id: string) => void }) {
  const Icon = iconOf[card.kind];
  return (
    <button type="button" style={{ '--k': colorOf[card.kind] } as React.CSSProperties} onClick={() => onChoose(card.id)} className="flex w-full items-start gap-3 rounded-control px-2 py-2 text-left transition-colors hover:bg-sunken/70">
      <span className={`mt-0.5 grid size-8 shrink-0 place-items-center rounded-full ${card.state === 'valide' ? 'bg-(--k) text-black' : 'bg-neutral-900 text-(--k) ring-1 ring-(--k)'}`}><Icon className="size-4" aria-hidden /></span>
      <span className="min-w-0 flex-1">
        <span className="block truncate text-sm font-semibold">{card.name}</span>
        <span className="line-clamp-2 text-[0.8125rem] text-ink-soft">{why ?? card.summary}</span>
      </span>
      <span className="mt-3 h-1 w-9 shrink-0 overflow-hidden rounded-full bg-sunken" title={t.atelier.life(card.life)}><span className="block h-full rounded-full bg-ink" style={{ width: `${card.life * 100}%` }} /></span>
    </button>
  );
}
