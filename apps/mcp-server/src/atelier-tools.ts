/**
 * The atelier: the long memory shared by every project. The program keeps it as plain linked notes;
 * these tools let the AI find what already exists, take it, and leave something better behind.
 */
import fs from 'node:fs';
import path from 'node:path';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { z } from 'zod';
import { sceneToMdsl } from '../../../packages/artistique/src/index.ts';
import { apiRequest } from './client.ts';
import { folderOf } from './project-files.ts';
import { ask, reply } from './workspace-tools.ts';

const kind = z.enum(['composant', 'script', 'skill', 'son', 'image', 'style', 'lecon', 'modele']);
const id = z.string().min(1);
const at = (path: string) => `/api/atelier/items/${encodeURIComponent(path)}`;

type Card = { id: string; kind: string; name: string; summary: string; state: string; uses: number; good: number; bad: number; life: number; licence: string | null; conditions?: string | null; conditions_en?: string | null; limits?: string | null; limits_en?: string | null; proof?: string | null; needs: string[]; links: string[]; linked_by: string[]; adjustable?: boolean; given?: boolean; origin?: string | null };
/** What helps to choose, without the rest: a search is read often. `library` came with the program, the rest was learnt here. */
export const short = (c: Card, why?: string) => ({
  id: c.id, kind: c.kind, name: c.name, summary: c.summary, state: c.state, uses: c.uses, life: Math.round(c.life * 100) / 100,
  ...(c.good + c.bad ? { feedback: `${c.good} good, ${c.bad} bad` } : {}),
  ...(c.adjustable ? { from_json: true } : {}),
  ...(c.given ? { library: true } : {}),
  ...(c.state === 'candidat' ? { made_for: c.origin ?? undefined } : {}),
  ...(c.conditions ? { conditions: c.conditions_en ?? c.conditions } : {}),
  ...(c.limits ? { limits: c.limits_en ?? c.limits } : {}),
  ...(c.licence ? { licence: c.licence } : {}),
  links: [...new Set([...c.needs, ...c.links, ...c.linked_by])],
  ...(why ? { why } : {}),
});

type Rules = Record<string, { requis?: boolean; exemple?: unknown }>;
/** The scene to put in film.mdsl: what is required, filled with the examples of the component. Silent, or every film would refuse it. */
export const readyScene = (id: string, rules: Rules) => sceneToMdsl({
  id, title: id.replaceAll('-', ' '), durationSec: 4, narrationMode: 'silent',
  layers: [{ use: id, props: Object.fromEntries(Object.entries(rules).filter(([, r]) => r.requis).map(([k, r]) => [k, r.exemple ?? null])) }],
});

/** Under this, only a common word brought it: showing it would send the film the wrong way. */
const NEAR = 0.25;
export const NOTHING_NEAR = 'Nothing close in the atelier: draw it yourself, then keep it with atelier_save. Other possible words: the gesture (burst, weave, flow, spin) rather than the subject.';

/** What the atelier already has for these words. By default hides project-specific `candidat` items. */
export async function known(words: string, limit = 6, of?: string, includeCandidates = false) {
  const query = new URLSearchParams({ q: words, limit: String(includeCandidates ? limit : Math.min(50, limit * 3)), ...(of ? { kind: of } : {}) });
  const found = await apiRequest<{ card: Card; score: number; why: string }[]>(`/api/atelier/search?${query}`);
  return found
    .filter((f) => !words.trim() || f.score >= NEAR)
    .filter((f) => includeCandidates || f.card.state !== 'candidat')
    .slice(0, limit)
    .map((f) => short(f.card, f.why));
}

/** What a function takes and gives back: from its first parenthesis to the one that closes it, then its type. */
function taking(said: string): string {
  if (!/^[(<]/.test(said)) return `= ${said.replace(/;$/, '').slice(0, 80)}`;
  let depth = 0;
  let end = 0;
  for (; end < said.length; end++) if (said[end] === '(') depth++; else if (said[end] === ')' && --depth === 0) break;
  return said.slice(0, end + 1) + said.slice(end + 1).replace(/\s*(=>|\{).*$/, '');
}
/** What a file of code offers, in its own words: each exported name with what it takes, never its inside. */
export function offered(code: string): string[] {
  const out: string[] = [];
  let said = '';
  for (const line of code.split(/\r?\n/)) {
    const words = /^\/\*\*\s*(.*?)\s*\*\/$/.exec(line);
    if (words) { said = words[1]!; continue; }
    const m = /^export (?:default )?(?:async )?(function \w+|const \w+|interface \w+|type \w+)(.*)$/.exec(line);
    if (m) {
      const [, name, rest] = m;
      const head = /^(interface|type) /.test(name!) ? rest!.replace(/;$/, '') : taking(rest!.replace(/^\s*=\s*/, ''));
      out.push(`${name!.replace(/^(function|const) /, '')}${head.startsWith('(') || head.startsWith('<') ? '' : ' '}${head.trim()}${said ? ` // ${said}` : ''}`.trim());
    }
    if (line.trim()) said = '';
  }
  return out;
}
/** How to use what was copied, when no setting says it: its note, then what its code offers, or ready-to-paste snippets. */
export function howTo(root: string, id: string, files: string[]): { note?: string; import?: string; offers?: string[]; cue?: string; soundtrack?: string; include?: string; code?: string } {
  const read = (rel: string) => { try { return fs.readFileSync(path.join(root, rel), 'utf8'); } catch { return ''; } };
  const note = read(`atelier/${id}/${id}.md`).replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n/, '').trim().slice(0, 1200);
  const code = files.filter((f) => /\.tsx?$/.test(f)).slice(0, 4).map((f) => ({ f, offers: offered(read(f)) })).filter((c) => c.offers.length);
  const audio = files.find((f) => /\.(mp3|wav|ogg)$/i.test(f));
  const mdsl = files.find((f) => /\.mdsl$/i.test(f));
  const wgsl = files.find((f) => /\.wgsl$/i.test(f));
  const rel = (f: string) => `./${f.replaceAll('\\', '/').replace(/^\.\//, '')}`;
  return {
    ...(note ? { note } : {}),
    ...(code.length ? { import: rel(code[0]!.f), offers: code.flatMap((c) => (code.length > 1 ? [`— ${c.f}`, ...c.offers] : c.offers)).slice(0, 40) } : {}),
    ...(audio ? { cue: `cue 1.0s ${rel(audio)} { volume -6dB }`, soundtrack: `soundtrack ${rel(audio)}` } : {}),
    ...(mdsl ? { include: `include "${rel(mdsl)}"` } : {}),
    ...(wgsl ? { code: `code "${rel(wgsl)}"` } : {}),
  };
}

export async function take(id: string, project: string) {
  const taken = await apiRequest<{ project: string; items: { id: string; files: string[]; settings?: Rules | null }[] }>(`${at(id)}/take`, { method: 'POST', body: JSON.stringify({ project }) });
  const settings = taken.items.find((i) => i.id === id)?.settings;
  const items = taken.items.map(({ settings: has, ...i }) => ({ ...i, ...(has ? {} : howTo(taken.project, i.id, i.files)) }));
  // A sound needs no code: the line to write is all it takes.
  const sound = taken.items.find((i) => i.id === id)?.files.some((f) => /\.(wav|mp3|ogg|flac|m4a)$/i.test(f));
  return { ...taken, items, ...(settings ? { scene: readyScene(id, settings), settings } : {}), ...(sound ? { cue: `cue <second of the scene> ${id}`, or: `music { path ./atelier/${id}/<file>, volume 0.11 }` } : {}) };
}

/** Deduplicates shared transitive `needs` returned across multiple `atelier_use` calls into `shared_needs`. */
export function deduplicateTakenItems<T extends { id: string }>(
  requested: string[],
  taken: { project: string; items: T[]; [k: string]: unknown }[],
) {
  const requestedSet = new Set(requested);
  const seenNeeds = new Map<string, T>();
  const needCounts = new Map<string, number>();
  for (const t of taken) {
    for (const item of t.items) {
      if (!requestedSet.has(item.id)) {
        needCounts.set(item.id, (needCounts.get(item.id) ?? 0) + 1);
        if (!seenNeeds.has(item.id)) seenNeeds.set(item.id, item);
      }
    }
  }
  const sharedIds = new Set([...needCounts.entries()].filter(([, n]) => n > 1).map(([k]) => k));
  const shared_needs = [...sharedIds].map((k) => seenNeeds.get(k)!);
  const results = taken.map((t) => ({
    ...t,
    items: t.items.filter((item) => !sharedIds.has(item.id)),
  }));
  return { project: taken[0]?.project, results, ...(shared_needs.length ? { shared_needs } : {}) };
}

export function registerAtelierTools(server: McpServer): void {
  server.tool('atelier_search', 'Search the long memory of the person and the validated library, in French or in English: React components, scripts, skills, sounds, pictures, styles, lessons, project models. Returns validated library items by default; pass include_candidates: true to also explore project-specific prototypes (state: candidat).', {
    query: z.string().max(300).optional(), kind: kind.optional(), limit: z.number().int().min(1).max(50).optional(),
    include_candidates: z.boolean().optional().describe('Include ungeneralized candidat prototypes (default false)'),
  }, async ({ query, kind, limit, include_candidates }) => {
    try {
      const found = await known(query ?? '', limit ?? 8, kind, include_candidates ?? false);
      return reply(found.length ? found : { found: [], say: NOTHING_NEAR });
    } catch (e) {
      return reply({ ok: false, error: String(e instanceof Error ? e.message : e) }, true);
    }
  });

  server.tool('atelier_read', 'Read one item: its note, files, links and what it gave in former films.', { id }, ({ id }) => ask(at(id)));

  server.tool('atelier_save', 'Keep something worth reusing, made general (texts, colours and durations as props). Without id: a new item. With id: a better version of it; the former stays in versions/. Write [[id]] in the note to link related items. A component is <id>.tsx, whose default export takes { t } (seconds in the scene) and its settings, with reglages.json, which documents each one: { "titre": { "type": "texte", "role": "what it changes", "requis": true, "exemple": "…" }, "taille": { "type": "nombre", "role": "…", "defaut": 120, "min": 40 } }. Types: texte, nombre, seconde, couleur, oui-non, image, video, choix (choix: []), liste (de: {}), objet (champs: {}), element, libre. A sound or a picture needs its licence and origin: only keep what may be reused.', {
    kind, name: z.string().min(1).max(60), summary: z.string().min(10).max(300).describe('What it does and when to use it'),
    id: id.optional().describe('Item to improve'), words: z.array(z.string()).max(20).optional().describe('Words someone would search'),
    needs: z.array(z.string()).max(20).optional().describe('Ids of items copied with it'),
    note: z.string().max(40_000).optional().describe('Markdown: how to use it, props, limits, [[links]]'),
    files: z.array(z.object({ path: z.string().min(1), content: z.string().optional(), from: z.string().optional().describe('Full path of a file of a project, to copy it') })).max(60).optional(),
    conditions: z.string().max(400).optional().describe('When to use it'), limits: z.string().max(400).optional().describe('What it does badly, or never tried'),
    proof: z.string().max(400).optional().describe('What was seen or measured, where and when. Never a guess: without a proof it stays a try'),
    licence: z.string().optional(), origin: z.string().optional().describe('Page it comes from'), project: z.string().optional(),
  }, ({ note, ...rest }) => ask('/api/atelier', 'POST', { ...rest, body: note ?? '' }));

  server.tool('atelier_use', 'Copy items and all they need into a project, under atelier/<id>/. Returns all it takes to use them: `scene`, written in the MDE language and ready to put in film.mdsl (silent: to make it speak, write `voiceover "…"` in place of `narrationMode silent`), and `settings` for a component; `note`, `import` and `offers` (each function with what it takes) for a script. Never open the code to use it. The copy belongs to the project: change it freely.', {
    id: id.optional(), ids: z.array(id).max(12).optional().describe('Several items at once'),
    project_id: z.string().min(1).describe('Id of the project, or full path of its folder'),
  }, async ({ id: one, ids, project_id }) => {
    const wanted = [...new Set([...(one ? [one] : []), ...(ids ?? [])])];
    if (!wanted.length) return reply({ ok: false, error: 'Give id or ids' }, true);
    try {
      const all = [];
      for (const reqId of wanted) all.push(await take(reqId, project_id));
      return reply(wanted.length === 1 ? all[0] : deduplicateTakenItems(wanted, all));
    } catch (e) {
      return reply({ ok: false, error: String(e instanceof Error ? e.message : e) }, true);
    }
  });

  const feedbackItem = z.object({
    id,
    good: z.boolean(),
    note: z.string().max(1000).optional(),
    project: z.string().optional(),
  });

  server.tool('atelier_feedback', 'After watching the render: did item(s) serve the film well? Pass either a single { id, good, note, project } or a batch { items: [{ id, good, note, project }, ...] }.', {
    id: id.optional(),
    good: z.boolean().optional(),
    note: z.string().max(1000).optional(),
    project: z.string().optional(),
    items: z.array(feedbackItem).min(1).max(30).optional(),
  }, async ({ id: singleId, good, note, project, items }) => {
    const batch = items?.length
      ? items.map((it) => ({ ...it, project: it.project ?? project }))
      : singleId && typeof good === 'boolean'
        ? [{ id: singleId, good, note, project }]
        : [];
    if (!batch.length) return reply({ ok: false, error: 'Give { id, good } or { items: [...] }' }, true);

    const results: { ok: boolean; id: string; state?: string; error?: string }[] = [];
    const ratedByProject = new Map<string, string[]>();
    let hasError = false;
    for (const item of batch) {
      try {
        const card = await apiRequest<{ state?: string }>(`${at(item.id)}/feedback`, {
          method: 'POST',
          body: JSON.stringify({ good: item.good, note: item.note, project: item.project }),
        });
        results.push({ ok: true, id: item.id, ...(card?.state ? { state: card.state } : {}) });
        if (item.project) {
          const list = ratedByProject.get(item.project) ?? [];
          if (!list.includes(item.id)) list.push(item.id);
          ratedByProject.set(item.project, list);
        }
      } catch (e) {
        hasError = true;
        results.push({ ok: false, id: item.id, error: e instanceof Error ? e.message : String(e) });
      }
    }

    for (const [proj, idsToRecord] of ratedByProject.entries()) {
      try {
        const root = await folderOf(proj);
        const file = path.join(root, 'tmp', 'atelier-feedback.json');
        const rated = fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')) as string[] : [];
        const merged = [...new Set([...rated, ...idsToRecord])];
        fs.mkdirSync(path.dirname(file), { recursive: true });
        fs.writeFileSync(file, JSON.stringify(merged));
      } catch { /* Recording deduplication is best-effort. */ }
    }

    return items?.length
      ? reply({ ok: !hasError, results }, hasError)
      : reply(results[0], hasError);
  });

  server.tool('atelier_tidy', 'Without id: what deserves a decision (duplicates, near items, disappointing, never used, broken links). Changes nothing. With id: put an item in the archive, or bring it back with archive false. Nothing is ever deleted.', {
    id: id.optional(), archive: z.boolean().optional(), note: z.string().max(1000).optional(),
  }, ({ id, archive, note }) => (id ? ask(`${at(id)}/archive`, 'POST', { archive: archive ?? true, note }) : ask('/api/atelier/tidy')));
}
