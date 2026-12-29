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
    .split(/\r?\n\r?\n/).filter((p) => !p.startsWith('Without MCP, from the repository')).join('\n\n').trim();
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
    skillChapter('Decide alone'), skillChapter('The vision'), tastes(workspace), skillChapter('What is not negotiable'),
    forMcp(loadSkillContent('mde/film').content),
    skillChapter('Where to find the detail'),
  ].filter(Boolean).join('\n\n');
}

/** Said when a project is made: ten lines, then the page to ask for. */
export function essentialFor(workspace: string): string {
  return [`## The essential
1. One idea per film: what people must feel or understand at the end, in one sentence.
2. The atelier first: \`atelier_use\` returns scenes ready to set. If nothing is close, draw: it is not a failure.
3. One strong picture per scene, never a list. The object of the beginning comes back at the end, changed.
4. Nothing invented: no number, no review, no logo.
5. The whole picture is computed from \`t\`, the second of the scene.
6. \`project_write\`, \`project_preview\`, correct, look again, then \`project_render\`.

Answer in the language of the person, and write the film in the language they ask for.

**Now, only once: get_skill \`mde/methode\`.** It is the whole method and the way to write film.json. For a showreel or a film led by the music, add get_skill \`mde/showreel\`. If the person gives a video of themselves: \`project_prepare_video\`, then get_skill \`mde/video-filmee\`.`, tastes(workspace)].filter(Boolean).join('\n\n');
}

const looked = new Set<string>();
/** The five questions, when the pictures are there: whole at the first look, recalled in a line afterwards. */
export function questionsFor(project: string): string {
  if (looked.has(project)) return 'Look again with the five questions: what is the weakest point now?';
  looked.add(project);
  return skillChapter('Criticise yourself');
}
