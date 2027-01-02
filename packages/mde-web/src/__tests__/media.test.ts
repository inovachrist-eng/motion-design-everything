import { execFileSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { mediaManifestSchema } from '../../../mde-core/src/schema.ts';
import { downloadMedia, freeLicense, searchMedia, sniff } from '../media.ts';
import { searchWeb } from '../search.ts';
import { openWorld } from './world.ts';

// Only the catalogues are played: the files come through the real door, from a real server.
const catalogue = vi.hoisted(() => ({ answer: (_url: URL): unknown => ({}), asked: [] as { url: URL; headers?: Record<string, string> }[] }));
vi.mock('../safe-fetch.ts', async (original) => ({ ...(await original<typeof import('../safe-fetch.ts')>()), fetchJson: async (url: string | URL, headers?: Record<string, string>) => { catalogue.asked.push({ url: new URL(url), ...(headers ? { headers } : {}) }); return catalogue.answer(new URL(url)); } }));

let w: Awaited<ReturnType<typeof openWorld>>;
let dir: string;
let photo: Buffer;
const commons = (file: string, license = 'CC BY-SA 4.0', artist = '<a href="#">Aïko</a>', more = {}) => ({ query: { pages: [{ title: 'File:Rue de Tōkyō.jpg', imageinfo: [{ url: w.at(file), descriptionurl: 'https://commons.wikimedia.org/wiki/File:Rue.jpg', size: 9000, width: 1600, height: 900, mime: 'image/jpeg', extmetadata: { LicenseShortName: { value: license }, Artist: { value: artist } }, ...more }] }] } });
const save = (name: string, id = 'commons:File:Rue.jpg') => downloadMedia(id, { outDir: dir, name, guard: w.guard });
beforeAll(async () => {
  dir = fs.mkdtempSync(path.join(os.tmpdir(), 'mde-media-'));
  execFileSync('ffmpeg', ['-v', 'error', '-f', 'lavfi', '-i', 'testsrc=s=1600x900:d=1', '-frames:v', '1', path.join(dir, 'source.jpg')]);
  photo = fs.readFileSync(path.join(dir, 'source.jpg'));
  w = await openWorld({ '/rue.jpg': (_q, r) => r.end(photo), '/faux.jpg': (_q, r) => { r.writeHead(200, { 'content-type': 'image/jpeg' }); r.end('<html>erreur</html>'); }, '/coupe.jpg': (_q, r) => r.end(photo.subarray(0, 12)), '/moitie.jpg': (_q, r) => r.end(photo.subarray(0, photo.length >> 1)) });
});
afterAll(() => { w.close(); fs.rmSync(dir, { recursive: true, force: true }); });
beforeEach(() => { catalogue.asked.length = 0; vi.unstubAllEnvs(); vi.stubEnv('PEXELS_API_KEY', ''); vi.stubEnv('BRAVE_SEARCH_API_KEY', ''); });

describe('free media', () => {
  it('accepts only licences a published film can use', () => {
    expect(['CC0', 'Public domain', 'PD-US', 'CC BY 2.0', 'CC BY-SA 3.0', 'cc-by-sa-4.0', 'CC BY 3.0 fr'].map(freeLicense)).toEqual(['CC0', 'Public domain', 'Public domain', 'CC BY 2.0', 'CC BY-SA 3.0', 'CC BY-SA 4.0', 'CC BY 3.0']);
    for (const s of ['CC BY-NC 4.0', 'CC BY-NC-SA 2.0', 'CC BY-ND 4.0', 'GFDL', 'Fair use', 'All rights reserved', '', undefined]) expect(freeLicense(s), s).toBeUndefined();
  });
  it('asks another catalogue when the one that was named is busy', async () => {
    catalogue.answer = (u) => { if (u.hostname.includes('wikimedia')) throw new Error('commons is busy'); return { results: [] }; };
    const r = await searchMedia('mer', { source: 'commons' });
    expect(r.problems).toEqual(['commons: commons is busy']);
    expect(catalogue.asked.map((a) => a.url.hostname)).toEqual(['commons.wikimedia.org', 'api.openverse.org']);
  });
  it('brings back the file with a card that the film engine refuses until someone has looked', async () => {
    catalogue.answer = () => commons('/rue.jpg');
    const d = await save('Rue vide !');
    expect(d).toMatchObject({ file: path.join(dir, 'rue-vide.jpg'), width: 1600, height: 900, license: 'CC BY-SA 4.0', attribution: 'Photo : Aïko, Wikimedia Commons, CC BY-SA 4.0' });
    const card = JSON.parse(fs.readFileSync(d.card, 'utf8'));
    expect(card.sha256).toBe(crypto.createHash('sha256').update(photo).digest('hex'));
    expect(card.sha256).toBe(crypto.createHash('sha256').update(fs.readFileSync(d.file)).digest('hex'));
    expect(mediaManifestSchema.safeParse(card).success).toBe(false);
    expect(mediaManifestSchema.safeParse({ ...card, subjects: ['rue'], checkedBy: 'vision-model', burnedInText: false, logo: false, identifiablePeople: false }).success).toBe(true);
    await expect(save('rue-vide')).rejects.toThrow(/already exists/);
  });
  it('refuses a closed licence, an unknown author, a false or cut file, a private address, and leaves nothing', async () => {
    const before = fs.readdirSync(dir);
    for (const [answer, why] of [
      [() => commons('/rue.jpg', 'CC BY-NC 4.0'), /licence/], [() => commons('/rue.jpg', 'CC BY 4.0', ''), /licence/], [() => ({ query: { pages: [{ title: 'File:Rien.jpg' }] } }), /not found/],
      [() => commons('/faux.jpg'), /not an image/], [() => commons('/coupe.jpg'), /cannot be opened|empty/], [() => commons('/moitie.jpg'), /damaged/], [() => commons('', undefined, undefined, { size: 90e6 }), /Too big/],
      [() => commons('', undefined, undefined, { url: w.at('/rue.jpg', 'intranet.test') }), /SSRF blocked/],
    ] as const) { catalogue.answer = answer; await expect(save('essai')).rejects.toThrow(why); }
    for (const id of ['https://site.test/a.jpg', 'openverse:image:../../x', 'pexels:photo:1/2']) await expect(save('essai', id), id).rejects.toThrow(/Unknown media id/);
    expect(fs.readdirSync(dir)).toEqual(before);
    expect(w.secrets).toEqual([]);
  });
  it('mixes the catalogues, and says when one of them does not answer', async () => {
    const flickr = { results: [{ id: 'a1', title: 'Rue', creator: 'Bo', license: 'by', license_version: '2.0', foreign_landing_url: 'https://www.flickr.com/p/1', url: 'https://live.staticflickr.com/1.jpg', width: 1200, height: 800 }, { id: 'a2', creator: 'Bo', license: 'by-nc', license_version: '2.0', foreign_landing_url: 'https://www.flickr.com/p/2', url: 'x', width: 1200, height: 800 }] };
    catalogue.answer = (u) => { if (u.hostname === 'commons.wikimedia.org') throw new Error('occupé'); return flickr; };
    const r = await searchMedia('rue');
    expect(r.items.map((i) => [i.id, i.license])).toEqual([['openverse:image:a1', 'CC BY 2.0']]);
    expect(r.items[0]).not.toHaveProperty('file');
    expect(r.problems).toEqual(['commons: occupé']);
  });
  it('uses the keys of the environment, and asks for them when they are missing', async () => {
    await expect(searchMedia('mer', { source: 'pexels' })).resolves.toMatchObject({ items: [], problems: [expect.stringContaining('PEXELS_API_KEY')] });
    await expect(searchWeb('mer', { source: 'brave' })).rejects.toThrow(/BRAVE_SEARCH_API_KEY/);
    vi.stubEnv('PEXELS_API_KEY', 'k1');
    vi.stubEnv('BRAVE_SEARCH_API_KEY', 'k2');
    const file = (width: number) => ({ width, height: width * 9 / 16, link: `https://v/${width}.mp4`, file_type: 'video/mp4' });
    catalogue.answer = (u) => u.hostname === 'api.pexels.com' ? { videos: [{ id: 7, width: 3840, height: 2160, duration: 9, url: 'https://www.pexels.com/video/7', image: 'https://i/7.jpg', user: { name: 'Cy' }, video_files: [file(3840), file(1920), file(640)] }] } : { web: { results: [{ title: 'A <strong>b</strong>', url: 'https://a.fr', description: 'c &amp; d' }] } };
    expect((await searchMedia('mer', { kind: 'video', source: 'pexels' })).items).toMatchObject([{ id: 'pexels:video:7', width: 1920, license: 'Pexels License' }]);
    expect(await searchWeb('mer')).toEqual({ source: 'brave', items: [{ title: 'A b', url: 'https://a.fr', summary: 'c & d' }] });
    expect(catalogue.asked.map((a) => [a.url.hostname, a.headers])).toEqual([['api.pexels.com', { authorization: 'k1' }], ['api.search.brave.com', { 'x-subscription-token': 'k2' }]]);
    expect(catalogue.asked.some((a) => /k1|k2/.test(a.url.href))).toBe(false);
  });
  it('reads the type in the file, and never takes a drawing with code for an image', () => {
    expect(sniff(Buffer.from('<svg onload="x">'))).toBeUndefined();
    expect(sniff(photo)?.ext).toBe('jpg');
  });
});
