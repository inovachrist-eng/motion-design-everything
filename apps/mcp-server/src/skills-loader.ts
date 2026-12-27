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

export function loadSkillContent(name: string): { entry: SkillRegistryEntry; content: string } {
  const root = resolveRepoRoot();
  const registry = loadSkillRegistry();
  const entry = registry.skills.find((s) => s.name === name);
  if (!entry) {
    throw new Error(`Skill not found: ${name}`);
  }
  const fullPath = path.join(root, entry.path);
  const content = fs.readFileSync(fullPath, 'utf8');
  return { entry, content };
}
