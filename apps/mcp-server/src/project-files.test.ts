import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { atelierItemsOf, checkFilm, compileFilm, fileIn, refuseHandEditOfMadeFilm, shareCopy, strip, writeFiles } from './project-files.ts';

let root: string;
beforeEach(() => { root = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-projet-')); });
afterEach(() => { fs.rmSync(root, { recursive: true, force: true }); });

it('keeps every file inside the project', () => {
  for (const bad of ['../x.json', 'a/../../x.json', path.join(os.tmpdir(), 'x.json'), '.', '']) expect(() => fileIn(root, bad)).toThrow(/stay in the project/);
  expect(() => writeFiles(root, [{ path: 'sorties/v01.md', content: 'x' }])).toThrow(/renders/);
  expect(() => writeFiles(root, [{ path: 'run.ps1', content: 'x' }])).toThrow(/not a text file/);
  expect(() => writeFiles(root, [{ path: '.env', from: path.join(root, '.env') }])).toThrow(/only media and data/);
});

it('writes all or nothing, changes only the given words, and keeps what it replaces', () => {
  // The guide advises `"code": "./creature.wgsl"`: an AI that only has the MCP must be able to write it.
  expect(writeFiles(root, [{ path: 'creature.wgsl', content: 'fn forme(k: f32, s: f32, t: f32) -> vec3f { return vec3f(k, s, t); }' }])).toEqual(['creature.wgsl']);
  writeFiles(root, [{ path: 'donnees/a.json', content: '{"prix":10,"note":"$& ok"}' }]);
  expect(() => writeFiles(root, [{ path: 'b.md', content: 'b' }, { path: 'donnees/a.json', edits: [{ old: 'absent', new: 'x' }] }])).toThrow(/0 times/);
  expect(fs.existsSync(path.join(root, 'b.md'))).toBe(false);
  writeFiles(root, [{ path: 'donnees/a.json', edits: [{ old: '10', new: '$&12' }] }]);
  expect(fs.readFileSync(path.join(root, 'donnees/a.json'), 'utf8')).toBe('{"prix":$&12,"note":"$& ok"}');
  expect(fs.readFileSync(path.join(root, 'tmp/avant/donnees/a.json'), 'utf8')).toContain('"prix":10');
});

it('says at once what is wrong in film.json', () => {
  expect(checkFilm(root)).toMatchObject({ ok: false });
  writeFiles(root, [{ path: 'film.json', content: '{ "scenes": [' }]);
  expect(String((checkFilm(root).errors as string[])[0])).toMatch(/^film\.json: /);
  const film = (props: object) => JSON.stringify({ $schema: 'mde/v5', schemaVersion: '5.0.0', title: 'T', direction: { format: '16:9', theme: 'light-editorial', fps: 30, syncMode: 'fixed', voiceSource: 'silent' }, scenes: [{ id: 'a', title: 'A', narrationMode: 'silent', durationSec: 3, layers: [{ use: 'fond', props }] }] });
  writeFiles(root, [{ path: 'film.json', content: film({ couleur: 12 }) }]);
  expect(checkFilm(root)).toMatchObject({ ok: false });
  writeFiles(root, [{ path: 'film.json', content: film({ couleur: '#102030' }) }]);
  expect(checkFilm(root)).toMatchObject({ ok: true, seconds: 3 });
});

it('keeps film.mdsl as the source of film.json', async () => {
  expect(await compileFilm(root)).toBeNull();
  expect(writeFiles(root, [{ path: 'film.mdsl', content: 'mde 5\nscene a 3s' }])).toEqual(['film.mdsl']);
  expect(() => refuseHandEditOfMadeFilm(root, ['film.json'])).toThrow(/change film\.mdsl/);
  expect(() => refuseHandEditOfMadeFilm(root, ['film.mdsl', 'titre.tsx'])).not.toThrow();
  expect(() => refuseHandEditOfMadeFilm(root, ['film.promises.mdsl'])).toThrow(/promises of the person/);
  expect(() => refuseHandEditOfMadeFilm(root, ['scenes/../FILM.PROMISES.MDSL'])).toThrow(/promises of the person/);
});

it('finds the twelve pictures around a second, at the pace of the film', () => {
  fs.writeFileSync(path.join(root, 'film.json'), JSON.stringify({ direction: { fps: 60 }, scenes: [] }));
  const at = strip(root, 1);
  expect(at).toHaveLength(12);
  expect(at[5]).toBeCloseTo(1, 5);
  expect(at[1]! - at[0]!).toBeCloseTo(1 / 60, 5);
  expect(strip(root, 0)[0]).toBe(0);
});

it('asks an opinion only on the items the film shows', () => {
  for (const id of ['ruban-tisse', 'rythme', 'oublie']) fs.mkdirSync(path.join(root, 'atelier', id), { recursive: true });
  fs.writeFileSync(path.join(root, 'film.json'), JSON.stringify({ scenes: [{ layers: [{ use: 'ruban-tisse' }, { use: './moi.tsx' }] }] }));
  fs.writeFileSync(path.join(root, 'moi.tsx'), "import { arrive } from './atelier/rythme/rythme.ts';");
  expect(atelierItemsOf(root)).toEqual(['rythme', 'ruban-tisse'].sort());
});

it('shares only a finished video of the project', async () => {
  await expect(shareCopy(root, '../v01.mp4', 10)).rejects.toThrow();
});
