/**
 * Chrome looks names up by itself, so checking an address beforehand is not enough. Here every byte it sends
 * goes through a small local proxy, which applies the same rule as `safeFetch` to every image, script and redirect.
 */
import http from 'node:http';
import net from 'node:net';
import type { AddressInfo } from 'node:net';
import type { Browser } from 'playwright-core';
import { findChrome } from '../../mde-stage/src/node/chrome.ts';
import { parsePublicUrl, PUBLIC_ONLY, publicAddresses, type Guard } from './safe-fetch.ts';

export async function startGuardedProxy(guard: Guard = PUBLIC_ONLY): Promise<{ url: string; close(): void }> {
  const open = new Set<net.Socket>();
  const keep = (s: net.Socket) => { open.add(s); s.on('close', () => open.delete(s)); s.on('error', () => s.destroy()); return s; };
  const server = http.createServer((req, res) => {
    void (async () => {
      const url = parsePublicUrl(req.url ?? '', guard);
      const [host] = await publicAddresses(url.hostname, guard);
      const { 'proxy-connection': _p, ...headers } = req.headers;
      const up = http.request({ host, port: url.port || 80, method: req.method, path: url.pathname + url.search, headers }, (r) => { res.writeHead(r.statusCode ?? 502, r.headers); r.pipe(res); });
      up.on('error', () => res.destroy());
      req.pipe(up);
    })().catch(() => { res.writeHead(403); res.end(); });
  });
  server.on('connection', keep);
  server.on('connect', (req, client: net.Socket, head: Buffer) => {
    void (async () => {
      const url = parsePublicUrl(`https://${req.url}`, guard);
      const [host] = await publicAddresses(url.hostname, guard);
      const up = keep(net.connect(Number(url.port || 443), host, () => { client.write('HTTP/1.1 200 OK\r\n\r\n'); up.write(head); up.pipe(client); client.pipe(up); }));
      up.on('close', () => client.destroy());
      client.on('close', () => up.destroy());
    })().catch(() => client.end('HTTP/1.1 403 Forbidden\r\n\r\n'));
  });
  await new Promise<void>((ok) => { server.listen(0, '127.0.0.1', ok); });
  return { url: `http://127.0.0.1:${(server.address() as AddressInfo).port}`, close: () => { server.close(); for (const s of open) s.destroy(); } };
}

/** A Chrome that can only see the public Internet. */
export async function openGuardedBrowser(options: { guard?: Guard; chrome?: string } = {}): Promise<{ browser: Browser; close(): Promise<void> }> {
  const proxy = await startGuardedProxy(options.guard);
  try {
    // Heavy: read when a page is really opened.
    const { chromium } = await import('playwright-core');
    const browser = await chromium.launch({
      executablePath: options.chrome || findChrome(), headless: true,
      // "<-loopback>": without it, Chrome would reach this computer directly.
      proxy: { server: proxy.url, bypass: '<-loopback>' },
      args: ['--no-first-run', '--no-default-browser-check', '--force-webrtc-ip-handling-policy=disable_non_proxied_udp'],
    });
    return { browser, close: async () => { await browser.close(); proxy.close(); } };
  } catch (e) { proxy.close(); throw e; }
}
