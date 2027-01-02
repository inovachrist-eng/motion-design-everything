#!/usr/bin/env node
/**
 * Gives the next version from the commits since the last one: "feat:" is a new minor version, "fix:" or "perf:"
 * a patch, "feat!:" or BREAKING CHANGE a major one (a minor one before 1.0). Anything else publishes nothing.
 * The version written at the top of CHANGELOG.md, when it is newer than the last one, wins over that count: a person chose it.
 *   node scripts/next-version.mjs [--level auto|patch|minor|major] [--notes <file>]
 * Prints the version, or nothing when there is nothing to publish.
 */
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import { pathToFileURL } from 'node:url';

const TAG = /^v(\d+)\.(\d+)\.(\d+)$/;
const parse = (c) => { const m = /^(\w+)(?:\([^)]*\))?(!)?: (.+)/.exec(c.subject); return m && { type: m[1], text: m[3], breaking: Boolean(m[2]) || /^BREAKING CHANGE:/m.test(c.body ?? '') }; };

export function levelOf(commits) {
  const all = commits.map(parse).filter(Boolean);
  if (all.some((c) => c.breaking)) return 'major';
  if (all.some((c) => c.type === 'feat')) return 'minor';
  return all.some((c) => c.type === 'fix' || c.type === 'perf') ? 'patch' : undefined;
}

/** `asked` comes from a person: it is followed to the letter. The computed level never leaves 0.x alone. */
export function nextVersion(last, commits, asked = 'auto') {
  const [major, minor, patch] = last.split('.').map(Number);
  let level = asked === 'auto' ? levelOf(commits) : asked;
  if (!commits.length || !level) return undefined;
  if (asked === 'auto' && level === 'major' && major === 0) level = 'minor';
  return { major: `${major + 1}.0.0`, minor: `${major}.${minor + 1}.0`, patch: `${major}.${minor}.${patch + 1}` }[level];
}

/** The version a person wrote at the top of the changelog, unless it is already out. */
export function writtenVersion(changelog, last) {
  const written = /^## \[(\d+\.\d+\.\d+)\]/m.exec(changelog)?.[1];
  const newer = written && written.localeCompare(last, 'en', { numeric: true }) > 0;
  return newer ? written : undefined;
}

export function notesOf(commits) {
  const all = commits.map(parse).filter(Boolean);
  const part = (title, keep) => { const l = all.filter(keep); return l.length ? `## ${title}\n\n${l.map((c) => `- ${c.text}`).join('\n')}\n` : ''; };
  return [part('Changements importants', (c) => c.breaking), part('Nouveautés', (c) => c.type === 'feat' && !c.breaking), part('Corrections', (c) => ['fix', 'perf'].includes(c.type) && !c.breaking)].filter(Boolean).join('\n');
}

/** Only whole versions count: the old tag "v9" named an engine. */
export const lastTag = (tags) => tags.filter((t) => TAG.test(t)).sort((a, b) => { const [x, y] = [a, b].map((t) => TAG.exec(t).slice(1).map(Number)); return y[0] - x[0] || y[1] - x[1] || y[2] - x[2]; })[0];

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const value = (n, other) => { const i = process.argv.indexOf(`--${n}`); return i > 0 ? process.argv[i + 1] : other; };
  const git = (...a) => execFileSync('git', a, { encoding: 'utf8', maxBuffer: 1e8 });
  const level = value('level', 'auto');
  if (!['auto', 'patch', 'minor', 'major'].includes(level)) { console.error(`Niveau inconnu : ${level}`); process.exit(2); }
  const tag = lastTag(git('tag', '--merged', 'HEAD').split('\n'));
  const last = tag?.slice(1) ?? /^version = "([\d.]+)"/m.exec(fs.readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8'))[1];
  const commits = git('log', '--no-merges', '--format=%s%x1f%b%x1e', tag ? `${tag}..HEAD` : 'HEAD').split('\x1e').map((c) => c.trim().split('\x1f')).filter(([s]) => s).map(([subject, body]) => ({ subject, body }));
  const written = level === 'auto' && levelOf(commits) ? writtenVersion(fs.readFileSync(new URL('../CHANGELOG.md', import.meta.url), 'utf8'), last) : undefined;
  const next = written ?? nextVersion(last, commits, level);
  if (value('notes')) fs.writeFileSync(value('notes'), notesOf(commits));
  console.error(`Dernière : ${tag ?? `aucune (base ${last})`} · ${commits.length} commits · prochaine : ${next ?? 'aucune'}`);
  if (next) console.log(next);
}
