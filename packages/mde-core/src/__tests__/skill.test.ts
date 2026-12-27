import fs from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { validateMdeProjectMultilevel } from '../../../artistique/src/validator-v7.ts';
import { compileProject } from '../compile.ts';
import { loadProject } from '../node/load-project.ts';

const root = path.resolve(import.meta.dirname, '../../../../skills/mde');
const own = ['SKILL.md', ...['recit', 'mise-en-scene', 'medias', 'qualite', 'fichiers', 'format', 'page'].map((n) => `references/${n}.md`), 'styles/editorial-tech.md'];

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
  it('gives examples the engines accept', () => {
    const film = compileProject(loadProject(path.join(root, 'exemples/voix/film.json')));
    expect(film.diagnostics.filter((d) => d.severity === 'error')).toEqual([]);
    const dir = path.join(root, 'exemples/page');
    const page = validateMdeProjectMultilevel(JSON.parse(fs.readFileSync(path.join(dir, 'film.json'), 'utf8')), { baseDir: dir, checkFilesOnDisk: true });
    expect(page.diagnostics.filter((d) => d.severity === 'error')).toEqual([]);
  });
});
