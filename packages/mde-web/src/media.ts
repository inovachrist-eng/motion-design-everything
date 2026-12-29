/**
 * Free pictures, videos and sounds. Only from catalogues that state a licence for each file, never from any address:
 * the licence is read again at the source when the file is downloaded, so nobody can make it up.
 */
import { execFile } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { promisify } from 'node:util';
import { fetchJson, safeFetch, type Guard } from './safe-fetch.ts';
import { plainText } from './search.ts';

export type MediaKind = 'image' | 'video' | 'audio';
export type MediaSource = 'commons' | 'openverse' | 'pexels';
export interface MediaItem {
  id: string; kind: MediaKind; title: string; author: string; license: string; licenseUrl?: string; page: string; thumbnail?: string;
  width?: number; height?: number; durationSec?: number; sizeMB?: number;
  /** Rights other than the author's, declared by the source: a trademark, a person… */
  restrictions?: string;
}
type Found = MediaItem & { file: string };
export interface MediaSearch { kind?: MediaKind; source?: MediaSource | undefined; /** Already asked, and silent. */ except?: MediaSource; limit?: number; minWidth?: number; guard?: Guard }

/** The licences a published, monetised, edited film can use. Everything else is refused, unknown ones included. */
export function freeLicense(raw: string | undefined): string | undefined {
  const s = (raw ?? '').trim();
  if (/^(cc0|cc-zero)\b/i.test(s)) return 'CC0';
  if (/^(public domain|pdm?$|pd[- ])/i.test(s)) return 'Public domain';
  const cc = /^cc[ -]by([ -]sa)?[ -](\d\.\d)(?=$|[ ,-])/i.exec(s);
  return cc && !/\b(nc|nd)\b/i.test(s) ? `CC BY${cc[1] ? '-SA' : ''} ${cc[2]}` : undefined;
}
const needsAuthor = (license: string) => license.startsWith('CC BY');
const mb = (bytes: number) => Math.round(bytes / 1e4) / 100;

// ---------------------------------------------------------------- Wikimedia Commons
interface CommonsPage { title: string; index?: number; imageinfo?: { url: string; thumburl?: string; thumbwidth?: number; thumbheight?: number; descriptionurl: string; size: number; width: number; height: number; duration?: number; mime: string; extmetadata?: Record<string, { value: unknown }> }[] }
async function commons(params: Record<string, string>, guard?: Guard): Promise<Found[]> {
  const url = new URL('https://commons.wikimedia.org/w/api.php');
  url.search = String(new URLSearchParams({ action: 'query', format: 'json', formatversion: '2', prop: 'imageinfo', iiprop: 'url|size|mime|extmetadata', iiurlwidth: '330', ...params }));
  const r = await fetchJson<{ query?: { pages?: CommonsPage[] } }>(url, undefined, guard);
  return (r.query?.pages ?? []).sort((a, b) => (a.index ?? 0) - (b.index ?? 0)).flatMap((p) => {
    const i = p.imageinfo?.[0];
    if (!i) return [];
    const kind = /^image\/(jpeg|png|webp)$/.test(i.mime) ? 'image' : /^video\/|^application\/ogg$/.test(i.mime) && i.width > 0 ? 'video' : /^audio\/|^application\/ogg$/.test(i.mime) ? 'audio' : undefined;
    const meta = (k: string) => plainText(String(i.extmetadata?.[k]?.value ?? ''));
    const license = freeLicense(meta('LicenseShortName'));
    const author = meta('Artist').slice(0, 160);
    if (!kind || !license || (needsAuthor(license) && !author)) return [];
    return [{
      id: `commons:${p.title}`, kind, title: p.title.replace(/^File:/, ''), author, license, page: i.descriptionurl, file: i.url, sizeMB: mb(i.size),
      ...(meta('LicenseUrl') ? { licenseUrl: meta('LicenseUrl') } : {}), ...(i.thumburl ? { thumbnail: i.thumburl } : {}),
      ...(i.width ? { width: i.width, height: i.height } : {}), ...(i.duration ? { durationSec: Math.round(i.duration * 10) / 10 } : {}), ...(meta('Restrictions') ? { restrictions: meta('Restrictions') } : {}),
    }];
  });
}

// ---------------------------------------------------------------- Openverse (Flickr, museums, Freesound…)
interface OpenverseItem { id: string; title?: string; creator?: string; license: string; license_version?: string; license_url?: string; foreign_landing_url: string; url: string; thumbnail?: string; width?: number; height?: number; duration?: number; filesize?: number }
function openverseItem(x: OpenverseItem, kind: MediaKind): Found[] {
  const license = freeLicense(x.license === 'pdm' ? 'Public domain' : x.license === 'cc0' ? 'CC0' : `CC ${x.license} ${x.license_version ?? ''}`);
  const author = x.creator?.trim() ?? '';
  if (!license || (needsAuthor(license) && !author)) return [];
  return [{
    id: `openverse:${kind}:${x.id}`, kind, title: x.title ?? '', author, license, page: x.foreign_landing_url, file: x.url,
    ...(x.license_url ? { licenseUrl: x.license_url } : {}), ...(kind === 'image' && x.thumbnail ? { thumbnail: x.thumbnail } : {}), ...(x.width && x.height ? { width: x.width, height: x.height } : {}),
    ...(x.duration ? { durationSec: Math.round(x.duration / 100) / 10 } : {}), ...(x.filesize ? { sizeMB: mb(x.filesize) } : {}),
  }];
}

// ---------------------------------------------------------------- Pexels
interface PexelsPhoto { id: number; width: number; height: number; url: string; photographer: string; alt?: string; src: { original: string; medium: string } }
interface PexelsVideo { id: number; width: number; height: number; duration: number; url: string; image: string; user: { name: string }; video_files: { width: number; height: number; link: string; file_type: string; size?: number }[] }
const PEXELS = { license: 'Pexels License', licenseUrl: 'https://www.pexels.com/license/' };
function pexels<T>(route: string, guard?: Guard): Promise<T> {
  const key = process.env.PEXELS_API_KEY;
  if (!key) throw new Error('Pexels needs a key, in the environment variable PEXELS_API_KEY.');
  return fetchJson<T>(`https://api.pexels.com/${route}`, { authorization: key }, guard);
}
const pexelsPhoto = (p: PexelsPhoto): Found => ({ id: `pexels:photo:${p.id}`, kind: 'image', title: p.alt ?? '', author: p.photographer, ...PEXELS, page: p.url, file: p.src.original, thumbnail: p.src.medium, width: p.width, height: p.height });
function pexelsVideo(v: PexelsVideo): Found[] {
  // Full HD is the size of our films: above it, the smallest one that is enough.
  const files = v.video_files.filter((f) => f.file_type === 'video/mp4').sort((a, b) => a.width - b.width);
  const f = files.find((x) => Math.max(x.width, x.height) >= 1920) ?? files.at(-1);
  return f ? [{ id: `pexels:video:${v.id}`, kind: 'video', title: '', author: v.user.name, ...PEXELS, page: v.url, file: f.link, thumbnail: v.image, width: f.width, height: f.height, durationSec: v.duration, ...(f.size ? { sizeMB: mb(f.size) } : {}) }] : [];
}

// ---------------------------------------------------------------- Search
async function searchOne(source: MediaSource, query: string, kind: MediaKind, limit: number, guard?: Guard): Promise<Found[]> {
  if (source === 'commons') return commons({ generator: 'search', gsrnamespace: '6', gsrsearch: `${query} filetype:${kind === 'image' ? 'bitmap' : kind}`, gsrlimit: String(Math.min(50, limit * 4)) }, guard);
  if (source === 'pexels') {
    if (kind === 'audio') return [];
    const q = new URLSearchParams({ query, per_page: String(Math.min(40, limit * 2)) });
    return kind === 'image' ? (await pexels<{ photos: PexelsPhoto[] }>(`v1/search?${q}`, guard)).photos.map(pexelsPhoto) : (await pexels<{ videos: PexelsVideo[] }>(`videos/search?${q}`, guard)).videos.flatMap(pexelsVideo);
  }
  if (kind === 'video') return [];
  const q = new URLSearchParams({ q: query, page_size: '20', license: 'cc0,pdm,by,by-sa', mature: 'false' });
  return (await fetchJson<{ results: OpenverseItem[] }>(`https://api.openverse.org/v1/${kind === 'image' ? 'images' : 'audio'}/?${q}`, undefined, guard)).results.flatMap((x) => openverseItem(x, kind));
}

/** Without a source: every catalogue that can answer, one result from each in turn. A silent catalogue is reported, and the others answer in its place. */
export async function searchMedia(query: string, options: MediaSearch = {}): Promise<{ items: MediaItem[]; problems: string[] }> {
  const kind = options.kind ?? 'image';
  const limit = Math.min(24, options.limit ?? 8);
  const sources: MediaSource[] = options.source ? [options.source] : ['commons', ...(kind === 'video' ? [] : ['openverse' as const]), ...(process.env.PEXELS_API_KEY && kind !== 'audio' ? ['pexels' as const] : [])];
  const asked = sources.filter((s) => s !== options.except);
  const problems: string[] = [];
  const lists = await Promise.all(asked.map((s) => searchOne(s, query, kind, limit, options.guard).catch((e: Error) => { problems.push(`${s}: ${e.message}`); return []; })));
  if (options.source && options.source !== 'pexels' && problems.length) {
    const others = await searchMedia(query, { ...options, source: undefined, except: options.source });
    return { items: others.items, problems: [...problems, ...others.problems] };
  }
  const wide = lists.map((l) => l.filter((m) => m.kind === kind && (kind === 'audio' || !m.width || m.width >= (options.minWidth ?? 1000))));
  const items: Found[] = [];
  for (let i = 0; items.length < limit && wide.some((l) => i < l.length); i++) for (const l of wide) if (l[i] && items.length < limit && !items.some((x) => x.page === l[i]!.page)) items.push(l[i]!);
  return { items: items.map(({ file: _file, ...item }) => item), problems };
}

// ---------------------------------------------------------------- Download
async function find(id: string, guard?: Guard): Promise<Found | undefined> {
  if (id.startsWith('commons:File:')) return (await commons({ titles: id.slice(8) }, guard))[0];
  const [source, type, key] = id.split(':');
  if (source === 'openverse' && (type === 'image' || type === 'audio') && /^[\w-]+$/.test(key ?? '')) return openverseItem(await fetchJson<OpenverseItem>(`https://api.openverse.org/v1/${type === 'image' ? 'images' : 'audio'}/${key}/`, undefined, guard), type)[0];
  if (source === 'pexels' && /^\d+$/.test(key ?? '')) return type === 'photo' ? pexelsPhoto(await pexels(`v1/photos/${key}`, guard)) : type === 'video' ? pexelsVideo(await pexels(`videos/videos/${key}`, guard))[0] : undefined;
  throw new Error(`Unknown media id "${id}". Use one given by search_stock_media.`);
}

/** The real type, read in the first bytes: a name or a header can lie. */
export function sniff(b: Buffer): { ext: string; kinds: MediaKind[] } | undefined {
  const at = (i: number, s: string) => b.subarray(i, i + s.length).toString('latin1') === s;
  if (b[0] === 0xff && b[1] === 0xd8 && b[2] === 0xff) return { ext: 'jpg', kinds: ['image'] };
  if (at(0, '\x89PNG\r\n\x1a\n')) return { ext: 'png', kinds: ['image'] };
  if (at(0, 'RIFF') && at(8, 'WEBP')) return { ext: 'webp', kinds: ['image'] };
  if (at(0, 'RIFF') && at(8, 'WAVE')) return { ext: 'wav', kinds: ['audio'] };
  if (at(4, 'ftyp')) return { ext: 'mp4', kinds: ['video', 'audio'] };
  if (at(0, '\x1aE\xdf\xa3')) return { ext: 'webm', kinds: ['video', 'audio'] };
  if (at(0, 'OggS')) return { ext: 'ogg', kinds: ['video', 'audio'] };
  if (at(0, 'fLaC')) return { ext: 'flac', kinds: ['audio'] };
  if (at(0, 'ID3') || (b[0] === 0xff && (b[1]! & 0xe0) === 0xe0)) return { ext: 'mp3', kinds: ['audio'] };
  return undefined;
}

export const LIMITS_MB: Record<MediaKind, number> = { image: 40, video: 300, audio: 60 };
const TO_FILL = ['subjects', 'checkedBy', 'burnedInText', 'logo', 'identifiablePeople'];
export interface Downloaded { file: string; card: string; kind: MediaKind; sizeMB: number; license: string; attribution: string; restrictions?: string; toFill: string[] }

export async function downloadMedia(id: string, options: { outDir: string; name?: string; maxMB?: number; guard?: Guard }): Promise<Downloaded> {
  const item = await find(id, options.guard);
  if (!item) throw new Error(`Refused: "${id}" is not found, or its licence is missing or does not allow a published film.`);
  const maxMB = Math.min(options.maxMB ?? LIMITS_MB[item.kind], LIMITS_MB[item.kind]);
  if (item.sizeMB && item.sizeMB > maxMB) throw new Error(`Too big: ${item.sizeMB} MB, the limit is ${maxMB} MB.`);
  const base = (options.name ?? item.title.replace(/\.\w{2,4}$/, '')).normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 60) || id.replace(/\W+/g, '-');
  const dir = path.resolve(options.outDir);
  const card = path.join(dir, `${base}.media.json`);
  const taken = () => fs.existsSync(dir) && fs.readdirSync(dir).some((f) => f.replace(/(\.media)?\.\w+$/, '') === base && !f.endsWith('.part'));
  if (taken()) throw new Error(`"${base}" already exists in this folder. Choose another name: nothing is replaced.`);
  fs.mkdirSync(dir, { recursive: true });
  const part = path.join(dir, `${base}.part`);
  const got = await safeFetch(item.file, { maxBytes: maxMB * 1e6, timeoutMs: 180_000, file: part, ...(options.guard ? { guard: options.guard } : {}) });
  try {
    const head = Buffer.alloc(16);
    const fd = fs.openSync(part, 'r');
    fs.readSync(fd, head, 0, 16, 0);
    fs.closeSync(fd);
    const type = sniff(head);
    if (!type?.kinds.includes(item.kind)) throw new Error(`Refused: the file received is not ${item.kind === 'image' ? 'an image' : item.kind === 'video' ? 'a video' : 'a sound'}.`);
    const facts = await measure(part, item.kind);
    const file = path.join(dir, `${base}.${type.ext}`);
    const word = { image: 'Photo', video: 'Vidéo', audio: 'Son' }[item.kind];
    const place = { commons: 'Wikimedia Commons', openverse: new URL(item.page).hostname.replace(/^www\./, ''), pexels: 'Pexels' }[id.split(':')[0] as MediaSource];
    const attribution = `${word} : ${item.author || 'auteur inconnu'}, ${place}, ${item.license === 'Public domain' ? 'domaine public' : item.license}`;
    // What only eyes can tell is left out on purpose: the film engine refuses the file until someone has looked.
    fs.writeFileSync(card, `${JSON.stringify({ sha256: got.sha256, origin: item.page, title: item.title, author: item.author, license: item.license, licenseUrl: item.licenseUrl, attribution, restrictions: item.restrictions, retrievedAt: new Date().toISOString().slice(0, 10), ...facts }, null, 2)}\n`, { flag: 'wx' });
    fs.renameSync(part, file);
    return { file, card, kind: item.kind, sizeMB: mb(got.bytes), ...facts, license: item.license, attribution, ...(item.restrictions ? { restrictions: item.restrictions } : {}), toFill: TO_FILL };
  } finally { fs.rmSync(part, { force: true }); }
}

/** Opens the file for real: a cut or broken one is refused. */
async function measure(file: string, kind: MediaKind): Promise<{ width?: number; height?: number; durationSec?: number }> {
  const { stdout } = await promisify(execFile)('ffprobe', ['-v', 'error', '-protocol_whitelist', 'file', '-show_entries', 'stream=codec_type,width,height:format=duration', '-of', 'json', file], { timeout: 30_000 }).catch(() => { throw new Error('Refused: the file received cannot be opened.'); });
  const r = JSON.parse(stdout) as { streams?: { codec_type: string; width?: number; height?: number }[]; format?: { duration?: string } };
  const s = r.streams?.find((x) => x.codec_type === (kind === 'audio' ? 'audio' : 'video'));
  if (!s || (kind !== 'audio' && !s.width)) throw new Error('Refused: the file received is empty.');
  // A header can be right and the rest missing: the first picture or sound must really decode.
  await promisify(execFile)('ffmpeg', ['-v', 'error', '-xerror', ...(kind === 'image' ? ['-err_detect', 'explode'] : []), '-protocol_whitelist', 'file', '-i', file, ...(kind === 'audio' ? ['-t', '1', '-vn'] : ['-frames:v', '1', '-an']), '-f', 'null', '-'], { timeout: 60_000 }).catch(() => { throw new Error('Refused: the file received is damaged.'); });
  const seconds = Number(r.format?.duration);
  return { ...(s.width ? { width: s.width, height: s.height! } : {}), ...(kind !== 'image' && seconds > 0 ? { durationSec: Math.round(seconds * 10) / 10 } : {}) };
}

/** Small pictures of the results, to choose with one's eyes before downloading anything. */
export async function thumbnails(items: MediaItem[], guard?: Guard): Promise<{ id: string; data: Buffer; mime: string }[]> {
  const got = await Promise.all(items.map(async (m) => {
    if (!m.thumbnail) return [];
    const r = await safeFetch(m.thumbnail, { maxBytes: 1.5e6, timeoutMs: 15_000, ...(guard ? { guard } : {}) }).catch(() => undefined);
    const type = r && sniff(r.body);
    return type?.kinds.includes('image') ? [{ id: m.id, data: r!.body, mime: type.ext === 'jpg' ? 'image/jpeg' : `image/${type.ext}` }] : [];
  }));
  return got.flat();
}
