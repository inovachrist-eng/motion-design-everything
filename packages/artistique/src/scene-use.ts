/**
 * Scenes made of ready components, set from the JSON:
 *   { "id": "rue", "durationSec": 5, "use": "plans-en-profondeur", "props": { … } }
 *   { "id": "rue", "durationSec": 5, "layers": [{ "use": "image", "props": { "src": "$assets.rue" } }, { "use": "./titre.tsx" }] }
 * Each component says what it accepts in `reglages.json`. A setting that is wrong is refused before any picture is drawn.
 */
import fs from 'node:fs';
import path from 'node:path';
import { checkScene3d, withCode } from './moteur-3d.ts';
import { bundleScene, PARTS } from './scene-react.ts';

export interface SceneUse {
  /** An item of `atelier/`, a component of the project (`./titre.tsx`), or `image`, `video`, `fond`. */
  use: string;
  props?: Record<string, unknown>;
  /** `centre`, `haut`, `bas-gauche`… Without it the component fills the picture. */
  place?: string;
  marge?: number;
  style?: Record<string, string | number>;
  /** Seconds of the scene between which it is shown. */
  de?: number;
  a?: number;
}
export type SceneWithUse = Partial<SceneUse> & { layers?: SceneUse[]; id?: string; key?: string; layout?: string; customHtmlRef?: string };
type Imports = { assets?: Record<string, unknown>; data?: Record<string, string> } | undefined;

/** One line of `reglages.json`. */
export interface Setting {
  type: (typeof SETTING_TYPES)[number];
  role: string;
  requis?: boolean;
  defaut?: unknown;
  exemple?: unknown;
  min?: number;
  max?: number;
  choix?: unknown[];
  /** What a list holds. */
  de?: Setting;
  /** What an object holds. */
  champs?: Record<string, Setting>;
}
export const SETTING_TYPES = ['texte', 'nombre', 'seconde', 'couleur', 'oui-non', 'image', 'video', 'choix', 'liste', 'objet', 'element', 'libre'] as const;
export interface UseProblem { path: string; message: string; fix: string }

const ID = /^[a-z0-9][a-z0-9-]*$/;
const REF = /^\$(assets|data|voice)\.(.+)$/;
const PLACES = ['centre', 'haut', 'bas', 'gauche', 'droite', 'haut-gauche', 'haut-droite', 'bas-gauche', 'bas-droite'];
const centre: Setting = { type: 'texte', role: 'Point gardé visible', defaut: '50% 50%' };
const zoom: Setting = { type: 'nombre', role: 'Avancée pendant la scène, 0,08 est lent', defaut: 0, min: -0.5, max: 1 };
const BUILT_IN: Record<string, { name: string; settings: Record<string, Setting> }> = {
  image: { name: 'Image', settings: { src: { type: 'image', role: "L'image, plein cadre", requis: true }, centre, zoom } },
  video: { name: 'Video', settings: { src: { type: 'video', role: 'La vidéo, plein cadre', requis: true }, debut: { type: 'seconde', role: 'Seconde de la vidéo où commencer', defaut: 0 }, centre, zoom } },
  fond: { name: 'Fond', settings: { couleur: { type: 'couleur', role: 'Couleur', requis: true }, vers: { type: 'couleur', role: 'Seconde couleur, pour un dégradé' }, angle: { type: 'nombre', role: 'Angle du dégradé', defaut: 180 } } },
};

/** Drawn by the 3D engine: it knows the names (places, shapes, materials) and refuses the wrong ones itself. */
const SCENE_3D = 'scene-3d';
/** The same engine, starting from the dark: light, points and lines instead of a place. */
const SCENE_HDR = 'scene-hdr';
const drawnIn3d = (use: string): boolean => use === SCENE_3D || use === SCENE_HDR;
const free = (role: string, exemple?: unknown): Setting => ({ type: 'libre', role, ...(exemple === undefined ? {} : { exemple }) });
BUILT_IN[SCENE_3D] = { name: 'Scene3d', settings: {
  lieu: { type: 'texte', role: 'Lieu tout prêt, que le reste change ou complète', exemple: 'temple' },
  moment: { type: 'choix', role: 'Lumière', choix: ['aube', 'jour', 'soir', 'nuit'] },
  vue: free('Où est la caméra et ce qu’elle regarde, en mètres', { position: [0, 2, 12], regard: [0, 2, 0], focale: 1.6 }),
  camera: { type: 'choix', role: 'Mouvement', choix: ['avance', 'recule', 'tourne', 'monte', 'longe', 'orbite', 'fixe'] },
  cadre: { type: 'choix', role: 'Taille du plan', choix: ['large', 'moyen', 'proche'] },
  force: { type: 'nombre', role: 'Ampleur du mouvement', min: 0, max: 3 },
  trajet: free('Points de passage de la caméra', [{ a: 0, position: [0, 2, 20] }, { a: 4, position: [0, 2, 8] }]),
  sol: { type: 'choix', role: 'Sol', choix: ['studio', 'poli', 'sable', 'dunes', 'collines', 'montagnes', 'herbe', 'neige', 'dalles', 'rue', 'terre', 'aucun'] },
  eau: { type: 'nombre', role: "Hauteur de l'eau, en mètres" },
  objets: free('Les choses de la scène', [{ forme: 'statue', taille: 6 }]),
  lumieres: free('Lampes', [{ position: [0, 3, 2], couleur: '#ffb060', force: 2 }]),
  soleil: free('Soleil', { cote: -40, hauteur: 20 }),
  ciel: free('Couleurs du ciel', { haut: '#1a2a55', horizon: '#d08050' }),
  brume: { type: 'nombre', role: 'Brume, 1 est celle du lieu', min: 0, max: 10 },
  nuages: { type: 'nombre', role: 'Nuages', min: 0, max: 1 },
  atmosphere: { type: 'choix', role: 'Ce qui vole', choix: ['neige', 'poussiere', 'braises', 'pluie'] },
  eclat: { type: 'nombre', role: 'Halo des lumières', min: 0, max: 3 },
  nettete: free('Flou devant et derrière un point', { sur: [0, 1, 0], flou: 1 }),
  personnes: { type: 'nombre', role: 'Personnes du lieu', min: 0, max: 200 },
  couleur: { type: 'couleur', role: 'Couleur du studio' },
  image: { type: 'image', role: "Image posée dans le studio" },
  fond: free('Fond uni ou dégradé, à la place du ciel', ['#05080f', '#010204']),
  nuees: free('Points, traits ou voiles de lumière', [{ genre: 'traits', forme: 'circuit', nombre: 400, couleur: ['#0aa6d8', '#d8fbff'], cles: [{ a: 2, trace: 1 }], trace: 0 }]),
  reflets: { type: 'nombre', role: 'Éclairage de studio pour le métal et le verre, 1 dans scene-hdr', min: 0, max: 2 },
  flou_mouvement: { type: 'nombre', role: 'Flou de ce qui bouge, 0,5 est celui du cinéma', min: 0, max: 1 },
  grain: { type: 'nombre', role: "Grain de l'image, 1 d'office", min: 0, max: 8 },
  vignette: { type: 'nombre', role: "Ombre des bords, 1 d'office", min: 0, max: 3 },
  secousses: free('Secousses de la caméra [{ a, force, duree }]', [{ a: 1.5, force: 0.3, duree: 0.4 }]),
  vitesse: { type: 'nombre', role: 'Vitesse du temps dans la scène' },
  temps: free('Courbe de temps [[réel, virtuel], ...]'),
} };
BUILT_IN[SCENE_HDR] = { name: 'SceneHdr', settings: BUILT_IN[SCENE_3D]!.settings };

const isObject = (x: unknown): x is Record<string, unknown> => typeof x === 'object' && x !== null && !Array.isArray(x);
const isUse = (x: unknown): x is SceneUse => isObject(x) && typeof x.use === 'string';

/** The components of a scene, or nothing when it is written another way. */
export function usesOf(scene: SceneWithUse): SceneUse[] | undefined {
  if (Array.isArray(scene.layers)) return scene.layers;
  return typeof scene.use === 'string' ? [{ use: scene.use, ...(scene.props ? { props: scene.props } : {}) }] : undefined;
}
/** What the 3D engine draws under this scene, as written in film.json. */
export function scene3dOf(scene: SceneWithUse): Record<string, unknown> | undefined {
  const first = usesOf(scene)?.[0];
  if (!first || !drawnIn3d(first.use)) return undefined;
  return first.use === SCENE_HDR ? { lieu: 'vide', ...first.props } : (first.props ?? {});
}
/** Such a scene needs no `layout`: this is the one that shows a page. */
export function placeUses(scenes: SceneWithUse[] | undefined): void {
  for (const scene of scenes ?? []) if (usesOf(scene)) scene.layout ??= 'custom-tailwind';
}

export const ATELIER_COMPONENT_ALIASES: Record<string, string> = {
  'kinetic-word': 'mot-qui-agit',
  'finish': 'finition',
  'shape-tunnel': 'tunnel-de-formes',
  'woven-ribbon': 'ruban-tisse',
  'word-swarm': 'nuee-en-mot',
  'living-grid': 'trame-vivante',
  'big-number': 'grand-chiffre',
  'subtitles': 'sous-titres',
  'presenter': 'presentateur',
  'before-after': 'avant-apres',
  'orbit-cards': 'cartes-en-orbite',
  'title-card': 'carton',
  'typing-code': 'code-qui-s-ecrit',
  'curve': 'courbe',
  'device-frame': 'ecran-montre',
  'counted-crowd': 'foule-comptee',
  'passing-days': 'jours-qui-passent',
  'point-matter': 'matiere-de-points',
  'world-3d': 'monde-3d',
  'voice-words': 'mots-portes-par-la-voix',
  'sound-wave': 'onde-sonore',
  'lit-share': 'part-allumee',
  'lit-photo': 'photo-eclairee',
  'depth-planes': 'plans-en-profondeur',
  'opening-street': 'rue-qui-s-ouvre',
  'carved-signs': 'signes-graves',
};

export const ATELIER_PROP_ALIASES: Record<string, string> = {
  'word': 'mot',
  'words': 'mots',
  'gesture': 'geste',
  'start': 'debut',
  'end': 'fin',
  'background': 'fond',
  'color': 'couleur',
  'colors': 'couleurs',
  'endColor': 'couleurFin',
  'size': 'taille',
  'speed': 'vitesse',
  'open': 'ouvre',
  'close': 'ferme',
  'shutter': 'obturateur',
  'ink': 'encre',
  'edge': 'tranche',
  'duration': 'duree',
  'font': 'police',
  'weight': 'poids',
  'width': 'largeur',
  'height': 'hauteur',
  'frame': 'cadre',
};

export const GESTURE_VALUE_ALIASES: Record<string, string> = {
  'slam': 'claque',
  'slice': 'coupe',
  'stretch': 'etire',
  'snap': 'resserre',
  'spin': 'tourne',
  'drop': 'tombe',
  'rise': 'leve',
};

/** Maps English atelier component IDs, prop keys, and gesture values to their canonical French folder/reglages names. */
export function normalizeAtelierUse(
  id: string,
  props?: Record<string, unknown>,
): { id: string; props?: Record<string, unknown> } {
  const canonicalId = Object.hasOwn(ATELIER_COMPONENT_ALIASES, id)
    ? ATELIER_COMPONENT_ALIASES[id]!
    : id;
  if (!props) return { id: canonicalId, props };
  if (Object.hasOwn(BUILT_IN, canonicalId) || canonicalId.startsWith('./')) {
    return { id: canonicalId, props };
  }
  const normalized: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(props)) {
    const mappedKey = Object.hasOwn(ATELIER_PROP_ALIASES, k) ? ATELIER_PROP_ALIASES[k]! : k;
    const isAlias = mappedKey !== k;
    if (isAlias && Object.hasOwn(props, mappedKey)) continue;
    if (mappedKey === 'geste' && typeof v === 'string' && Object.hasOwn(GESTURE_VALUE_ALIASES, v)) {
      normalized[mappedKey] = GESTURE_VALUE_ALIASES[v];
    } else {
      normalized[mappedKey] = v;
    }
  }
  return { id: canonicalId, props: normalized };
}

function fileOf(use: string, baseDir: string): string | undefined {
  if (/^\.\/.+\.(tsx|jsx)$/i.test(use)) return fs.existsSync(path.resolve(baseDir, use)) ? use : undefined;
  const id = normalizeAtelierUse(use).id;
  if (!ID.test(id)) return undefined;
  const dir = path.resolve(baseDir, 'atelier', id);
  const scenes = fs.existsSync(dir) ? fs.readdirSync(dir).filter((f) => /\.(tsx|jsx)$/i.test(f)) : [];
  const file = scenes.find((f) => f.replace(/\.\w+$/, '') === id) ?? (scenes.length === 1 ? scenes[0] : undefined);
  return file && `./atelier/${id}/${file}`;
}
function settingsOf(use: string, file: string, baseDir: string): Record<string, Setting> | undefined {
  const from = use.startsWith('./') ? file.replace(/\.\w+$/, '.reglages.json') : path.posix.join(path.posix.dirname(file), 'reglages.json');
  const full = path.resolve(baseDir, from);
  return fs.existsSync(full) ? (JSON.parse(fs.readFileSync(full, 'utf8')) as Record<string, Setting>) : undefined;
}

/** Everything wrong in the components of a scene, each with the way to put it right. */
export function checkUses(scene: SceneWithUse, imports: Imports, baseDir: string): UseProblem[] {
  const out: UseProblem[] = [];
  const say = (where: string, message: string, fix: string) => { out.push({ path: where, message, fix }); };
  const data = new Map<string, unknown>();
  const list = (o: object | undefined) => Object.keys(o ?? {}).join(', ') || 'none';

  /** The value behind `$data.sales.total`, or undefined when it is only known in the page. */
  const follow = (ref: string, where: string): { known: boolean; value?: unknown; asset?: string } | undefined => {
    const [, group, rest] = REF.exec(ref)!;
    if (group === 'voice') return { known: false };
    const [key, ...steps] = rest!.split('.');
    const declared = (group === 'assets' ? imports?.assets : imports?.data)?.[key!];
    if (declared === undefined) { say(where, `"${ref}": "${key}" is not in imports.${group}`, `Declared: ${list(group === 'assets' ? imports?.assets : imports?.data)}`); return undefined; }
    if (group === 'assets') return { known: false, asset: (declared as { type?: string }).type ?? 'image' };
    if (!data.has(key!)) {
      try { data.set(key!, JSON.parse(fs.readFileSync(path.resolve(baseDir, declared as string), 'utf8'))); } catch { return { known: false }; }
    }
    let value = data.get(key!);
    for (const step of steps) {
      const next = isObject(value) || Array.isArray(value) ? (value as Record<string, unknown>)[step] : undefined;
      if (next === undefined) { say(where, `"${ref}": "${step}" does not exist in the data`, `Available: ${isObject(value) ? list(value) : Array.isArray(value) ? `0 to ${value.length - 1}` : 'none'}`); return undefined; }
      value = next;
    }
    return { known: true, value };
  };

  const check = (given: unknown, rule: Setting, where: string): void => {
    let value = given;
    const wrong = (expected: string) => say(where, `${where.split('.').pop()} expects ${expected}, received ${JSON.stringify(given)?.slice(0, 80)}`, `${rule.role}${rule.exemple !== undefined ? `. Example: ${JSON.stringify(rule.exemple)}` : ''}`);
    if (typeof value === 'string' && REF.test(value)) {
      const found = follow(value, where);
      if (!found) return;
      if (found.asset) {
        // An element may be a picture: the component receives its address.
        if (rule.type !== 'libre' && rule.type !== found.asset && !(rule.type === 'element' && found.asset === 'image')) wrong(`${rule.type}, not an import of type ${found.asset}`);
        return;
      }
      if (!found.known) { if (value.startsWith('$voice.') && !['seconde', 'nombre', 'libre'].includes(rule.type)) wrong(`${rule.type}, not a moment of the voice`); return; }
      value = found.value;
    }
    switch (rule.type) {
      case 'texte': if (typeof value !== 'string' && typeof value !== 'number') wrong('a text'); break;
      case 'couleur': if (typeof value !== 'string') wrong('a colour'); break;
      case 'oui-non': if (typeof value !== 'boolean') wrong('true or false'); break;
      case 'nombre': case 'seconde':
        if (typeof value !== 'number') wrong(rule.type === 'seconde' ? 'a second of the scene, or "$voice.word"' : 'a number');
        else if (value < (rule.min ?? (rule.type === 'seconde' ? 0 : -Infinity)) || value > (rule.max ?? Infinity)) wrong(`a number from ${rule.min ?? 0} to ${rule.max ?? '…'}`);
        break;
      case 'image': case 'video': wrong(`an import, written "$assets.name" (declared: ${list(imports?.assets)})`); break;
      case 'choix': if (!rule.choix?.includes(value)) wrong(`one of ${JSON.stringify(rule.choix)}`); break;
      case 'liste':
        if (!Array.isArray(value)) { wrong('a list'); break; }
        if (value.length < (rule.min ?? 0) || value.length > (rule.max ?? Infinity)) wrong(`${rule.min ?? 0} to ${rule.max ?? '…'} elements`);
        if (rule.de) value.forEach((v, i) => check(v, rule.de!, `${where}[${i}]`));
        break;
      case 'objet':
        if (!isObject(value)) wrong('an object');
        else if (rule.champs) fields(value, rule.champs, where);
        break;
      case 'element': if (isUse(value)) node(value, where); else if (typeof value !== 'string') wrong('a text or { "use": …, "props": … }'); break;
      default: walk(value, where);
    }
  };
  /** Free content: only what it points to is checked. */
  const walk = (value: unknown, where: string): void => {
    if (typeof value === 'string' && REF.test(value)) follow(value, where);
    else if (isUse(value)) node(value, where);
    else if (Array.isArray(value)) value.forEach((v, i) => walk(v, `${where}[${i}]`));
    else if (isObject(value)) for (const [k, v] of Object.entries(value)) walk(v, `${where}.${k}`);
  };
  const fields = (given: Record<string, unknown>, rules: Record<string, Setting>, where: string) => {
    for (const [k, v] of Object.entries(given)) {
      const rule = Object.hasOwn(rules, k) ? rules[k] : undefined;
      if (rule) check(v, rule, `${where}.${k}`);
      else say(`${where}.${k}`, `"${k}" is not a setting of this component`, `Settings: ${list(rules)}`);
    }
    for (const [k, rule] of Object.entries(rules)) {
      if (rule.requis && given[k] === undefined) say(`${where}.${k}`, `"${k}" is missing`, `${rule.role}${rule.exemple !== undefined ? `. Example: ${JSON.stringify(rule.exemple)}` : ''}`);
    }
  };
  /** The scene as the engine will read it, for its own check: a moment of the voice is any second, a file is only a name. */
  const plain = (value: unknown): unknown => {
    if (typeof value === 'string' && REF.test(value)) {
      if (value.startsWith('$voice.')) return 1;
      const found = follow(value, '');
      return found?.known ? plain(found.value) : value;
    }
    if (Array.isArray(value)) return value.map(plain);
    return isObject(value) ? Object.fromEntries(Object.entries(value).map(([k, v]) => [k, plain(v)])) : value;
  };
  let first3d = false;
  const node = (n: SceneUse, where: string): void => {
    const norm = normalizeAtelierUse(n.use, n.props);
    if (drawnIn3d(norm.id)) {
      if (!first3d || n.place || n.style || n.de !== undefined || n.a !== undefined) say(`${where}.use`, `"${n.use}" fills the picture, behind everything else`, 'Put it alone in the first layer, without place, style, from or to. One per scene: write the rest of the 3D inside it, with object, swarm and light.');
      first3d = false;
      const before = out.length;
      fields(norm.props ?? {}, BUILT_IN[SCENE_3D]!.settings, `${where}.props`);
      let wrong: string | undefined;
      if (out.length === before) try { wrong = checkScene3d(plain(withCode(scene3dOf({ layers: [{ ...n, use: norm.id, props: norm.props }] }), baseDir))); } catch (e) { wrong = (e as Error).message; }
      if (wrong) say(`${where}.props`, wrong, `The page "mde/${norm.id}" of the method lists every name and setting.`);
      return;
    }
    if (n.place && !PLACES.includes(n.place)) say(`${where}.place`, `"${n.place}" is not a place`, PLACES.join(', '));
    const built = Object.hasOwn(BUILT_IN, norm.id) ? BUILT_IN[norm.id] : undefined;
    let rules = built?.settings;
    if (!built) {
      const file = fileOf(norm.id, baseDir);
      if (!file) { say(`${where}.use`, `Component "${n.use}" is not in this project`, n.use.startsWith('./') ? 'Create this .tsx file next to film.mdsl.' : `Bring it with atelier_use, or use image, video, background, scene-3d or scene-hdr, or a component of the project ("./name.tsx").`); return; }
      try { rules = settingsOf(norm.id, file, baseDir); } catch (e) { say(`${where}.use`, `The settings of "${n.use}" cannot be read: ${(e as Error).message}`, 'Correct its reglages.json.'); return; }
    }
    if (rules) fields(norm.props ?? {}, rules, `${where}.props`);
    else walk(norm.props ?? {}, `${where}.props`);
  };

  const uses = usesOf(scene) ?? [];
  if (uses.length && scene.customHtmlRef) say('customHtmlRef', 'A scene has either customHtmlRef, or use and layers', 'To mix both, put "use": "./scene.tsx" in a layer.');
  if (scene.layers && scene.use) say('use', 'A scene has either use or layers', 'Move use into the first layer.');
  if (scene.layers && !uses.length) say('layers', 'layers is empty', 'Add at least one { "use": …, "props": … }.');
  uses.forEach((n, i) => {
    const where = scene.layers ? `layers[${i}]` : '';
    first3d = i === 0;
    if (isUse(n)) node(n, where || 'scene'); else say(where, 'A layer needs "use"', '{ "use": "image", "props": { "src": "$assets.name" } }');
  });
  return out.map((p) => ({ ...p, path: p.path.replace(/^scene\./, '') }));
}

/** The page of such a scene. */
export function pageOfUses(scene: SceneWithUse, imports: Imports, baseDir: string): string {
  const name = `Scene "${scene.id ?? scene.key ?? '?'}"`;
  const problems = checkUses(scene, imports, baseDir);
  if (problems.length) throw new Error(`${name}: ${problems.map((p) => `${p.path}: ${p.message}. ${p.fix}`).join(' ; ')}`);
  const files: string[] = [];
  let count = 0;
  const text = (x: unknown) => JSON.stringify(x);
  /** Files of a 3D scene stay names: the engine opens them itself. */
  let files3d = false;
  const write = (value: unknown, rule?: Setting): string => {
    if (files3d && typeof value === 'string' && value.startsWith('$assets.')) return text(value);
    // A number of the data shown as a text: the component receives a text.
    if (rule?.type === 'texte' && (typeof value === 'number' || (typeof value === 'string' && REF.test(value)))) return `String(${write(value)})`;
    if (typeof value === 'string') {
      const [, group, rest] = REF.exec(value) ?? [];
      if (group === 'voice') { const [, word, nth] = /^(.*?)(?:#(\d+))?$/.exec(rest!)!; return `window.MDE.at(${text(word)}, ${nth ?? 1})`; }
      if (group) return `window.MDE.${group === 'assets' ? 'media' : 'data'}${rest!.split('.').map((k) => `[${text(k)}]`).join('')}`;
      return text(value);
    }
    if (Array.isArray(value)) return `[${value.map((v) => write(v, rule?.de)).join(', ')}]`;
    if (isUse(value)) return writeNode(value);
    if (isObject(value)) return `{ ${Object.entries(value).map(([k, v]) => `[${text(k)}]: ${write(v, rule?.champs?.[k])}`).join(', ')} }`;
    return text(value) ?? 'undefined';
  };
  const writeNode = (n: SceneUse): string => {
    const norm = normalizeAtelierUse(n.use, n.props);
    let of: string;
    let rules: Record<string, Setting> | undefined = BUILT_IN[norm.id]?.settings;
    if (Object.hasOwn(BUILT_IN, norm.id)) of = `Parts.${BUILT_IN[norm.id]!.name}`;
    else {
      const file = fileOf(norm.id, baseDir)!;
      if (!files.includes(file)) files.push(file);
      of = `C${files.indexOf(file)}`;
      rules = settingsOf(norm.id, file, baseDir);
    }
    files3d = drawnIn3d(norm.id);
    return `createElement(Part, { key: ${count++}, of: ${of}, props: ${write(norm.props ?? {}, rules && { type: 'objet', role: '', champs: rules })}, ${(['place', 'marge', 'style', 'de', 'a'] as const).filter((k) => n[k] !== undefined).map((k) => `${k}: ${write(n[k])}`).join(', ')} })`;
  };
  const drawn = (usesOf(scene) ?? []).map(writeNode);
  // Written once: what does not change keeps its identity from one picture to the next.
  return bundleScene(name, baseDir, `import * as Parts from ${text(PARTS.replaceAll('\\', '/'))};
${files.map((f, i) => `import C${i} from ${text(f)};`).join('\n')}
const { Part } = Parts;
const drawn = [${drawn.join(',\n')}];
const Scene = ({ t }) => createElement(Parts.Scene, { t }, ...drawn);`);
}
