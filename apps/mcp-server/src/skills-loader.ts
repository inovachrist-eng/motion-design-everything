import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export interface SkillRegistryEntry {
  name: string;
  status: string;
  version: string;
  path: string;
}

export interface SkillRegistry {
  version: string;
  skills: SkillRegistryEntry[];
}

function resolveRepoRoot(): string {
  return path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
}

export function loadSkillRegistry(): SkillRegistry {
  const root = resolveRepoRoot();
  const raw = fs.readFileSync(path.join(root, '.agents', 'skills', 'registry.json'), 'utf8');
  return JSON.parse(raw) as SkillRegistry;
}

/** `mde` is the skill, `mde/film` one page of its references. */
export function loadSkillContent(asked: string): { entry: SkillRegistryEntry; content: string } {
  const [name, page] = asked.split('/');
  const root = resolveRepoRoot();
  const registry = loadSkillRegistry();
  const entry = registry.skills.find((s) => s.name === name);
  if (!entry) {
    throw new Error(`Skill not found: ${name}`);
  }
  if (page !== undefined && !/^[a-z0-9-]+$/.test(page)) throw new Error(`Page not found: ${asked}`);
  const skill = path.join(root, entry.path);
  const fullPath = page === undefined ? skill : path.join(path.dirname(skill), 'references', `${page}.md`);
  if (!fs.existsSync(fullPath)) throw new Error(`Page not found: ${asked}`);
  const content = fs.readFileSync(fullPath, 'utf8');
  return { entry, content };
}

/** What an AI without the source code can use: a link becomes the page to ask for, and what needs the repository is left out. */
export function forMcp(content: string): string {
  return content
    .replace(/\[([^\]]+)\]\((?:references\/)?([a-z0-9-]+)\.md\)/g, 'get_skill `mde/$2`')
    .split(/\r?\n\r?\n/).filter((p) => !p.startsWith('Sans MCP, depuis le dépôt')).join('\n\n').trim();
}

/** One chapter of the skill, read from the guide itself: improving the guide improves what every AI receives. */
export function skillChapter(title: string): string {
  const { content } = loadSkillContent('mde');
  const chapter = content.split(/\r?\n(?=## )/).find((c) => c.startsWith(`## ${title}`));
  if (!chapter) throw new Error(`Chapter not found in the mde skill: ${title}`);
  return forMcp(chapter);
}

/** The lasting tastes of the person: those of their workspace, else those of the repository. */
function tastes(workspace: string): string {
  const file = [workspace, resolveRepoRoot()].map((d) => path.join(d, 'VISION.md')).find((f) => fs.existsSync(f));
  return file ? fs.readFileSync(file, 'utf8').slice(0, 4000).trim() : '';
}

/** What a good film needs before the first line is written: the method, the tastes, how to make it, where the rest is. */
export function methodFor(workspace: string): string {
  return [
    skillChapter('Décider seul'), skillChapter('La vision'), tastes(workspace), skillChapter('Ce qui ne se négocie pas'),
    forMcp(loadSkillContent('mde/film').content),
    skillChapter('Où trouver le détail'),
  ].filter(Boolean).join('\n\n');
}

/** Said when a project is made: ten lines, then the page to ask for. */
export function essentialFor(workspace: string): string {
  return [`## L'essentiel
1. Une idée par film : ce qu'on doit ressentir ou comprendre à la fin, en une phrase.
2. L'atelier d'abord : \`atelier_use\` rend des scènes prêtes à régler. Si rien n'est proche, dessine : ce n'est pas un échec.
3. Une image forte par scène, jamais une liste. L'objet du début revient à la fin, changé.
4. Rien d'inventé : ni chiffre, ni avis, ni logo.
5. Toute l'image se calcule depuis \`t\`, la seconde de la scène.
6. \`project_write\`, \`project_preview\`, corriger, regarder encore, puis \`project_render\`.

**Maintenant, une seule fois : get_skill \`mde/methode\`.** C'est la méthode entière et la façon d'écrire film.json. Pour un showreel ou un film mené par la musique, ajoute get_skill \`mde/showreel\`. Si la personne donne une vidéo d'elle : \`project_prepare_video\`, puis get_skill \`mde/video-filmee\`.`, tastes(workspace)].filter(Boolean).join('\n\n');
}

const looked = new Set<string>();
/** The five questions, when the pictures are there: whole at the first look, recalled in a line afterwards. */
export function questionsFor(project: string): string {
  if (looked.has(project)) return 'Regarde de nouveau avec les cinq questions : quel est maintenant le point le plus faible ?';
  looked.add(project);
  return skillChapter('Se critiquer');
}
