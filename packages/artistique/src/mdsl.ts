/**
 * A film, a scene or a layer written in the MDE language (film.mdsl), for the tools that make one by themselves:
 * the ready scenes of the atelier, the models, the first film around a filmed video, the scene of each layout.
 * The words of the language are used where they exist (scene, layer, cue, object, keyframe…), so that the person,
 * the window and an AI read and change the text like any other film.
 */
import fs from 'node:fs';

type Obj = Record<string, unknown>;

/**
 * film.mdsl is written in English; film.json keeps the names of the engines. The words are in
 * schemas/mdsl-words.txt, read here and by the compiler (crates/ms-mde-lang/src/words.rs).
 */
type Holds = { block?: string; list?: string; words?: string };
type Setting = { english: string; engine: string } & Holds;
interface Words { blocks: Map<string, Setting[]>; values: Map<string, [string, string][]> }
let read: Words | undefined;
export function mdslWords(): Words {
  if (read) return read;
  const text = fs.readFileSync(new URL('../../../schemas/mdsl-words.txt', import.meta.url), 'utf8');
  const words: Words = { blocks: new Map(), values: new Map() };
  let section: { values: boolean; name: string } | undefined;
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line || line.startsWith('#')) continue;
    const head = /^\[(values )?(\S+)\]$/.exec(line);
    if (head) { section = { values: Boolean(head[1]), name: head[2]! }; continue; }
    const [english, engine, holds] = line.split(/\s+/);
    if (!section || !english || !engine) continue;
    if (section.values) {
      words.values.set(section.name, [...(words.values.get(section.name) ?? []), [english, engine]]);
      continue;
    }
    const s: Setting = { english, engine };
    const [block, list] = (holds ?? '').split('=');
    if (list) s.words = list;
    if (block?.startsWith('{')) s.block = block.slice(1, -1);
    if (block?.startsWith('[')) { s.block = block.slice(1, -1); s.list = s.block; }
    words.blocks.set(section.name, [...(words.blocks.get(section.name) ?? []), s]);
  }
  return (read = words);
}

/** A word of the engine said in English; a word the list does not know stays as it is. */
function englishWord(v: unknown, list: string): unknown {
  if (Array.isArray(v)) return v.map((x) => englishWord(x, list));
  if (typeof v !== 'string') return v;
  return mdslWords().values.get(list)?.find(([, engine]) => engine === v)?.[0] ?? v;
}
/** A block of settings of the engine, with the English names of film.mdsl. */
function englishBlock(v: unknown, block: string): unknown {
  if (Array.isArray(v)) return v.map((x) => englishBlock(x, block));
  if (!isObj(v)) return v;
  const settings = mdslWords().blocks.get(block) ?? [];
  return Object.fromEntries(Object.entries(v).map(([k, x]) => {
    const s = settings.find((s) => s.engine === k);
    if (!s) return [k, x];
    const inner = (y: unknown): unknown => (isObj(y) && s.block ? englishBlock(y, s.block) : s.words ? englishWord(y, s.words) : y);
    return [s.english, Array.isArray(x) ? x.map(inner) : inner(x)];
  }));
}
/** `use` and `props`: the built-in components and the 3D engine have names of their own. */
function englishUse(o: Obj): Obj {
  if (typeof o.use !== 'string') return o;
  const use = englishWord(o.use, 'use') as string;
  const block = use === 'scene-3d' || use === 'scene-hdr' ? 'scene3d' : use;
  const known = (mdslWords().values.get('use') ?? []).some(([en]) => en === use);
  return { ...o, use, ...(known && isObj(o.props) ? { props: englishBlock(o.props, block) } : {}) };
}
function englishLayer(layer: Obj): Obj {
  const settings = mdslWords().blocks.get('layer') ?? [];
  const named = Object.fromEntries(Object.entries(layer).map(([k, x]) => {
    const s = settings.find((s) => s.engine === k);
    return s ? [s.english, s.words ? englishWord(x, s.words) : x] : [k, x];
  }));
  return englishUse(named);
}
function englishScene(scene: Obj): Obj {
  const s = englishUse(scene);
  return isList(s.layers) ? { ...s, layers: s.layers.map(englishLayer) } : s;
}
function englishFilm(film: Obj): Obj {
  const imports = isObj(film.imports) ? film.imports : undefined;
  const assets = imports && isObj(imports.assets) ? imports.assets : undefined;
  return {
    ...film,
    ...(imports ? { imports: { ...imports, ...(assets ? { assets: Object.fromEntries(Object.entries(assets).map(([n, a]) => [n, isObj(a) ? { ...a, type: englishWord(a.type, 'asset') } : a])) } : {}) } } : {}),
    ...(Array.isArray(film.scenes) ? { scenes: (film.scenes as Obj[]).map((s) => (isObj(s) ? englishScene(s) : s)) } : {}),
  };
}

/** Words that begin a statement: as a plain key they go between quotes. */
const WORDS = new Set(['let', 'template', 'include', 'for', 'if', 'else', 'match', 'mde', 'scene', 'asset', 'data', 'default', 'import', 'extern', 'promise', 'layer', 'cue', 'object', 'swarm', 'light', 'waypoint', 'keyframe']);
/** In a layer these keys are its own; all the others are its props. */
const OF_THE_LAYER = new Set(['use', 'place', 'margin', 'style', 'from', 'to', 'props']);
/** [list in the film, word of the language, value that follows it, second value] */
const LISTS_3D: [string, string, string][] = [['objects', 'object', 'shape'], ['swarms', 'swarm', 'kind'], ['lights', 'light', ''], ['route', 'waypoint', 'at']];

const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);
const isList = (x: unknown): x is Obj[] => Array.isArray(x) && x.length > 0 && x.every(isObj);
const pad = (n: number) => '  '.repeat(n);
const quote = (s: string) => `"${s.replace(/["\\]/g, '\\$&').replace(/\n/g, '\\n').replace(/\t/g, '\\t').replace(/[\u0000-\u001f\u007f]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`)}"`;
/** Only what surely reads as one word stays without quotes. */
const PLAIN = /^(?:[\p{L}_][\p{L}\p{N}_-]*(?:[./][\p{L}\p{N}_-]+)*|#[0-9a-fA-F]{3,8}|\.\/[\p{L}\p{N}_.\/-]+|\d+:\d+|\$(?:assets|data|voice)\.[\p{L}\p{N}_.#-]+)$/u;
const word = (s: string) => (PLAIN.test(s) && !['true', 'false', 'null'].includes(s) ? s : quote(s));
const key = (k: string) => (/^[\p{L}_][\p{L}\p{N}_-]*$/u.test(k) && !WORDS.has(k) && !['true', 'false', 'null'].includes(k) ? k : quote(k));
const seconds = (x: unknown) => (typeof x === 'number' ? `${x}s` : value(x, 0));

/** A value: on one line when it is short, else a block. */
function value(x: unknown, depth: number): string {
  if (typeof x === 'string') return word(x);
  if (Array.isArray(x)) {
    const line = `[${x.map((v) => value(v, 0)).join(', ')}]`;
    if (!line.includes('\n') && line.length <= 90) return line;
    if (x.every((v) => typeof v === 'number')) {
      const rows = Array.from({ length: Math.ceil(x.length / 12) }, (_, i) => x.slice(i * 12, i * 12 + 12).join(', '));
      return `[\n${rows.map((r) => `${pad(depth + 1)}${r}`).join('\n')}\n${pad(depth)}]`;
    }
    return `[\n${x.map((v) => `${pad(depth + 1)}${value(v, depth + 1)}`).join('\n')}\n${pad(depth)}]`;
  }
  if (isObj(x)) {
    const all = Object.entries(x).filter(([, v]) => v !== undefined);
    const line = `{ ${all.map(([k, v]) => `${key(k)} ${value(v, 0)}`).join(', ')} }`;
    if (!line.includes('\n') && line.length <= 90) return all.length ? line : '{ }';
    return `{\n${all.map(([k, v]) => `${pad(depth + 1)}${key(k)} ${value(v, depth + 1)}`).join('\n')}\n${pad(depth)}}`;
  }
  return JSON.stringify(x ?? null);
}
const lines = (o: Obj, depth: number) => Object.entries(o).filter(([, v]) => v !== undefined).map(([k, v]) => `${pad(depth)}${key(k)} ${value(v, depth)}`);
const without = (o: Obj, ...names: string[]): Obj => Object.fromEntries(Object.entries(o).filter(([k]) => !names.includes(k)));
const block = (head: string, inside: string[], depth: number) => (inside.length ? `${pad(depth)}${head} {\n${inside.join('\n')}\n${pad(depth)}}` : `${pad(depth)}${head}`);
/** `object sphere { … }`, `keyframe 0.6s { … }`: an item of a list, its first value beside its word. */
function item(name: string, first: string, o: Obj, depth: number): string {
  const said = first && o[first] !== undefined;
  const head = said ? `${name} ${first === 'at' ? seconds(o[first]) : value(o[first], 0)}` : name;
  const rest = said ? without(o, first) : o;
  const keys = name === 'object' || name === 'swarm' ? rest.keyframes : undefined;
  const timed = isList(keys) && keys.every((k) => k.at !== undefined);
  const inside = [...lines(timed ? without(rest, 'keyframes') : rest, depth + 1), ...(timed ? keys.map((k) => item('keyframe', 'at', k, depth + 1)) : [])];
  const short = inside.map((l) => l.trim()).join(', ');
  return inside.length && !short.includes('\n') && short.length <= 80 && !timed ? `${pad(depth)}${head} { ${short} }` : block(head, inside, depth);
}

/** One layer: `layer sous-titres { … }`, its props written straight in it. */
export function layerToMdsl(layer: Obj, depth = 0): string {
  return layerOut(englishLayer(layer), depth);
}
function layerOut(layer: Obj, depth: number): string {
  const props = isObj(layer.props) ? layer.props : {};
  const own = lines(without(layer, 'use', 'props'), depth + 1);
  const solid = layer.use === 'scene-3d' || layer.use === 'scene-hdr';
  // A prop named like a key of the layer, or no prop at all while they were given: said in their own block.
  const apart = layer.props !== undefined && (!Object.keys(props).length || Object.keys(props).some((k) => OF_THE_LAYER.has(k)));
  if (apart) return block(`layer ${word(String(layer.use))}`, [...own, `${pad(depth + 1)}props ${value(props, depth + 1)}`], depth);
  const listed = LISTS_3D.filter(([list, , first]) => solid && isList(props[list]) && (first !== 'at' || (props[list] as Obj[]).every((o) => o.at !== undefined)));
  const inside = [...own, ...lines(without(props, ...listed.map(([list]) => list)), depth + 1), ...listed.flatMap(([list, name, first]) => (props[list] as Obj[]).map((o) => item(name, first, o, depth + 1)))];
  return block(`layer ${word(String(layer.use))}`, inside, depth);
}

/** One scene: `scene rue "La rue" 5s { … }`. Without a name of its own, `name` gives one. */
export function sceneToMdsl(scene: Obj, name = 'plan'): string {
  return sceneOut(englishScene(scene), name);
}
function sceneOut(scene: Obj, name: string): string {
  const id = typeof scene.id === 'string' && scene.id ? scene.id : name;
  const title = typeof scene.title === 'string' ? ` ${quote(scene.title)}` : '';
  const long = typeof scene.durationSec === 'number' ? ` ${scene.durationSec}s` : '';
  const cues = isList(scene.cues) && scene.cues.every((c) => c.atSec !== undefined) ? scene.cues : [];
  const layers = isList(scene.layers) && scene.layers.every((l) => typeof l.use === 'string') ? scene.layers : [];
  const rest = without(scene, 'id', ...(title ? ['title'] : []), ...(long ? ['durationSec'] : []), ...(cues.length ? ['cues'] : []), ...(layers.length ? ['layers'] : []));
  const cue = (c: Obj) => {
    const sfx = typeof c.sfx === 'string' ? ` ${word(c.sfx)}` : '';
    const more = without(c, 'atSec', ...(sfx ? ['sfx'] : []));
    return `${pad(1)}cue ${seconds(c.atSec)}${sfx}${Object.keys(more).length ? ` ${value(more, 1)}` : ''}`;
  };
  return block(`scene ${word(id)}${title}${long}`, [...lines(rest, 1), ...cues.map(cue), ...layers.map((l) => layerOut(l, 1))], 0);
}

/** A whole film, ready to be written in film.mdsl. */
export function filmToMdsl(engine: Obj): string {
  const film = englishFilm(engine);
  const version = /^mde\/v(\d+)$/.exec(String(film.$schema ?? 'mde/v5'))?.[1] ?? '5';
  const imports = isObj(film.imports) ? film.imports : {};
  const assets = Object.entries(isObj(imports.assets) ? imports.assets : {}) as [string, Obj][];
  const data = Object.entries(isObj(imports.data) ? imports.data : {});
  const plainAsset = (a: Obj) => typeof a.type === 'string' && typeof a.src === 'string' && Object.keys(a).length === 2;
  const usual = film.schemaVersion === undefined || film.schemaVersion === `${version}.0.0`;
  const head = [
    ...(usual ? [`mde ${version}`] : [`${key('$schema')} ${quote(`mde/v${version}`)}`]),
    ...lines(without(film, '$schema', 'imports', 'scenes', ...(usual ? ['schemaVersion'] : [])), 0),
    ...(Object.keys(without(imports, 'assets', 'data')).length ? [`imports ${value(without(imports, 'assets', 'data'), 0)}`] : []),
    ...assets.map(([n, a]) => (plainAsset(a) ? `asset ${word(n)} ${a.type} ${word(String(a.src))}` : `asset ${word(n)} ${value(a, 0)}`)),
    ...data.map(([n, d]) => `data ${word(n)} ${value(d, 0)}`),
  ];
  const scenes = (Array.isArray(film.scenes) ? (film.scenes as Obj[]) : []).map((s, i) => sceneOut(s, `plan-${i + 1}`));
  return `${[head.join('\n'), ...scenes].join('\n\n')}\n`;
}
