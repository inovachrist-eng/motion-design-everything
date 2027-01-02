import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { validateMdeProjectMultilevel } from '../../../artistique/src/validator-v7.ts';
import { compileProject } from '../compile.ts';
import { loadProject } from '../node/load-project.ts';
import { loadFilmSpec } from '../../../mde-native/src/index.ts';

const repo = path.resolve(import.meta.dirname, '../../../..');
const root = path.join(repo, '.agents/skills/mde');
const pages = fs.readdirSync(path.join(root, 'references')).filter((f) => f.endsWith('.md'));
const own = ['SKILL.md', ...pages.map((n) => `references/${n}`), 'styles/editorial-tech.md'];

describe('the MDE skill', () => {
  it('stays short and links only to files that exist', () => {
    expect(fs.readFileSync(path.join(root, 'SKILL.md'), 'utf8').split('\n').length).toBeLessThanOrEqual(150);
    for (const file of own) {
      const links = [...fs.readFileSync(path.join(root, file), 'utf8').matchAll(/\]\(([^)#]+)[^)]*\)/g)].map((m) => m[1]!);
      for (const link of links) {
        expect(link, file).not.toMatch(/^file:/);
        expect(fs.existsSync(path.resolve(root, path.dirname(file), link)), `${file} → ${link}`).toBe(true);
      }
    }
  });
  it('has short pages, each one announced in the guide', () => {
    const guide = fs.readFileSync(path.join(root, 'SKILL.md'), 'utf8');
    expect(fs.statSync(path.join(root, 'SKILL.md')).size, 'SKILL.md').toBeLessThan(10200);
    for (const page of pages) {
      expect(guide, page).toContain(`references/${page}`);
      expect(fs.statSync(path.join(root, 'references', page)).size, page).toBeLessThan(9000);
    }
  });
  it('never references removed legacy French Atelier IDs as use IDs', () => {
    const legacy = ['mot-qui-agit', 'grand-chiffre', 'tunnel-de-formes', 'sous-titres', 'mots-portes-par-la-voix'];
    const useRx = new RegExp(`(?:\\buse\\b\\s*[:=]?\\s*["'\`]?|\\blayer\\b\\s+(?:\\.\\/)?)(${legacy.join('|')})(?![a-z0-9-])`, 'i');
    for (const page of pages) {
      const content = fs.readFileSync(path.join(root, 'references', page), 'utf8');
      expect(content, `legacy Atelier use ID in references/${page}`).not.toMatch(useRx);
    }
  });
  it('is found by Claude Code through the root CLAUDE.md stub and .agents source of truth', () => {
    const description = (file: string) => /^description: .+$/m.exec(fs.readFileSync(file, 'utf8'))![0].trim();
    const skillPath = path.join(root, 'SKILL.md');
    expect(description(skillPath)).toMatch(/^description: /);
    const rootStub = path.join(repo, 'CLAUDE.md');
    expect(fs.existsSync(rootStub)).toBe(true);
    expect(fs.readFileSync(rootStub, 'utf8')).toContain('.agents/skills/mde/SKILL.md');
    const pointer = path.join(repo, '.claude/skills/mde/SKILL.md');
    if (fs.existsSync(pointer)) {
      expect(description(pointer)).toBe(description(skillPath));
      const sameRealFile = fs.realpathSync(pointer) === fs.realpathSync(skillPath);
      if (!sameRealFile) {
        expect(path.resolve(path.dirname(pointer), /\]\(([^)]+)\)/.exec(fs.readFileSync(pointer, 'utf8'))![1]!)).toBe(skillPath);
      }
    }
    for (const [file] of fs.readFileSync(path.join(repo, 'llms.txt'), 'utf8').matchAll(/\.agents\/skills\/mde\/[\w./-]+/g)) expect(fs.existsSync(path.join(repo, file)), file).toBe(true);
  });
  it('lives in a repository whose pages never link to one computer', () => {
    const pages = execFileSync('git', ['ls-files', '*.md'], { cwd: repo, encoding: 'utf8' }).split('\n').filter((f) => f && fs.existsSync(path.join(repo, f)));
    expect(pages.length).toBeGreaterThan(20);
    expect(pages.filter((f) => /\]\(<?(file:|[a-z]:[\\/])/i.test(fs.readFileSync(path.join(repo, f), 'utf8')))).toEqual([]);
  });
  it('gives examples the engines accept', () => {
    const film = compileProject(loadProject(path.join(root, 'exemples/voix/film.mdsl')));
    expect(film.diagnostics.filter((d) => d.severity === 'error')).toEqual([]);
    const dir = path.join(root, 'exemples/page');
    const page = validateMdeProjectMultilevel(loadFilmSpec(path.join(dir, 'film.mdsl'), repo) as never, { baseDir: dir, checkFilesOnDisk: true });
    expect(page.diagnostics.filter((d) => d.severity === 'error')).toEqual([]);
  });
});
