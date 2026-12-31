/**
 * The only door from MDE to the Internet. Whatever the address says, a request can only reach a public machine:
 * the name is resolved here, checked here, and the connection is made to that very address (no second lookup).
 */
import crypto from 'node:crypto';
import dns from 'node:dns/promises';
import fs from 'node:fs';
import http from 'node:http';
import https from 'node:https';
import net, { BlockList, type LookupFunction } from 'node:net';
import { Transform, type Readable, Writable } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import { setTimeout as sleep } from 'node:timers/promises';
import zlib from 'node:zlib';

const NOT_PUBLIC_V4 = new BlockList();
for (const [ip, bits] of [['0.0.0.0', 8], ['10.0.0.0', 8], ['100.64.0.0', 10], ['127.0.0.0', 8], ['169.254.0.0', 16], ['172.16.0.0', 12], ['192.0.0.0', 24], ['192.0.2.0', 24], ['192.88.99.0', 24], ['192.168.0.0', 16], ['198.18.0.0', 15], ['198.51.100.0', 24], ['203.0.113.0', 24], ['224.0.0.0', 3]] as const) NOT_PUBLIC_V4.addSubnet(ip, bits);
// In IPv6 only 2000::/3 is public; inside it, some ranges hide an IPv4 address or are examples.
const PUBLIC_V6 = new BlockList();
PUBLIC_V6.addSubnet('2000::', 3, 'ipv6');
const NOT_PUBLIC_V6 = new BlockList();
for (const [ip, bits] of [['2001::', 23], ['2001:db8::', 32], ['2002::', 16], ['3fff::', 20]] as const) NOT_PUBLIC_V6.addSubnet(ip, bits, 'ipv6');

/** Extracts the embedded IPv4 address from RFC 6052 NAT64 well-known (64:ff9b::/96) or local-use (64:ff9c::/96) IPv6 addresses. */
function extractNat64Ipv4(ip: string): string | null {
  const lower = ip.toLowerCase();
  if (!lower.startsWith('64:ff9b:') && !lower.startsWith('64:ff9c:')) return null;
  let normalized = lower;
  const lastColon = normalized.lastIndexOf(':');
  const tail = normalized.slice(lastColon + 1);
  if (net.isIPv4(tail)) {
    const [a, b, c, d] = tail.split('.').map(Number);
    normalized = `${normalized.slice(0, lastColon + 1)}${((a! << 8) | b!).toString(16)}:${((c! << 8) | d!).toString(16)}`;
  }
  const halves = normalized.split('::');
  if (halves.length > 2) return null;
  const left = halves[0] ? halves[0].split(':').filter(Boolean) : [];
  const right = halves.length === 2 && halves[1] ? halves[1].split(':').filter(Boolean) : [];
  const missing = 8 - left.length - right.length;
  if (halves.length === 2 ? missing < 0 : left.length !== 8) return null;
  const parts = halves.length === 2 ? [...left, ...Array(missing).fill('0'), ...right] : left;
  if (parts.length !== 8) return null;
  const h = parts.map((p) => Number.parseInt(p, 16));
  if (h.some((n) => !Number.isFinite(n) || n < 0 || n > 0xffff)) return null;
  if (h[0] !== 0x0064 || (h[1] !== 0xff9b && h[1] !== 0xff9c)) return null;
  if (h[2] !== 0 || h[3] !== 0 || h[4] !== 0 || h[5] !== 0) return null;
  return `${(h[6]! >> 8) & 0xff}.${h[6]! & 0xff}.${(h[7]! >> 8) & 0xff}.${h[7]! & 0xff}`;
}

export function isPublicIp(raw: string): boolean {
  const ip = String(raw ?? '').trim().replace(/^\[|\]$/g, '').replace(/%.*$/, '');
  if (net.isIPv4(ip)) return !NOT_PUBLIC_V4.check(ip);
  if (!net.isIPv6(ip)) return false;
  const nat64V4 = extractNat64Ipv4(ip);
  if (nat64V4 !== null) return !NOT_PUBLIC_V4.check(nat64V4, 'ipv4');
  return PUBLIC_V6.check(ip, 'ipv6') && !NOT_PUBLIC_V6.check(ip, 'ipv6');
}

/** What decides where a request may go. Replaced only by tests, from code: no tool or setting gives access to it. */
export interface Guard { resolve(host: string): Promise<string[]>; isPublic(ip: string): boolean; ports: readonly number[] }
export const PUBLIC_ONLY: Guard = { resolve: async (host) => (await dns.lookup(host, { all: true })).map((r) => r.address), isPublic: isPublicIp, ports: [80, 443] };

const refuse = (why: string) => new Error(`SSRF blocked: ${why}`);

/** Checks the address itself: protocol, port, name. Does not ask the DNS. */
export function parsePublicUrl(raw: string, guard: Guard = PUBLIC_ONLY): URL {
  let url: URL;
  try { url = new URL(raw); } catch { throw refuse(`invalid URL "${raw}"`); }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') throw refuse(`disallowed protocol "${url.protocol}"`);
  if (url.username || url.password) throw refuse('credentials in the URL');
  const port = Number(url.port || (url.protocol === 'https:' ? 443 : 80));
  if (!guard.ports.includes(port)) throw refuse(`disallowed port ${port}`);
  checkHost(url.hostname);
  return url;
}
function checkHost(raw: string): string {
  const host = raw.toLowerCase().replace(/^\[|\]$/g, '').replace(/\.$/, '');
  if (!host || host === 'localhost' || /\.(localhost|local|internal|lan|home\.arpa)$/.test(host)) throw refuse(`disallowed local hostname "${host}"`);
  return host;
}

/** The public addresses of a host. One private address among them is enough to refuse it. */
export async function publicAddresses(rawHost: string, guard: Guard = PUBLIC_ONLY): Promise<string[]> {
  const host = checkHost(rawHost);
  let ips: string[];
  if (net.isIP(host)) ips = [host];
  else try { ips = await guard.resolve(host); } catch { throw refuse(`DNS lookup failed for "${host}"`); }
  if (!ips.length) throw refuse(`no DNS records for "${host}"`);
  const bad = ips.find((ip) => !guard.isPublic(ip));
  if (bad) throw refuse(`"${host}" leads to the private address "${bad}"`);
  return ips;
}

export interface FetchOptions { maxBytes: number; timeoutMs?: number; headers?: Record<string, string>; guard?: Guard; /** Where to write the body. Otherwise it is kept in memory. */ file?: string }
export interface Fetched { url: string; status: number; type: string; body: Buffer; bytes: number; sha256: string }
const AGENT = 'mde-media-client/1.0';
const REDIRECTS = 5;
/** A site that is busy says so, and answers a moment later. */
const BUSY = [429, 502, 503, 504];
const TRIES = 3;

export async function safeFetch(raw: string, options: FetchOptions): Promise<Fetched> {
  const guard = options.guard ?? PUBLIC_ONLY;
  const signal = AbortSignal.timeout(options.timeoutMs ?? 30_000);
  let url = parsePublicUrl(raw, guard);
  let headers = options.headers ?? {};
  let tries = 1;
  for (let hop = 0; ; hop++) {
    const ips = await publicAddresses(url.hostname, guard);
    const lookup = ((_host: string, o: { all?: boolean }, done: (e: null, a: unknown, f?: number) => void) => {
      const list = ips.map((address) => ({ address, family: net.isIP(address) }));
      if (o.all) done(null, list); else done(null, list[0]!.address, list[0]!.family);
    }) as unknown as LookupFunction;
    const res = await new Promise<http.IncomingMessage>((resolve, reject) => {
      const req = (url.protocol === 'https:' ? https : http).get(url, { lookup, signal, headers: { 'user-agent': AGENT, accept: '*/*', 'accept-encoding': 'gzip, br', ...headers } }, resolve);
      req.on('error', (e) => reject(signal.aborted ? new Error(`Too slow: nothing complete from ${url.hostname} in time.`) : e));
    });
    const status = res.statusCode ?? 0;
    if ([301, 302, 303, 307, 308].includes(status) && res.headers.location) {
      res.destroy();
      if (hop >= REDIRECTS) throw new Error(`Too many redirects from ${new URL(raw).hostname}.`);
      const next = parsePublicUrl(new URL(res.headers.location, url).href, guard);
      if (url.protocol === 'https:' && next.protocol === 'http:') throw refuse('redirect from https to http');
      // A key is for the site it was given for, never for the next one.
      if (next.origin !== url.origin) headers = {};
      url = next;
      continue;
    }
    if (BUSY.includes(status) && tries < TRIES) {
      res.destroy();
      const asked = Number(res.headers['retry-after']);
      const wait = Number.isFinite(asked) && asked > 0 ? asked * 1000 : 700 * tries;
      // Longer than this, the person is better served by another source.
      if (wait <= 8000) { tries++; hop--; await sleep(wait, undefined, { signal }).catch(() => { throw new Error(`Too slow: nothing complete from ${url.hostname} in time.`); }); continue; }
    }
    if (BUSY.includes(status)) { res.destroy(); throw new Error(`${url.hostname} is busy (HTTP ${status}). Try again in a minute, or use another source.`); }
    if (status < 200 || status > 299) { res.destroy(); throw new Error(`${url.hostname} answered HTTP ${status}.`); }
    return { url: url.href, status, type: String(res.headers['content-type'] ?? '').toLowerCase(), ...(await receive(res, options, signal)) };
  }
}

async function receive(res: http.IncomingMessage, { maxBytes, file }: FetchOptions, signal: AbortSignal): Promise<Pick<Fetched, 'body' | 'bytes' | 'sha256'>> {
  const tooBig = () => new Error(`Too big: more than ${(maxBytes / 1e6).toFixed(1)} MB.`);
  if (Number(res.headers['content-length'] ?? 0) > maxBytes) { res.destroy(); throw tooBig(); }
  const hash = crypto.createHash('sha256');
  const chunks: Buffer[] = [];
  let bytes = 0;
  // Counted after decompression: a small archive can hide a huge file.
  const count = new Transform({ transform(chunk: Buffer, _e, done) { bytes += chunk.length; if (bytes > maxBytes) return done(tooBig()); hash.update(chunk); done(null, chunk); } });
  const sink = file ? fs.createWriteStream(file, { flags: 'wx' }) : new Writable({ write(chunk: Buffer, _e, done) { chunks.push(chunk); done(); } });
  const coding = res.headers['content-encoding'];
  const steps: (Readable | Transform | Writable)[] = [res, ...(coding === 'gzip' ? [zlib.createGunzip()] : coding === 'br' ? [zlib.createBrotliDecompress()] : []), count, sink];
  try { await pipeline(steps as never, { signal }); } catch (e) {
    if (file && (e as NodeJS.ErrnoException).code !== 'EEXIST') fs.rmSync(file, { force: true });
    throw signal.aborted ? new Error('Too slow: the file was not complete in time.') : e;
  }
  return { body: Buffer.concat(chunks), bytes, sha256: hash.digest('hex') };
}

export async function fetchJson<T>(url: URL | string, headers?: Record<string, string>, guard?: Guard): Promise<T> {
  const r = await safeFetch(String(url), { maxBytes: 8e6, headers: { accept: 'application/json', ...headers }, ...(guard ? { guard } : {}) });
  let answer: T & { error?: { info?: string } };
  try { answer = JSON.parse(r.body.toString('utf8')); } catch { throw new Error(`${new URL(r.url).hostname} did not answer in JSON.`); }
  // Wikimedia reports its errors in a successful answer: read as "no result", they would lie.
  if (answer?.error?.info) throw new Error(`${new URL(r.url).hostname}: ${answer.error.info.slice(0, 200)}`);
  return answer;
}
