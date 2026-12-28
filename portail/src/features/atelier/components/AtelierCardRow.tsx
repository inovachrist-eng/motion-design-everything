import type { AtelierCard } from '@services/api/types/AtelierCard';
import { iconOf } from '../data/kinds';

/** One item in a list. Full: learnt here. Hollow: lent by the library. */
export function AtelierCardRow({ card, why, onChoose }: { card: AtelierCard; why?: string; onChoose: (id: string) => void }) {
  const Icon = iconOf[card.kind];
  return (
    <button type="button" onClick={() => onChoose(card.id)} className="flex w-full items-start gap-3 rounded-control px-2 py-2 text-left transition-colors hover:bg-sunken/70">
      <span className={`mt-0.5 grid size-8 shrink-0 place-items-center rounded-full ${card.given ? 'border border-line-strong' : 'bg-primary text-on-primary'}`}><Icon className="size-4" aria-hidden /></span>
      <span className="min-w-0 flex-1">
        <span className="block truncate text-sm font-semibold">{card.name}</span>
        <span className="line-clamp-2 text-[0.8125rem] text-ink-soft">{why ?? card.summary}</span>
      </span>
    </button>
  );
}
