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

/** Truncates markdown at a safe boundary without slicing mid-tag or leaving unclosed fenced code blocks. */
export function safeTruncateMarkdown(text: string, maxChars: number): string {
  const trimmed = text.trim();
  if (trimmed.length <= maxChars) return trimmed;
  let slice = trimmed.slice(0, maxChars);

  // Drop trailing partial line if not ending at a newline.
  const lastNl = slice.lastIndexOf('\n');
  if (lastNl > 0) slice = slice.slice(0, lastNl);

  // If a fenced code block is left open (odd number of fence lines), trim back before the opening fence.
  const fenceLines: number[] = [];
  let pos = 0;
  for (const line of slice.split(/\r?\n/)) {
    if (/^\s*```/.test(line)) fenceLines.push(pos);
    pos += line.length + 1;
  }
  if (fenceLines.length % 2 === 1) {
    slice = slice.slice(0, fenceLines[fenceLines.length - 1]!).trimEnd();
  }

  // If an XML-like tag (e.g. <gotchas>...</gotchas>) is left unclosed, trim back before its opening tag.
  const openTags: { name: string; index: number }[] = [];
  const tagRe = /<(\/?)([a-zA-Z][a-zA-Z0-9_-]*)(?:\s[^>]*)?(\/?)>/g;
  let m: RegExpExecArray | null;
  while ((m = tagRe.exec(slice)) !== null) {
    const [, closing, name, selfClosing] = m;
    if (selfClosing === '/') continue;
    if (closing === '/') {
      for (let i = openTags.length - 1; i >= 0; i--) {
        if (openTags[i]!.name.toLowerCase() === name!.toLowerCase()) {
          openTags.splice(i, 1);
          break;
        }
      }
    } else {
      openTags.push({ name: name!, index: m.index });
    }
  }
  if (openTags.length > 0) {
    slice = slice.slice(0, openTags[0]!.index).trimEnd();
  }

  // Also drop a dangling partial tag like `<got` at the very end.
  const partialTag = slice.lastIndexOf('<');
  if (partialTag > slice.lastIndexOf('>')) {
    slice = slice.slice(0, partialTag).trimEnd();
  }

  return slice.trim();
}

/** The lasting tastes of the person: those of their workspace, else those of the repository. */
function tastes(workspace: string): string {
  const file = [workspace, resolveRepoRoot()].map((d) => path.join(d, 'VISION.md')).find((f) => fs.existsSync(f));
  return file ? safeTruncateMarkdown(fs.readFileSync(file, 'utf8'), 4000) : '';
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

**Now, only once: get_skill \`mde/methode\`.** It is the whole method and the way to write film.mdsl. For a showreel or a film led by the music, add get_skill \`mde/showreel\`. If the person gives a video of themselves: \`project_prepare_video\`, then get_skill \`mde/video-filmee\`.`, tastes(workspace)].filter(Boolean).join('\n\n');
}

const looked = new Set<string>();
/** The five questions, when the pictures are there: whole at the first look, recalled in a line afterwards. */
export function questionsFor(project: string): string {
  if (looked.has(project)) return 'Look again with the five questions: what is the weakest point now?';
  looked.add(project);
  return skillChapter('Criticise yourself');
}
