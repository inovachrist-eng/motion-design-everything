import { useLive } from '@hooks/useLive';
import { locale, t } from '@locales/index';

/** How much of the computer is in use: the first question when a render feels slow. */
export function NavigationMachine() {
  const { open, load } = useLive();
  const rows = load && [
    [t.machine.cpu, load.cpu_pct, `${Math.round(load.cpu_pct)} %`],
    [t.machine.ram, (load.ram_used_mb / load.ram_total_mb) * 100, `${(load.ram_used_mb / 1024).toLocaleString(locale, { maximumFractionDigits: 1 })} / ${Math.round(load.ram_total_mb / 1024)} ${t.units.gb}`],
  ] as const;
  return (
    <div className="mb-3 px-3 text-xs whitespace-nowrap text-ink-soft">
      <p className="flex items-center gap-2 font-medium">
        <span className={`size-2 rounded-full ${open ? 'bg-good' : open === false ? 'bg-bad' : 'bg-line-strong'}`} />
        {open ? t.machine.online : open === false ? t.machine.offline : t.machine.waiting}
      </p>
      {open && rows && (
        <dl className="mt-3 flex flex-col gap-2.5">
          {rows.map(([name, pct, text]) => (
            <div key={name}>
              <div className="flex justify-between gap-2"><dt>{name}</dt><dd className="text-ink tabular-nums">{text}</dd></div>
              <div className="mt-1 h-1 overflow-hidden rounded-full bg-sunken"><div className={`size-full origin-left ${pct > 90 ? 'bg-bad' : 'bg-ink-soft'}`} style={{ scale: `${Math.min(1, pct / 100)} 1` }} /></div>
            </div>
          ))}
        </dl>
      )}
    </div>
  );
}
