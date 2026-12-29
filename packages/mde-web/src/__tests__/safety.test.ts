import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import zlib from 'node:zlib';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { openGuardedBrowser } from '../guarded-browser.ts';
import { readPage } from '../read.ts';
import { isPublicIp, parsePublicUrl, publicAddresses, safeFetch } from '../safe-fetch.ts';
import { openWorld } from './world.ts';

let w: Awaited<ReturnType<typeof openWorld>>;
let dir: string;
const html = (body: string) => (_q: unknown, r: import('node:http').ServerResponse) => { r.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }); r.end(body); };
const long = 'Une phrase assez longue pour compter comme un article. '.repeat(12);
beforeAll(async () => {
  dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-web-'));
  const go = (to: () => string) => (_q: unknown, r: import('node:http').ServerResponse) => { r.writeHead(302, { location: to() }); r.end(); };
  w = await openWorld({
    '/ok': (_q, r) => r.end('bonjour'),
    '/busy-once': (_q, r) => { if (w.seen.filter((s) => s.url === '/busy-once').length > 1) return void r.end('enfin'); r.writeHead(429, { 'retry-after': '0' }); r.end(); }, '/busy': (_q, r) => { r.writeHead(503, { 'retry-after': '600' }); r.end(); },
    '/to-secret': go(() => w.at('/admin', 'intranet.test')), '/to-ip': go(() => w.at('/admin', '127.0.0.1')), '/to-file': go(() => 'file:///C:/Windows/win.ini'), '/to-other': go(() => w.at('/ok', 'other.test')), '/loop': go(() => '/loop'),
    '/declared': (_q, r) => { r.writeHead(200, { 'content-length': '5000000' }); r.end(Buffer.alloc(5_000_000)); },
    '/endless': (_q, r) => { const t = setInterval(() => r.write(Buffer.alloc(100_000)), 1); r.on('close', () => clearInterval(t)); },
    '/bomb': (_q, r) => { r.writeHead(200, { 'content-encoding': 'gzip' }); r.end(zlib.gzipSync(Buffer.alloc(20_000_000))); },
    '/slow': (_q, r) => { r.write('a'); },
    '/article': html(`<title>Titre</title><meta property="article:published_time" content="2026-05-04"><nav>MENU</nav><article><h1>Le sujet</h1><p>${long}</p><a href="https://source.example/etude">Étude</a><script>document.body.innerHTML='PIRATE'</script></article><footer>PIED</footer>`),
    '/drawn': html(`<div id="a"></div><script>document.getElementById('a').textContent=${JSON.stringify(long)};for (const u of ['http://intranet.test:'+location.port+'/x','http://127.0.0.1:'+location.port+'/y','http://localhost:'+location.port+'/z','/to-secret']) { fetch(u,{mode:'no-cors'}).catch(()=>{}); new Image().src=u; }</script>`),
    '/photo': (_q, r) => { r.writeHead(200, { 'content-type': 'image/png' }); r.end('x'); },
  });
});
afterAll(() => { w.close(); fs.rmSync(dir, { recursive: true, force: true }); });
const get = (p: string, host?: string, more = {}) => safeFetch(w.at(p, host), { maxBytes: 1_000_000, guard: w.guard, ...more });

describe('the door to the Internet', () => {
  it('tells public addresses from private ones, however they are written', () => {
    for (const ip of ['8.8.8.8', '1.1.1.1', '2606:4700:4700::1111']) expect(isPublicIp(ip), ip).toBe(true);
    for (const ip of ['127.0.0.1', '10.1.2.3', '172.31.0.1', '192.168.1.1', '169.254.169.254', '100.64.0.1', '0.0.0.0', '198.18.0.1', '224.0.0.1', '255.255.255.255', '::', '::1', '::ffff:127.0.0.1', '::ffff:7f00:1', '64:ff9b::7f00:1', '2002:7f00:1::', '2001:db8::1', 'fc00::1', 'fd12::1', 'fe80::1%eth0', 'ff02::1', '', 'abc']) expect(isPublicIp(ip), ip).toBe(false);
  });
  it('refuses strange addresses before any request', async () => {
    for (const u of ['file:///C:/Windows/win.ini', 'ftp://site.fr/a', 'data:text/html,a', 'http://localhost/', 'http://a.localhost/', 'http://nas.local/', 'http://user:pass@site.fr/', 'http://site.fr:22/', 'pas une adresse']) expect(() => parsePublicUrl(u), u).toThrow(/SSRF blocked/);
    // The same private address, written in ways that try to hide it.
    for (const u of ['http://127.0.0.1/', 'http://2130706433/', 'http://0x7f.1/', 'http://0177.0.0.1/', 'http://[::1]/', 'http://[::ffff:127.0.0.1]/']) await expect(publicAddresses(parsePublicUrl(u).hostname), u).rejects.toThrow(/SSRF blocked/);
  });
  it('never reaches a private machine, by its name, by a redirect or by a second DNS answer', async () => {
    expect((await get('/ok')).body.toString()).toBe('bonjour');
    await expect(get('/admin', 'intranet.test')).rejects.toThrow(/private/);
    await expect(get('/ok', 'mixed.test')).rejects.toThrow(/private/);
    for (const p of ['/to-secret', '/to-ip', '/to-file']) await expect(get(p), p).rejects.toThrow(/SSRF blocked/);
    await expect(get('/loop')).rejects.toThrow(/Too many redirects/);
    let asked = 0;
    const guard = { ...w.guard, resolve: async () => [asked++ === 0 ? '127.0.0.2' : '127.0.0.1'] };
    expect((await get('/ok', 'site.test', { guard })).body.toString()).toBe('bonjour');
    expect(asked).toBe(1);
    expect(w.secrets).toEqual([]);
  });
  it('asks a busy site again, and never waits for one that needs minutes', async () => {
    expect((await get('/busy-once')).body.toString()).toBe('enfin');
    await expect(get('/busy')).rejects.toThrow(/is busy/);
    expect(w.seen.filter((s) => s.url === '/busy')).toHaveLength(1);
  });
  it('gives a key only to the site it was made for', async () => {
    w.seen.length = 0;
    await get('/to-other', undefined, { headers: { authorization: 'cle' } });
    expect(w.seen.map((s) => [s.url, s.headers.authorization])).toEqual([['/to-other', 'cle'], ['/ok', undefined]]);
  });
  it('stops at the size limit and leaves nothing behind', async () => {
    for (const p of ['/declared', '/endless', '/bomb']) {
      const file = path.join(dir, `${p.slice(1)}.part`);
      await expect(get(p, undefined, { file }), p).rejects.toThrow(/Too big/);
      expect(fs.existsSync(file), p).toBe(false);
    }
    await expect(get('/slow', undefined, { timeoutMs: 400 })).rejects.toThrow(/Too slow/);
  });
});

describe('reading pages', () => {
  it('keeps the article, without menus, and does not run its scripts', async () => {
    const p = await readPage(w.at('/article'), { guard: w.guard, links: true, maxChars: 100 });
    expect(p).toMatchObject({ title: 'Titre', published: '2026-05-04', start: 0, next: 100, links: [{ text: 'Étude', url: 'https://source.example/etude' }] });
    expect(p.text).toMatch(/^Le sujet/);
    const rest = await readPage(w.at('/article'), { guard: w.guard, start: 100 });
    expect(p.text + rest.text).not.toMatch(/MENU|PIED|PIRATE/);
    expect(rest.next).toBeUndefined();
    await expect(readPage(w.at('/photo'), { guard: w.guard })).rejects.toThrow(/Not a page/);
  }, 60_000);
  it('draws a page made by scripts, which cannot reach this computer either', async () => {
    w.secrets.length = 0;
    expect((await readPage(w.at('/drawn'), { guard: w.guard })).text).toContain('Une phrase assez longue');
    expect(w.secrets).toEqual([]);
    const chrome = await openGuardedBrowser({ guard: w.guard });
    try {
      const page = await chrome.browser.newPage();
      for (const u of [w.at('/admin', '127.0.0.1'), w.at('/admin', 'localhost'), w.at('/to-secret')]) await page.goto(u).catch(() => undefined);
    } finally { await chrome.close(); }
    expect(w.secrets).toEqual([]);
  }, 60_000);
});
