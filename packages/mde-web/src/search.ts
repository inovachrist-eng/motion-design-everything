/** Finds pages. Wikipedia needs no key; Brave covers the whole web and needs BRAVE_SEARCH_API_KEY. */
import { fetchJson, type Guard } from './safe-fetch.ts';

export interface WebResult { title: string; url: string; summary: string; date?: string }
export interface SearchOptions { limit?: number; lang?: string; source?: 'auto' | 'wikipedia' | 'brave'; guard?: Guard }
const plain = (s: string) => s.replace(/<[^>]+>/g, '').replace(/&quot;/g, '"').replace(/&#0?39;/g, "'").replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&nbsp;/g, ' ').replace(/&amp;/g, '&').replace(/\s+/g, ' ').trim();
export { plain as plainText };

export async function searchWeb(query: string, options: SearchOptions = {}): Promise<{ source: string; items: WebResult[]; note?: string }> {
  const key = process.env.BRAVE_SEARCH_API_KEY;
  const lang = options.lang ?? 'fr';
  if (!/^[a-z]{2,3}$/.test(lang)) throw new Error('The language is a short code, such as fr or en.');
  const limit = Math.min(20, options.limit ?? 8);
  if (options.source === 'brave' && !key) throw new Error('Brave needs a key, in the environment variable BRAVE_SEARCH_API_KEY.');
  if (options.source === 'brave' || (options.source !== 'wikipedia' && key)) {
    const url = new URL('https://api.search.brave.com/res/v1/web/search');
    url.search = String(new URLSearchParams({ q: query, count: String(limit), search_lang: lang }));
    const r = await fetchJson<{ web?: { results?: { title: string; url: string; description?: string; page_age?: string }[] } }>(url, { 'x-subscription-token': key! }, options.guard);
    return { source: 'brave', items: (r.web?.results ?? []).map((x) => ({ title: plain(x.title), url: x.url, summary: plain(x.description ?? ''), ...(x.page_age ? { date: x.page_age.slice(0, 10) } : {}) })) };
  }
  const url = new URL(`https://${lang}.wikipedia.org/w/api.php`);
  url.search = String(new URLSearchParams({ action: 'query', format: 'json', formatversion: '2', list: 'search', srsearch: query, srlimit: String(limit) }));
  const r = await fetchJson<{ query?: { search: { title: string; snippet: string; timestamp: string }[] } }>(url, undefined, options.guard);
  return {
    source: 'wikipedia',
    items: (r.query?.search ?? []).map((x) => ({ title: x.title, url: `https://${lang}.wikipedia.org/wiki/${encodeURIComponent(x.title.replace(/ /g, '_'))}`, summary: plain(x.snippet), date: x.timestamp.slice(0, 10) })),
    ...(options.source === 'wikipedia' ? {} : { note: 'Wikipedia only: the whole web needs a Brave key. Follow the sources of the article with read_webpage (links: true).' }),
  };
}
