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

/** One chapter of the skill, read from the guide itself: improving the guide improves what every AI receives. */
export function skillChapter(title: string): string {
  const { content } = loadSkillContent('mde');
  const chapter = content.split(/\r?\n(?=## )/).find((c) => c.startsWith(`## ${title}`));
  if (!chapter) throw new Error(`Chapter not found in the mde skill: ${title}`);
  // A link to a file means nothing through MCP: the page is asked by its name.
  return chapter.replace(/\[([^\]]+)\]\(references\/([a-z0-9-]+)\.md\)/g, 'get_skill `mde/$2`').trim();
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
    loadSkillContent('mde/film').content.replace(/\[([a-z0-9-]+)\.md\]\(\1\.md\)/g, 'get_skill `mde/$1`').trim(),
    skillChapter('Où trouver le détail'),
  ].filter(Boolean).join('\n\n');
}

const looked = new Set<string>();
/** The five questions, when the pictures are there: whole at the first look, recalled in a line afterwards. */
export function questionsFor(project: string): string {
  if (looked.has(project)) return 'Regarde de nouveau avec les cinq questions : quel est maintenant le point le plus faible ?';
  looked.add(project);
  return skillChapter('Se critiquer');
}
