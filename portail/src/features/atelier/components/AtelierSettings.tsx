import { t } from '@locales/index';

type Rules = Record<string, { type: string; role: string; requis?: boolean; defaut?: unknown }>;

/** What a component accepts, so that a person sees what can be asked for. */
export function AtelierSettings({ rules }: { rules: unknown }) {
  const all = Object.entries((rules ?? {}) as Rules);
  if (!all.length) return null;
  return (
    <section>
      <h3 className="mb-2 text-sm font-semibold">{t.atelier.settings}</h3>
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
        {all.map(([name, rule]) => (
          <div key={name} className="contents">
            <dt className="font-mono text-[0.8125rem]">{name}</dt>
            <dd className="text-ink-soft">
              {rule.role}{rule.requis ? <span className="font-semibold text-ink">, {t.atelier.needed}</span> : rule.defaut !== undefined && `, ${t.atelier.byDefault} ${String(rule.defaut)}`}
            </dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
