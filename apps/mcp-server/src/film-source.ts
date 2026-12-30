import path from 'node:path';

/** A film is written in the MDE language, and read from nothing else. */
export function filmSource(file: string): string {
  if (!/\.mdsl$/i.test(file) || /\.promises\.mdsl$/i.test(file)) throw new Error(`${file}: a film is a .mdsl file (film.mdsl). JSON is no longer accepted: get_skill "mde/film-mdsl" says how to write it.`);
  return path.resolve(file);
}
