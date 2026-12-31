import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { afterAll, describe, expect, it, vi } from 'vitest';
import { importsReadByPages, loadScenePage } from '../scene-page.ts';
import { resolveMdeProject } from '../resolver.ts';
// @ts-expect-error -- plain JSX, bundled in the page
import { create3dBridge, Part, Scene, Scene3d } from '../scene-parts.jsx';
import { filesOf, findEngine3d, withCode, withFiles } from '../moteur-3d.ts';
import { collectSceneSfxEvents, resolveCueSound } from '../sfx.ts';
import { loadFilmSpec } from '../../../mde-native/src/index.ts';
import { checkUses, pageOfUses, scene3dOf, type SceneUse } from '../scene-use.ts';
import { validateMdeProjectMultilevel } from '../validator-v7.ts';

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-use-'));
afterAll(() => fs.rmSync(dir, { recursive: true, force: true }));
const put = (name: string, text: string) => { const f = path.join(dir, name); fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, text); };
put('atelier/carte/carte.tsx', 'export default ({ t, titre }: { t: number; titre: string }) => <b style={{ opacity: t }}>{titre}</b>;');
put('atelier/carte/reglages.json', JSON.stringify({
  titre: { type: 'texte', role: 'Le titre', requis: true, exemple: 'Bonjour' },
  taille: { type: 'nombre', role: 'Taille', min: 20, max: 300 },
  quand: { type: 'seconde', role: 'Arrivée' },
  dos: { type: 'element', role: 'Au dos' },
  points: { type: 'liste', role: 'Points', de: { type: 'objet', role: 'Un point', champs: { x: { type: 'nombre', role: 'Place', requis: true } } } },
}));
put('libre.tsx', 'export default () => <b>{Object.keys((window as unknown as { MDE: { data: object } }).MDE.data).join()}</b>;');
put('ventes.json', '{"total":2,"villes":[{"nom":"Lyon"}]}');
const imports = { data: { ventes: './ventes.json' }, assets: { rue: { type: 'image', src: './rue.jpg' }, film: { type: 'video', src: './film.mp4' } } };
const problems = (props: Record<string, unknown>, use = 'carte') => checkUses({ id: 'a', use, props }, imports, dir);

describe('a scene set from the JSON', () => {
  it('accepts what the component says it accepts, from the data, the pictures and the voice', () => {
    expect(problems({ titre: '$data.ventes.villes.0.nom', taille: 80, quand: '$voice.budget#2', dos: { use: 'image', props: { src: '$assets.rue' } }, points: [{ x: '$data.ventes.total' }] })).toEqual([]);
  });
  it('says what is wrong, where, and what would be right', () => {
    const [missing] = problems({});
    expect(missing).toEqual({ path: 'props.titre', message: '"titre" is missing', fix: 'Le titre. Example: "Bonjour"' });
    const said = (props: Record<string, unknown>) => problems({ titre: 'x', ...props }).map((p) => `${p.path}: ${p.message} ${p.fix}`).join('\n');
    expect(said({ couleurs: 'red' })).toMatch(/props\.couleurs.*not a setting.*titre, taille/);
    expect(said({ taille: 900 })).toMatch(/20 to 300/);
    expect(said({ points: [{ x: 'loin' }] })).toMatch(/props\.points\[0\]\.x/);
    expect(said({ titre: '$data.ventes.somme' })).toMatch(/"somme" does not exist.*total, villes/);
    expect(said({ dos: { use: 'image', props: { src: '$assets.film' } } })).toMatch(/dos\.props\.src.*image, not an import of type video/);
    expect(said({ dos: { use: 'perdu' } })).toMatch(/atelier_use/);
    expect(problems({}, '../dehors.tsx')[0]!.message).toMatch(/not in this project/);
  });
  it('becomes one page, without a file to write', () => {
    const scene = { id: 'a', layers: [{ use: 'fond', props: { couleur: '#111' } }, { use: 'carte', place: 'bas-gauche', props: { titre: '$data.ventes.villes.0.nom', dos: { use: 'image', props: { src: '$assets.rue' } } } }] };
    const page = pageOfUses(scene, imports, dir);
    expect(page.match(/<\/script>/g)).toHaveLength(1);
    expect(pageOfUses({ id: 'b', use: 'carte', props: { titre: '$data.ventes.total' } }, imports, dir)).toMatch(/titre: String\(window\.MDE\.data\.ventes\.total\)/);
    expect([...importsReadByPages({ scenes: [scene], imports }, dir)].sort()).toEqual(['assets.rue', 'data.ventes']);
  }, 40_000);
  it('puts a 3D scene under the page, alone and first', () => {
    const scene = { id: 'a', layers: [{ use: 'scene-3d', props: { lieu: 'temple', image: '$assets.rue', objets: [{ forme: 'photo', image: '$assets.rue', apparait: '$voice.budget' }] } }, { use: 'carte', props: { titre: 'Ici' } }] };
    expect(checkUses(scene, imports, dir)).toEqual([]);
    expect(scene3dOf(scene)).toMatchObject({ lieu: 'temple' });
    expect(filesOf(scene3dOf(scene))).toEqual(['rue', 'rue']);
    expect(withFiles(scene3dOf(scene), { rue: '/r.jpg' })).toMatchObject({ image: '/r.jpg', objets: [{ image: '/r.jpg' }] });
    // The engine opens its files itself: the page only carries their names.
    expect(pageOfUses(scene, imports, dir)).toContain('$assets.rue');
    expect([...importsReadByPages({ scenes: [scene], imports }, dir)]).toEqual(['assets.rue']);
    const said = (layers: SceneUse[]) => checkUses({ id: 'a', layers }, imports, dir).map((p) => `${p.path}: ${p.message}`).join('\n');
    expect(said([{ use: 'fond', props: { couleur: '#000' } }, { use: 'scene-3d' }])).toMatch(/layers\[1\]\.use.*behind everything/);
    expect(said([{ use: 'scene-3d', place: 'haut' }])).toMatch(/behind everything/);
    expect(said([{ use: 'scene-3d', props: { camera: 'vole', objets: [{ forme: 'photo', image: '$assets.perdu' }] } }])).toMatch(/props\.camera[\s\S]*"perdu" is not in imports/);
    if (findEngine3d()) expect(said([{ use: 'scene-3d', props: { objets: [{ forme: 'pagode' }] } }])).toMatch(/objets\[0\] : forme : « pagode »/);
  }, 40_000);
  it('starts a light scene from the dark, and reads a shape written by hand', () => {
    const props = { nuees: [{ code: './forme.wgsl' }] };
    const scene = { id: 'a', use: 'scene-hdr', props };
    expect(scene3dOf(scene)).toMatchObject({ lieu: 'vide' });
    expect(checkUses(scene, imports, dir)[0]?.message).toMatch(/forme\.wgsl is not in this project/);
    fs.writeFileSync(path.join(dir, 'forme.wgsl'), 'fn forme(k: f32, s: f32, t: f32) -> vec3f { return vec3f(k, s, t); }');
    expect(checkUses(scene, imports, dir)).toEqual([]);
    expect(pageOfUses(scene, imports, dir)).toContain('of: SceneHdr');
    fs.writeFileSync(path.join(dir, 'forme.wgsl'), 'fn forme(k: f32, s: f32, t: f32) -> vec3f { return k; }');
    if (findEngine3d()) expect(checkUses(scene, imports, dir)[0]?.message).toMatch(/« code » ne se lit pas/);
    expect(() => withCode({ code: './../ailleurs.wgsl' }, dir)).toThrow(/not in this project/);
  }, 40_000);
  it('hands the 3D engine the settings of the scene and nothing else', () => {
    const page: { MDE: object; __scene3d?: object } = { MDE: { durationSec: 3, startSec: 2, bpm: 120 } };
    vi.stubGlobal('window', page);
    const settings = { lieu: 'temple', camera: 'avance' };
    renderToStaticMarkup(createElement(Scene, { t: 1 }, createElement(Part, { of: Scene3d, props: settings })));
    expect(page.__scene3d).toEqual(settings);
    let seen: object = {};
    renderToStaticMarkup(createElement(Scene, { t: 1 }, createElement(Part, { of: (p: object) => { seen = p; return null; }, props: {} })));
    expect(seen).toEqual({ t: 1, time: 1, duration: 3, beat: 6, duree: 3, film: 3, temps: 6 });
    vi.unstubAllGlobals();
  });
  it('is ready with the first components of the atelier, whose examples are right', () => {
    const given = path.resolve(import.meta.dirname, '../../../atelier-depart');
    for (const kind of ['composants', 'scripts']) fs.cpSync(path.join(given, kind), path.join(dir, 'atelier'), { recursive: true });
    const all = { assets: Object.fromEntries(['a', 'b', 'c', 'fond', 'rue', 'premierPlan', 'portrait'].map((k) => [k, { type: 'image', src: `./${k}.jpg` }]).concat([['moi-1', { type: 'video', src: './moi-1.mp4' }]])) };
    // The first example of each note, compiled by the language like any film.
    const ids = fs.readdirSync(path.join(given, 'composants'));
    const written = ids.map((id) => `scene ${id} 3s {\n${/```mdsl\r?\n([\s\S]*?)```/.exec(fs.readFileSync(path.join(dir, 'atelier', id, `${id}.md`), 'utf8'))![1]}\n}`);
    fs.writeFileSync(path.join(dir, 'exemples.mdsl'), `mde 5\n${Object.entries(all.assets).map(([k, a]) => `asset ${k} ${a.type} ${a.src}`).join('\n')}\n${written.join('\n')}\n`);
    const examples = (loadFilmSpec(path.join(dir, 'exemples.mdsl')) as { scenes: SceneUse[] }).scenes;
    for (const id of ids) {
      const rules = JSON.parse(fs.readFileSync(path.join(dir, 'atelier', id, 'reglages.json'), 'utf8')) as Record<string, { exemple?: unknown }>;
      const props = Object.fromEntries(Object.entries(rules).filter(([, r]) => r.exemple !== undefined).map(([k, r]) => [k, r.exemple]));
      const written = examples.find((s) => s.id === id)!;
      expect(checkUses({ id, use: id, props }, all, dir)).toEqual([]);
      expect(checkUses(written, all, dir)).toEqual([]);
      expect(pageOfUses({ id, use: id, props }, all, dir)).toContain('<script>');
    }
  }, 40_000);
  it('carries only the data it reads, so that changing one style does not draw every scene again', () => {
    const data = { style: { fond: '#101010' }, ventes: { total: 3 }, dit: { sampleRate: 48000, words: [{ w: 'mot', start: 0, end: 10 }] } };
    const page = (layer: SceneUse) => loadScenePage({ page: pageOfUses({ id: 'a', layers: [layer] }, { data: { style: './s.json', ventes: './ventes.json' } }, dir) }, { data, assets: {}, startSec: 0 });
    expect(page({ use: 'fond', props: { couleur: '#123456' } })).toContain('"data":{}');
    expect(page({ use: 'fond', props: { couleur: '#123456' } })).toContain('"words":[]');
    expect(page({ use: './libre.tsx' })).toContain('"data":{"style":{"fond":"#101010"},"ventes":{"total":3}}');
  }, 40_000);
  it('is refused by the check of the film before any picture', () => {
    const film = { $schema: 'mde/v5', title: 'x', imports: { data: imports.data }, scenes: [{ id: 'a', title: 'A', durationSec: 3, use: 'carte', props: { titre: 3, taille: true, points: [{ x: '$data.ventes.total' }] } }] };
    const report = validateMdeProjectMultilevel(film as never, { baseDir: dir });
    expect(report.diagnostics.filter((d) => d.severity === 'error').map((d) => d.code)).toEqual(['MDE_COMPONENT_SETTING']);
  }, 40_000);
});

describe('a film led by its music', () => {
  const film = (direction: object) => ({ $schema: 'mde/v5', title: 'x', direction: { format: '16:9', ...direction }, scenes: [{ id: 'a', title: 'A', durationSec: 2, use: 'fond', props: { couleur: '#000000' } }, { id: 'b', title: 'B', durationSec: 2, use: 'fond', props: { couleur: '#ffffff' } }] });
  put('voix/musique.wav', 'x');
  it('keeps the soundtrack as it is, and tells every scene the tempo and its place', () => {
    const { spec } = resolveMdeProject(film({ bpm: 120, soundtrack: './voix/musique.wav' }) as never, { baseDir: dir });
    expect(spec.direction).toMatchObject({ audioTrack: path.join(dir, 'voix', 'musique.wav'), syncMode: 'audioTrack', voiceSource: 'audioTrack' });
    expect(spec.scenes[1]!.customHtml).toContain('"startSec":2,"durationSec":2,"bpm":120');
  }, 40_000);
  it('finds the background music next to film.mdsl, and refuses two sounds in the same place', () => {
    expect(resolveMdeProject(film({ music: { path: './voix/musique.wav' } }) as never, { baseDir: dir }).spec.music?.path).toBe(path.join(dir, 'voix', 'musique.wav'));
    expect(() => resolveMdeProject(film({ soundtrack: './voix/musique.wav', audioTrack: './voix/musique.wav' }) as never, { baseDir: dir })).toThrow(/either soundtrack/);
  }, 40_000);
});

describe('3D to 2D project() and anchors bridge', () => {
  it('injects project() and anchors only when window.__scene3d exists, and keeps 2D props exact', () => {
    const page2d: { MDE: object; __scene3d?: object } = { MDE: { durationSec: 4, startSec: 1, bpm: 120, width: 1920, height: 1080 } };
    vi.stubGlobal('window', page2d);
    let seen2d: Record<string, unknown> = {};
    renderToStaticMarkup(createElement(Scene, { t: 1 }, createElement(Part, { of: (p: Record<string, unknown>) => { seen2d = p; return null; }, props: {} })));
    expect(Object.keys(seen2d).sort()).toEqual(['beat', 'duration', 'duree', 'film', 't', 'temps', 'time']);
    expect(seen2d).toEqual({ t: 1, time: 1, duration: 4, beat: 4, duree: 4, film: 2, temps: 4 });

    const scene3d = {
      lieu: 'vide',
      camera: 'fixe',
      vue: { position: [0, 0, 10], regard: [0, 0, 0], focale: 1.6 },
      objets: [
        { nom: 'parent', position: [1, 0, 0], cles: [{ a: 0, position: [1, 0, 0] }, { a: 2, position: [3, 0, 0], elan: 'droit' }] },
        { nom: 'child', position: [0, 2, 0], suit: 'parent' },
      ],
    };
    const page3d: { MDE: object; __scene3d?: object } = { MDE: { durationSec: 4, startSec: 0, width: 1920, height: 1080 } };
    vi.stubGlobal('window', page3d);
    let seen3d: Record<string, unknown> = {};
    renderToStaticMarkup(createElement(Scene, { t: 1 }, [
      createElement(Part, { key: 'bg', of: Scene3d, props: scene3d }),
      createElement(Part, { key: 'fg', of: (p: Record<string, unknown>) => { seen3d = p; return null; }, props: {} }),
    ]));
    expect(typeof seen3d.project).toBe('function');
    const anchors = seen3d.anchors as Record<string, { position: number[]; screen: { x: number; y: number; px: number; py: number; depth: number; visible: boolean } }>;
    expect(anchors.parent.position).toEqual([2, 0, 0]);
    expect(anchors.child.position).toEqual([2, 2, 0]);
    const center = (seen3d.project as (p: number[]) => { x: number; y: number; px: number; py: number; depth: number; visible: boolean })([0, 0, 0]);
    expect(center.visible).toBe(true);
    expect(Math.abs(center.x - 0.5)).toBeLessThan(0.01);
    expect(Math.abs(center.y - 0.5)).toBeLessThan(0.01);
    expect(Math.abs(center.depth - 10)).toBeLessThan(0.1);
    vi.unstubAllGlobals();
  });

  it('supports Catmull-Rom trajet, vitesse, temps, and secousses', () => {
    const page = { MDE: { durationSec: 4, width: 1280, height: 720 } };
    vi.stubGlobal('window', page);
    const bridge = create3dBridge({
      lieu: 'vide',
      trajet: [
        { a: 0, position: [0, 0, 10], regard: [0, 0, 0] },
        { a: 2, position: [4, 0, 10], regard: [4, 0, 0] },
      ],
      secousses: [{ a: 1, force: 0.4, duree: 0.5 }],
      objets: [{ nom: 'marker', position: [4, 0, 0] }],
    }, 2, 4, 1280, 720);
    expect(bridge.anchors.marker.screen.visible).toBe(true);
    expect(Math.abs(bridge.anchors.marker.screen.x - 0.5)).toBeLessThan(0.02);

    const slowed = create3dBridge({
      lieu: 'vide',
      vitesse: 0.5,
      objets: [{ nom: 'mover', position: [0, 0, 0], cles: [{ a: 0, position: [0, 0, 0] }, { a: 2, position: [10, 0, 0], elan: 'droit' }] }],
    }, 2, 4, 1280, 720);
    expect(slowed.anchors.mover.position[0]).toBeCloseTo(5, 3);

    const curve = create3dBridge({
      lieu: 'vide',
      temps: [[0, 0], [4, 2]],
      objets: [{ nom: 'mover', position: [0, 0, 0], cles: [{ a: 0, position: [0, 0, 0] }, { a: 2, position: [10, 0, 0], elan: 'droit' }] }],
    }, 2, 4, 1280, 720);
    expect(curve.anchors.mover.position[0]).toBeCloseTo(5, 3);
    vi.unstubAllGlobals();
  });
});

describe('WGSL @include and cue sound resolution', () => {
  it('expands // @include inside withCode and blocks traversal or deep nesting', () => {
    put('wgsl/math.wgsl', 'fn helper(x: f32) -> f32 { return x * 2.0; }');
    put('wgsl/main.wgsl', '// @include "./math.wgsl"\nfn forme(k: f32, s: f32, t: f32) -> vec3f { return vec3f(helper(k), s, t); }');
    const expanded = withCode({ code: './wgsl/main.wgsl' }, dir) as { code: string };
    expect(expanded.code).toContain('fn helper(x: f32)');
    put('wgsl/escape.wgsl', '// @include "../../outside.wgsl"');
    expect(() => withCode({ code: './wgsl/escape.wgsl' }, dir)).toThrow(/not in this project/);
    for (let i = 0; i <= 5; i++) {
      put(`wgsl/d${i}.wgsl`, i < 5 ? `// @include "./d${i + 1}.wgsl"` : 'fn leaf() {}');
    }
    expect(() => withCode({ code: './wgsl/d0.wgsl' }, dir)).toThrow(/depth/i);
  });

  it('resolves synthesized 3D heavy cues and keeps explicit cues when includeAuto is false', () => {
    const cacheDir = path.join(dir, 'sfx-cache');
    for (const kind of ['impact-sub', 'metal-thud', 'servo-lock']) {
      const fp = resolveCueSound(kind, { specDir: dir, cacheDir });
      expect(fp && fs.existsSync(fp)).toBe(true);
    }
    put('atelier/boom/boom.wav', 'fake-wav');
    expect(resolveCueSound('boom', { specDir: dir, cacheDir })).toBe(path.join(dir, 'atelier', 'boom', 'boom.wav'));
    put('local-sfx.wav', 'local-wav');
    expect(resolveCueSound('./local-sfx.wav', { specDir: dir, cacheDir })).toBe(path.join(dir, 'local-sfx.wav'));

    const events = collectSceneSfxEvents(
      [{ id: 'a', title: 'A', layout: 'chapter-card', cues: [{ atSec: 1.2, sfx: 'impact-sub', volume: -6, pitch: 0.8 }] }],
      [4],
      { includeAuto: false },
    );
    expect(events).toHaveLength(1);
    expect(events[0]).toMatchObject({ timeSec: 1.2, sfx: 'impact-sub', volumeDb: -6, volume: -6, pitch: 0.8 });
  });
});
