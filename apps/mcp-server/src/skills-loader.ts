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
  if (page !== undefined && !/^[a-z-]+$/.test(page)) throw new Error(`Page not found: ${asked}`);
  const skill = path.join(root, entry.path);
  const fullPath = page === undefined ? skill : path.join(path.dirname(skill), 'references', `${page}.md`);
  if (!fs.existsSync(fullPath)) throw new Error(`Page not found: ${asked}`);
  const content = fs.readFileSync(fullPath, 'utf8');
  return { entry, content };
}
