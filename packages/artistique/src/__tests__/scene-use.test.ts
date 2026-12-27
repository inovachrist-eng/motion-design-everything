import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, describe, expect, it } from 'vitest';
import { importsReadByPages } from '../scene-page.ts';
import { checkUses, pageOfUses } from '../scene-use.ts';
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
  it('is ready with the first components of the atelier, whose examples are right', () => {
    const given = path.resolve(import.meta.dirname, '../../../atelier-depart');
    for (const kind of ['composants', 'scripts']) fs.cpSync(path.join(given, kind), path.join(dir, 'atelier'), { recursive: true });
    const all = { assets: Object.fromEntries(['a', 'b', 'c', 'fond', 'rue', 'premierPlan'].map((k) => [k, { type: 'image', src: `./${k}.jpg` }])) };
    for (const id of fs.readdirSync(path.join(given, 'composants'))) {
      const rules = JSON.parse(fs.readFileSync(path.join(dir, 'atelier', id, 'reglages.json'), 'utf8')) as Record<string, { exemple?: unknown }>;
      const props = Object.fromEntries(Object.entries(rules).filter(([, r]) => r.exemple !== undefined).map(([k, r]) => [k, r.exemple]));
      const written = JSON.parse(/```json\r?\n([\s\S]*?)```/.exec(fs.readFileSync(path.join(dir, 'atelier', id, `${id}.md`), 'utf8'))![1]!) as object;
      expect(checkUses({ id, use: id, props }, all, dir)).toEqual([]);
      expect(checkUses({ id, ...written }, all, dir)).toEqual([]);
      expect(pageOfUses({ id, use: id, props }, all, dir)).toContain('<script>');
    }
  }, 40_000);
  it('is refused by the check of the film before any picture', () => {
    const film = { $schema: 'mde/v5', title: 'x', imports: { data: imports.data }, scenes: [{ id: 'a', title: 'A', durationSec: 3, use: 'carte', props: { titre: 3, taille: true, points: [{ x: '$data.ventes.total' }] } }] };
    const report = validateMdeProjectMultilevel(film as never, { baseDir: dir });
    expect(report.diagnostics.filter((d) => d.severity === 'error').map((d) => d.code)).toEqual(['MDE_COMPONENT_SETTING']);
  }, 40_000);
});
