/** A tiny Internet on this computer: 127.0.0.2 plays the public web, 127.0.0.1 the private machine nobody may reach. */
import http from 'node:http';
import type { AddressInfo } from 'node:net';
import type { Guard } from '../safe-fetch.ts';

export type Handler = (req: http.IncomingMessage, res: http.ServerResponse) => void;
export async function openWorld(pages: Record<string, Handler>) {
  const seen: { url: string; headers: http.IncomingHttpHeaders }[] = [];
  const secrets: string[] = [];
  const web = http.createServer((req, res) => { seen.push({ url: req.url!, headers: req.headers }); (pages[req.url!] ?? ((_q, r) => { r.writeHead(404); r.end(); }))(req, res); });
  await new Promise<void>((ok) => { web.listen(0, '127.0.0.2', ok); });
  const port = (web.address() as AddressInfo).port;
  const secret = http.createServer((req, res) => { secrets.push(req.url!); res.writeHead(200, { 'access-control-allow-origin': '*' }); res.end('SECRET'); });
  await new Promise<void>((ok) => { secret.listen(port, '127.0.0.1', ok); });
  const names: Record<string, string[]> = { 'site.test': ['127.0.0.2'], 'other.test': ['127.0.0.2'], 'intranet.test': ['127.0.0.1'], 'mixed.test': ['127.0.0.2', '127.0.0.1'] };
  const guard: Guard = { resolve: async (h) => names[h] ?? [], isPublic: (ip) => ip === '127.0.0.2', ports: [port] };
  return { port, guard, seen, secrets, names, at: (path: string, host = 'site.test') => `http://${host}:${port}${path}`, close: () => { for (const s of [web, secret]) { s.closeAllConnections(); s.close(); } } };
}
