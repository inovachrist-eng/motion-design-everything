/** One choice: what it is on the left, the control on the right. */
export function SettingsRow({ title, help, children, wide = false }: { title: string; help?: string; children: React.ReactNode; wide?: boolean }) {
  return (
    <div className={`grid gap-x-10 gap-y-3 ${wide ? '' : 'sm:grid-cols-[minmax(0,1fr)_auto] sm:items-center'}`}>
      <div className="min-w-0"><h3 className="font-semibold">{title}</h3>{help && <p className="mt-0.5 max-w-[56ch] text-sm text-ink-soft">{help}</p>}</div>
      <div className="min-w-0">{children}</div>
    </div>
  );
}

export function SettingsGroup({ title, children }: { title: string; children: React.ReactNode }) {
  return <section className="grid gap-x-12 gap-y-5 lg:grid-cols-[180px_minmax(0,1fr)]"><h2 className="font-title text-2xl tracking-tight">{title}</h2><div className="flex max-w-3xl flex-col gap-8">{children}</div></section>;
}

/** A few answers side by side: all are seen, one is held. */
export function Choice<T extends string>({ name, label, value, options, onPick, busy }: { name: string; label: string; value: T | undefined; options: readonly (readonly [T, string])[]; onPick: (v: T) => void; busy?: boolean }) {
  return (
    <fieldset disabled={busy} className="flex w-fit flex-wrap rounded-3xl bg-sunken p-1"><legend className="sr-only">{label}</legend>
      {options.map(([v, text]) => <label key={v} className="cursor-pointer rounded-full px-4 py-1.5 text-sm font-semibold text-ink-soft transition-colors has-checked:bg-surface has-checked:text-ink has-checked:shadow-sm has-focus-visible:outline-2 has-focus-visible:outline-live"><input type="radio" name={name} checked={value === v} onChange={() => onPick(v)} className="sr-only" />{text}</label>)}
    </fieldset>
  );
}
