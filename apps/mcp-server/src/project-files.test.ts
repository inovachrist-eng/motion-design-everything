import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { apiRequest } from './client.ts';
import { readyScene } from './atelier-tools.ts';
import { atelierItemsOf, checkSource, fileIn, projectGeoData, refuseWhatIsNotWritten, registerProjectFiles, shareCopy, strip, writeFiles } from './project-files.ts';

vi.mock('./client.ts', async (real) => ({ ...(await real<typeof import('./client.ts')>()), apiRequest: vi.fn(), useProgramTools: vi.fn() }));

let root: string;
beforeEach(() => { vi.mocked(apiRequest).mockReset(); root = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-projet-')); });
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

it('reads film.mdsl, and says clearly when it is missing', async () => {
  expect(await checkSource(root)).toMatchObject({ ok: false, errors: [expect.stringMatching(/no film\.mdsl yet/)] });
  // A film left in JSON is named, never read.
  fs.writeFileSync(path.join(root, 'film.json'), '{}');
  expect(await checkSource(root)).toMatchObject({ ok: false, errors: [expect.stringMatching(/Its film\.json is not read/)] });
  expect(apiRequest).not.toHaveBeenCalled();
});

it('refuses to write film.json and the promises of the person', async () => {
  const tools: Record<string, (args: object) => Promise<{ isError?: boolean; content: { text: string }[] }>> = {};
  registerProjectFiles({ tool: (name: string, _d: string, _s: object, run: never) => { tools[name] = run; } } as never, root);
  vi.mocked(apiRequest).mockImplementation(async (asked: string) => (asked === '/api/film-workspace' ? { path: path.dirname(root) } : {}) as never);
  const write = (name: string) => tools.project_write!({ project: root, files: [{ path: name, content: 'x' }] });
  for (const bad of ['film.json', 'FILM.JSON', 'scenes/../film.json', 'film.json.', 'essai.film.json', 'ancien.mde.json']) {
    const said = await write(bad);
    expect(said.isError, bad).toBe(true);
    expect(said.content[0]!.text, bad).toMatch(/written in film\.mdsl/);
  }
  for (const bad of ['film.promises.mdsl', 'scenes/../FILM.PROMISES.MDSL']) expect((await write(bad)).content[0]!.text, bad).toMatch(/promises of the person/);
  expect(fs.readdirSync(root)).toEqual([]);
  expect(() => refuseWhatIsNotWritten(['film.mdsl', 'titre.tsx', 'donnees/ventes.json'])).not.toThrow();
  // Aligned on is_made (crates/ms-films/src/source.rs): the copies and the fingerprint the program keeps.
  for (const made of ['film.old-2026-12-30.json', 'Film.Old-1.JSON', 'intro.film.old-2.json', '.film.json.sha256', '.intro.film.json.sha256', 'sous/film.old-3.json. ']) {
    expect(() => refuseWhatIsNotWritten([made]), made).toThrow();
  }
  expect(() => refuseWhatIsNotWritten(['donnees/film-old.json', 'film.json.notes.md', 'sha256.txt'])).not.toThrow();
});

it('checks the film the program compiled, and gives the lines to correct', async () => {
  const film = (...scenes: object[]) => ({ $schema: 'mde/v5', schemaVersion: '5.0.0', title: 'T', direction: { format: '16:9', theme: 'light-editorial', fps: 30, syncMode: 'fixed', voiceSource: 'silent' }, scenes: scenes.map((x) => ({ narrationMode: 'silent', durationSec: 3, layers: [{ use: 'fond', props: { couleur: '#102030' } }], ...x })) });
  // The program writes the internal file, then says where it is.
  const compiled = (made: object, checks: object[] = []) => {
    fs.writeFileSync(path.join(root, 'film.json'), JSON.stringify(made));
    vi.mocked(apiRequest).mockResolvedValueOnce({ ok: true, made: path.join(root, 'film.json'), diagnostics: [], checks });
    return checkSource(root);
  };
  writeFiles(root, [{ path: 'film.mdsl', content: 'mde 5\nscene a "Un" 3s\nscene a "Deux" 3s' }]);
  expect(await compiled(film({ id: 'a', title: 'Un' }))).toMatchObject({ ok: true, seconds: 3 });
  expect(await compiled(film({ id: 'a', title: 'Un' }, { id: 'a', title: 'Deux' }), [
    { severity: 'error', code: 'DUPLICATE_SCENE_ID', message: 'Duplicate scene id "a".', explain: 'Chaque scène a un id à elle.', file: 'film.mdsl', line: 3, col: 1 },
    { severity: 'warning', code: 'NON_SPOKEN_SHORT', message: 'court', file: 'film.mdsl', line: 1, col: 1 },
  ])).toMatchObject({ ok: false, at: ['film.mdsl:3 DUPLICATE_SCENE_ID'], rules: ['DUPLICATE_SCENE_ID: Chaque scène a un id à elle.'] });
});

it('gives the errors of the language with their line', async () => {
  writeFiles(root, [{ path: 'film.mdsl', content: '{ "scenes": [] }' }]);
  vi.mocked(apiRequest).mockResolvedValueOnce({ ok: false, made: null, diagnostics: [{ severity: 'error', code: 'json', message: 'a film is not written in JSON', file: 'film.mdsl', line: 1, col: 3, suggestion: 'scenes', explain: 'The rule.' }] });
  expect(await checkSource(root)).toMatchObject({ ok: false, errors: ['film.mdsl:1:3 a film is not written in JSON → scenes'], rules: ['json: The rule.'] });
});

it('hands the scene of the atelier in the MDE language', () => {
  const scene = readyScene('grand-chiffre', { valeur: { type: 'nombre', role: 'The number', requis: true, exemple: 92 }, taille: { type: 'nombre', role: 'Size' } } as never);
  expect(scene).toBe('scene grand-chiffre "grand chiffre" 4s {\n  narrationMode silent\n  layer grand-chiffre {\n    valeur 92\n  }\n}');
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

it('detects copied sounds and wgsl bricks via bare word or path', () => {
  for (const id of ['impulsion-128', 'shader-eau', 'unused-brick']) fs.mkdirSync(path.join(root, 'atelier', id), { recursive: true });
  fs.writeFileSync(path.join(root, 'film.mdsl'), 'soundtrack ./atelier/impulsion-128/impulsion-128.mp3');
  fs.writeFileSync(path.join(root, 'scene.wgsl'), '// uses shader-eau helper');
  expect(atelierItemsOf(root)).toEqual(['impulsion-128', 'shader-eau'].sort());
});

it('projects GeoJSON and Overpass JSON into scaled metric polylines and WGSL', () => {
  const geo = projectGeoData({
    type: 'FeatureCollection',
    features: [{
      type: 'Feature',
      id: 'road-1',
      properties: { name: 'Main' },
      geometry: { type: 'LineString', coordinates: [[2.35, 48.85], [2.351, 48.85], [2.352, 48.85]] },
    }],
  }, { size_m: 20, tolerance_m: 0.1 });
  expect(geo.count).toBe(1);
  expect(geo.polylines[0]!.points.length).toBe(2); // collinear midpoint simplified by RDP
  expect(geo.wgsl).toContain('const GEO_POLY_COUNT: u32 = 1u;');
  expect(geo.wgsl).toContain('const GEO_POINTS:');

  const ovp = projectGeoData({
    elements: [{
      id: 42,
      tags: { building: 'yes' },
      geometry: [
        { lon: 2.35, lat: 48.85 }, { lon: 2.351, lat: 48.85 },
        { lon: 2.351, lat: 48.851 }, { lon: 2.35, lat: 48.85 },
      ],
    }],
  }, { size_m: 10 });
  expect(ovp.count).toBe(1);
  expect(ovp.polylines[0]!.kind).toBe('polygon');
});
