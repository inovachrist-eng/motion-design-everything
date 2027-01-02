import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { InMemoryTransport } from '@modelcontextprotocol/sdk/inMemory.js';
import { describe, expect, it } from 'vitest';
import { compactJson, paginate } from './client.ts';
import { UNLOCK_KEEP_MS } from './families.ts';
import { createMotionStudioMcpServer } from './index.ts';
import { loadSkillContent, loadSkillRegistry } from './skills-loader.ts';
import { fetchStudioPresets } from './workspace-tools.ts';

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
    expect(reg.skills.map((s) => s.name)).toEqual(['mde', 'logiciel-motion-studio', 'artistique-sdk']);
    for (const s of reg.skills) expect(loadSkillContent(s.name).content, s.name).toContain(`name: ${s.name}`);
    const { entry, content } = loadSkillContent('mde');
    expect(entry.name).toBe('mde');
    expect(content).toContain('mde');
    const art = loadSkillContent('artistique-sdk');
    expect(art.entry.name).toBe('artistique-sdk');
  });

  it('instantiates MCP server without hardcoded Windows paths', () => {
    const server = createMotionStudioMcpServer();
    expect(server).toBeDefined();
    const src = fs.readFileSync(fileURLToPath(new URL('./index.ts', import.meta.url)), 'utf8');
    expect(src).not.toContain('D:/CODAGE/');
  });

  it('keeps the other tools one call away in light mode', async () => {
    process.env.MDE_OUTILS = 'film';
    // The families opened here are written in a data folder of the test, never in the person's.
    const data = fs.mkdtempSync(path.join(os.tmpdir(), 'mcp-familles-'));
    const before = process.env.MOTION_STUDIO_DATA_DIR;
    process.env.MOTION_STUDIO_DATA_DIR = data;
    try {
      const server = createMotionStudioMcpServer();
      const client = new Client({ name: 'test', version: '1.0.0' });
      const [a, b] = InMemoryTransport.createLinkedPair();
      await Promise.all([server.connect(a), client.connect(b)]);
      const names = async () => (await client.listTools()).tools.map((t) => t.name);
      const listed = (await client.listTools()).tools;
      const few = listed.map((t) => t.name);
      // Each one is paid at every question. Keep light-mode count and serialized overhead tightly bounded.
      expect(few.length).toBeLessThanOrEqual(34);
      const lightSummary = listed.map((t) => ({
        name: t.name,
        description: t.description ?? '',
        params: Object.keys((t.inputSchema as { properties?: Record<string, unknown> })?.properties ?? {}),
      }));
      const lightBudgetChars = JSON.stringify(lightSummary).length;
      expect(lightBudgetChars, `light-mode tool summary bytes=${lightBudgetChars}`).toBeLessThanOrEqual(8200);
      expect(few).toEqual(expect.arrayContaining(['project_list', 'project_get', 'project_open', 'project_geo', 'studio_presets']));
      expect(few).toEqual(expect.arrayContaining(['project_create', 'atelier_use', 'check_sound', 'check_film_sound', 'preview_audio', 'remux_audio', 'audit_mp4_output', 'search_icons', 'sound_find', 'sound_keep', 'more_tools']));
      const say = async (args: Record<string, unknown>) => JSON.parse(((await client.callTool({ name: 'more_tools', arguments: args })).content as { text: string }[])[0]!.text);
      const families = await say({}) as Record<string, string[]>;
      const firstFamily = Object.keys(families)[0]!;
      const added = await say({ family: firstFamily }) as { added: string[]; schemas: Record<string, { description: string; params: Record<string, string> }> };
      expect(added.added.length).toBeGreaterThan(0);
      expect(added.schemas[added.added[0]!]).toBeDefined();
      expect(typeof added.schemas[added.added[0]!].description).toBe('string');
      for (const family of Object.keys(families).slice(1)) await say({ family });
      expect((await names()).length).toBeGreaterThanOrEqual(73);
      await client.close();

      // Opened families survive a restart of the server, as long as the work lasts…
      const again = async () => {
        const s2 = createMotionStudioMcpServer();
        const c2 = new Client({ name: 'test', version: '1.0.0' });
        const [x, y] = InMemoryTransport.createLinkedPair();
        await Promise.all([s2.connect(x), c2.connect(y)]);
        const n = (await c2.listTools()).tools.length;
        await c2.close();
        return n;
      };
      expect(await again()).toBeGreaterThanOrEqual(73);
      // …then the light mode comes back by itself.
      const file = path.join(data, 'mcp-families.json');
      const old = Date.now() - UNLOCK_KEEP_MS - 1000;
      fs.writeFileSync(file, JSON.stringify(Object.fromEntries(Object.keys(families).map((f) => [f, old]))));
      expect(await again()).toBeLessThanOrEqual(34);
      // The list without times of 0.7.6 opens nothing.
      fs.writeFileSync(file, JSON.stringify(Object.keys(families)));
      expect(await again()).toBeLessThanOrEqual(34);
      // Future timestamps (clock skew) open nothing.
      const future = Date.now() + 60_000;
      fs.writeFileSync(file, JSON.stringify(Object.fromEntries(Object.keys(families).map((f) => [f, future]))));
      expect(await again()).toBeLessThanOrEqual(34);

      // Unlocking a second family preserves the first family's original timestamp and prunes future/expired entries.
      const familyKeys = Object.keys(families);
      const famA = familyKeys[0]!;
      const famB = familyKeys[1]!;
      const earlier = Date.now() - 60_000;
      fs.writeFileSync(file, JSON.stringify({
        [famA]: earlier,
        FutureSkew: future,
        ExpiredFamily: old,
      }));
      const s3 = createMotionStudioMcpServer();
      const c3 = new Client({ name: 'test', version: '1.0.0' });
      const [m, n] = InMemoryTransport.createLinkedPair();
      await Promise.all([s3.connect(m), c3.connect(n)]);
      const beforeUnlock = Date.now();
      await c3.callTool({ name: 'more_tools', arguments: { family: famB } });
      await c3.close();
      const persisted = JSON.parse(fs.readFileSync(file, 'utf8')) as Record<string, number>;
      expect(persisted[famA]).toBe(earlier);
      expect(persisted[famB]).toBeGreaterThanOrEqual(beforeUnlock);
      expect(persisted.FutureSkew).toBeUndefined();
      expect(persisted.ExpiredFamily).toBeUndefined();
    } finally {
      delete process.env.MDE_OUTILS;
      if (before === undefined) delete process.env.MOTION_STUDIO_DATA_DIR; else process.env.MOTION_STUDIO_DATA_DIR = before;
      fs.rmSync(data, { recursive: true, force: true });
    }
  }, 30_000);

  it('offers the long-film engine, and refuses a broken film with its reason', async () => {
    const server = createMotionStudioMcpServer();
    const client = new Client({ name: 'test', version: '1.0.0' });
    const [a, b] = InMemoryTransport.createLinkedPair();
    await Promise.all([server.connect(a), client.connect(b)]);
    const call = async (name: string, args: object) => JSON.parse(((await client.callTool({ name, arguments: args as Record<string, unknown> })).content as { text: string }[])[0]!.text);
    // An AI sees first which tools are for a film. None is left without a family.
    const { tools } = await client.listTools();
    expect(tools.length).toBeGreaterThanOrEqual(72);
    for (const t of tools) expect(t.description, t.name).toMatch(/^\[[A-Z][^\]]+\] /);
    expect(tools.filter((t) => t.description!.startsWith('[Film] ')).map((t) => t.name)).toEqual(expect.arrayContaining(['project_create', 'project_preview', 'project_share', 'project_export']));
    const list = await call('film_elements', {});
    expect(list.kinds).toContain('donut');
    expect(list.transitions).toHaveLength(8);
    expect(list.solidIcons).toContain('landmark');
    expect((await call('film_check', { project_path: 'no-such-film.mdsl' })).ok).toBe(false);
    // A film in JSON is refused by every tool that reads one, with the reason.
    for (const [name, args] of [['film_check', { project_path: 'old/film.json' }], ['validate_mde', { mde_path: 'old/film.json' }]] as const) {
      const said = ((await client.callTool({ name, arguments: args })).content as { text: string }[])[0]!.text;
      expect(said, name).toMatch(/JSON is no longer accepted/);
    }
    expect((await call('film_status', { job_id: 'ghost' })).ok).toBe(false);
    // The Internet tools refuse this computer, and only download what a catalogue vouches for.
    expect((await call('read_webpage', { url: 'http://127.0.0.1/' })).error).toMatch(/SSRF blocked/);
    expect((await call('download_media', { id: 'https://site.fr/photo.jpg', out_dir: 'tmp' })).error).toMatch(/Unknown media id/);
    await client.close();
  }, 30_000);

  it('fetches compact studio presets for brands and catalog assets', async () => {
    const brands = await fetchStudioPresets(
      { kind: 'brands', query: 'tech', limit: 25 },
      async (route) => {
        expect(route).toBe('/api/brands');
        return [
          { id: 'tech-dark', name: 'Tech Dark', description: 'Dark dev look', theme: 'dark', palette: { primary: '#fff' }, typography: { heading: 'Inter' }, motion: 'snappy', builtin: true },
          { id: 'editorial-light', name: 'Editorial Light', description: 'Print style', theme: 'light', palette: { primary: '#000' }, typography: { heading: 'Georgia' }, motion: 'editorial', builtin: true },
        ] as never;
      },
    );
    expect(brands.kind).toBe('brands');
    expect(brands.total).toBe(1);
    expect(brands.count).toBe(1);
    expect(brands.items[0]).toEqual({
      id: 'tech-dark',
      name: 'Tech Dark',
      theme: 'dark',
      palette: { primary: '#fff' },
      typography: { heading: 'Inter' },
      motion: 'snappy',
    });

    const fonts = await fetchStudioPresets(
      { kind: 'fonts', query: 'inter', limit: 1 },
      async (route) => {
        expect(route).toBe('/api/catalog?kind=fonts&q=inter&limit=1');
        return { items: [{ id: 'inter', family: 'Inter', note: '' }, { id: 'roboto', family: 'Roboto' }] } as never;
      },
    );
    expect(fonts).toEqual({
      kind: 'fonts',
      count: 1,
      total: 1,
      items: [{ id: 'inter', family: 'Inter' }],
    });
  });
});
