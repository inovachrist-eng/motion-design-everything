import type { ButtonHTMLAttributes } from 'react';
import { Link, type LinkProps } from 'react-router-dom';

type Kind = 'main' | 'plain' | 'quiet';
const base = 'inline-flex h-10 shrink-0 items-center justify-center gap-2 rounded-control px-4 text-sm font-semibold whitespace-nowrap transition-[background-color,border-color,scale] duration-150 active:scale-[0.98] disabled:pointer-events-none disabled:opacity-45';
const kinds: Record<Kind, string> = {
  main: 'bg-primary text-on-primary hover:bg-primary-hover',
  plain: 'border border-line-strong bg-surface text-ink hover:bg-sunken',
  quiet: 'px-3 text-ink-soft hover:bg-sunken hover:text-ink',
};

export function Button({ kind = 'plain', className = '', ...rest }: { kind?: Kind } & ButtonHTMLAttributes<HTMLButtonElement>) {
  return <button type="button" className={`${base} ${kinds[kind]} ${className}`} {...rest} />;
}
export function ButtonLink({ kind = 'plain', className = '', ...rest }: { kind?: Kind } & LinkProps) {
  return <Link className={`${base} ${kinds[kind]} ${className}`} {...rest} />;
}
