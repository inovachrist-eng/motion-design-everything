import { locale as lang, t } from '@locales/index';
import { ApiError } from '@services/api/client';

const two = (n: number) => String(n).padStart(2, '0');

/** 187 → 3:07 */
export function clock(sec: number): string {
  const s = Math.max(0, Math.round(sec));
  const h = Math.floor(s / 3600);
  return h ? `${h}:${two(Math.floor((s % 3600) / 60))}:${two(s % 60)}` : `${Math.floor(s / 60)}:${two(s % 60)}`;
}

export function size(bytes: number): string {
  const [n, unit] = bytes >= 1e9 ? [bytes / 1e9, t.units.gb] : bytes >= 1e6 ? [bytes / 1e6, t.units.mb] : [bytes / 1e3, t.units.kb];
  return `${n.toLocaleString(lang, { maximumFractionDigits: n < 10 ? 1 : 0 })} ${unit}`;
}

/** « il y a 5 min », then the date. */
export function ago(when: string | number, now = Date.now()): string {
  const at = new Date(when).getTime();
  const min = Math.round((at - now) / 60_000);
  const say = new Intl.RelativeTimeFormat(lang, { numeric: 'auto', style: 'short' });
  if (min > -1) return t.units.now;
  if (min > -60) return say.format(min, 'minute');
  if (min > -1440) return say.format(Math.round(min / 60), 'hour');
  if (min > -10_080) return say.format(Math.round(min / 1440), 'day');
  return new Date(at).toLocaleDateString(lang, { day: 'numeric', month: 'short', year: 'numeric' });
}

export const secondsBetween = (a: string, b?: string | null) => (new Date(b ?? Date.now()).getTime() - new Date(a).getTime()) / 1000;

export function errorText(e: unknown): string {
  if (!(e instanceof ApiError)) return t.errors.UNKNOWN;
  const text = t.errors[e.code] ?? t.errors.UNKNOWN;
  // What the program adds is worth reading when the person can act on it.
  return e.code === 'VALIDATION_ERROR' ? `${text} (${e.message.replace(/^validation error: /, '')})` : text;
}

/** True while `ms` is less than `span` ago. */
export const recent = (ms: number, span: number) => Date.now() - ms < span;
