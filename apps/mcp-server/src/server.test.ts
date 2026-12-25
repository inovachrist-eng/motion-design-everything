import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { compactJson, paginate } from './client.ts';
import { createMotionStudioMcpServer } from './index.ts';
import { loadSkillContent, loadSkillRegistry } from './skills-loader.ts';

describe('Motion Studio MCP Server helpers', () => {
  it('paginates lists with strict bounds', () => {
    const items = Array.from({ length: 50 }, (_, i) => i);
    const page = paginate(items, 10, 5);
    expect(page.total).toBe(50);
    expect(page.items).toHaveLength(10);
    expect(page.items[0]).toBe(5);
  });

  it('produces compact single-line JSON without whitespace bloat', () => {
    const out = compactJson({ id: '1', ok: true });
    expect(out).toBe('{"id":"1","ok":true}');
  });

  it('loads the skill registry and resolves individual skills on demand', () => {
    const reg = loadSkillRegistry();
    expect(reg.skills.length).toBeGreaterThanOrEqual(14);
    const { entry, content } = loadSkillContent('motion-studio-workflow');
    expect(entry.name).toBe('motion-studio-workflow');
    expect(content).toContain('motion-studio-workflow');
    const art = loadSkillContent('artistique-sdk');
    expect(art.entry.name).toBe('artistique-sdk');
    const doc = loadSkillContent('documentary-director');
    expect(doc.entry.name).toBe('documentary-director');
  });

  it('instantiates MCP server without hardcoded Windows paths', () => {
    const server = createMotionStudioMcpServer();
    expect(server).toBeDefined();
    const src = fs.readFileSync(fileURLToPath(new URL('./index.ts', import.meta.url)), 'utf8');
    expect(src).not.toContain('D:/CODAGE/');
  });
});
