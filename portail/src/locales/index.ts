import { en } from './en';
import { fr, type Words } from './fr';

export const languages = { fr: 'Français', en: 'English' } as const;
export type Language = keyof typeof languages;
const KEY = 'mde-lang';

function kept(): Language {
  const said = typeof localStorage === 'undefined' ? undefined : localStorage.getItem(KEY);
  return said === 'en' ? 'en' : 'fr';
}

/** Chosen once, when the page opens: every part of it speaks the same language. */
export const language = kept();
export const locale = { fr: 'fr-FR', en: 'en-GB' }[language];
export const t: Words = { fr, en }[language];

/** The page is read again in the other language. */
export function speak(next: string) {
  if (next === language || !(next in languages)) return;
  localStorage.setItem(KEY, next);
  // A browser that keeps nothing would read the page again for ever.
  if (localStorage.getItem(KEY) !== next) return;
  location.reload();
}
