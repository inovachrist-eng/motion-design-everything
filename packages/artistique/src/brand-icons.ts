import crypto from 'node:crypto';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { renderLucideIcon } from './icons.ts';

export interface BrandIconEntry {
  slug: string;
  title: string;
  hex: string;
  path: string;
  svg: string;
}

const ALIASES: Record<string, string> = {
  ts: 'typescript',
  js: 'javascript',
  node: 'nodedotjs',
  nodejs: 'nodedotjs',
  tailwind: 'tailwindcss',
  claude: 'anthropic',
  copilot: 'githubcopilot',
  postgres: 'postgresql',
  pg: 'postgresql',
  mongo: 'mongodb',
  golang: 'go',
  vue: 'vuedotjs',
  vuejs: 'vuedotjs',
  reactjs: 'react',
  next: 'nextdotjs',
  nextjs: 'nextdotjs',
  py: 'python',
  python3: 'python',
  k8s: 'kubernetes',
  gh: 'github',
  vscode: 'visualstudiocode',
  three: 'threedotjs',
  threejs: 'threedotjs',
  css3: 'css',
  html5: 'html5',
  rustlang: 'rust',
  cpp: 'cplusplus',
  csharp: 'csharp',
  openai: 'openai',
  gemini: 'googlegemini',
  deepseek: 'deepseek',
  bun: 'bun',
  deno: 'deno',
  vite: 'vite',
  laravel: 'laravel',
  supabase: 'supabase',
  vercel: 'vercel',
  cloudflare: 'cloudflare',
  figma: 'figma',
  stripe: 'stripe',
  docker: 'docker',
  git: 'git',
  linux: 'linux',
  ffmpeg: 'ffmpeg',
};

const LUCIDE_ALIASES: Record<string, string> = {
  arrow: 'arrow-right',
  chart: 'bar-chart-3',
  speed: 'zap',
  lock: 'shield',
  ai: 'sparkles',
  brain: 'cpu',
  web: 'globe',
  box: 'layers',
  check: 'check',
};

const LUCIDE_UI_NAMES = [
  'shield', 'cpu', 'zap', 'database', 'terminal', 'sparkles', 'code', 'layers',
  'clock', 'globe', 'server', 'bot', 'activity', 'award', 'rocket', 'check',
];

let known: Map<string, BrandIconEntry> | undefined;
/** Five megabytes of logos: read at the first one asked for, not at each start of the AI server. */
function brands(): Map<string, BrandIconEntry> {
  if (known) return known;
  known = new Map();
  for (const val of Object.values(createRequire(import.meta.url)('simple-icons') as Record<string, unknown>)) {
    if (val && typeof val === 'object' && 'slug' in val && 'path' in val && 'hex' in val) {
      const entry = val as BrandIconEntry;
      known.set(entry.slug.toLowerCase(), entry);
    }
  }
  return known;
}

export function getBrandIcon(rawName?: string): BrandIconEntry | undefined {
  if (!rawName) return undefined;
  const key = String(rawName).trim().toLowerCase().replace(/[^a-z0-9]/g, '');
  if (!key) return undefined;
  const resolved = ALIASES[key] || key;
  const exact = brands().get(resolved);
  if (exact) return exact;
  // Never hijack known Lucide UI icon names with fuzzy brand prefix matches (e.g. 'shield' -> 'Shields.io')
  if (LUCIDE_UI_NAMES.includes(key) || LUCIDE_ALIASES[key]) return undefined;
  // Fuzzy prefix fallback for small models emitting near-miss brand slugs
  if (key.length >= 3) {
    for (const [slug, entry] of brands().entries()) {
      const normTitle = entry.title.toLowerCase().replace(/[^a-z0-9]/g, '');
      if (slug.startsWith(key) || normTitle.startsWith(key)) {
        return entry;
      }
    }
  }
  return undefined;
}

export function isBrandIcon(name: string): boolean {
  return Boolean(getBrandIcon(name));
}

/**
 * Unboxed large brand showcase icon (48-72px) — never trapped in a grey square div.
 * Falls back to crisp Lucide UI icon when name is not a brand slug.
 */
export function renderBrandShowcaseIcon(
  name: string,
  opts: { size?: number; color?: string; useBrandColor?: boolean } = {},
): string {
  const size = opts.size ?? 56;
  const brand = getBrandIcon(name);
  if (brand) {
    const fill = opts.useBrandColor === false && opts.color ? opts.color : `#${brand.hex}`;
    return `<svg role="img" aria-label="${brand.title}" viewBox="0 0 24 24" width="${size}" height="${size}" fill="${fill}" style="display:inline-block;flex-shrink:0;filter:drop-shadow(0 6px 14px rgba(20,18,15,0.10));" xmlns="http://www.w3.org/2000/svg"><path d="${brand.path}"/></svg>`;
  }
  const uiKey = name.trim().toLowerCase();
  return renderLucideIcon(LUCIDE_ALIASES[uiKey] || name, Math.min(size, 36), opts.color || 'currentColor');
}

/**
 * 3-Tier Smart Icon Renderer:
 * Tier 1: Official brand/tech SVG from `simple-icons` (3,200+ logos with official brand hex colors).
 * Tier 2: UI icon from `lucide` (`icons.ts`).
 */
export function renderSmartIcon(
  name?: string,
  opts: { size?: number; color?: string; useBrandColor?: boolean } = {},
): string {
  if (!name) return '';
  const size = opts.size ?? 28;
  const brand = getBrandIcon(name);
  if (brand) {
    const fill = opts.useBrandColor === false && opts.color ? opts.color : `#${brand.hex}`;
    return `<svg role="img" aria-label="${brand.title}" viewBox="0 0 24 24" width="${size}" height="${size}" fill="${fill}" xmlns="http://www.w3.org/2000/svg"><path d="${brand.path}"/></svg>`;
  }
  const uiKey = String(name).trim().toLowerCase();
  return renderLucideIcon(LUCIDE_ALIASES[uiKey] || name, size, opts.color || 'currentColor');
}

export function searchAvailableIcons(query: string, limit = 12): Array<{ name: string; source: 'simple-icons' | 'lucide'; hex?: string }> {
  const q = query.trim().toLowerCase();
  const results: Array<{ name: string; source: 'simple-icons' | 'lucide'; hex?: string }> = [];
  for (const [slug, item] of brands().entries()) {
    if (results.length >= limit) break;
    if (!q || slug.includes(q) || item.title.toLowerCase().includes(q)) {
      results.push({ name: slug, source: 'simple-icons', hex: `#${item.hex}` });
    }
  }
  for (const ui of LUCIDE_UI_NAMES) {
    if (results.length >= limit) break;
    if (!q || ui.includes(q)) {
      results.push({ name: ui, source: 'lucide' });
    }
  }
  return results;
}

/**
 * Tier 3: Online Iconify API fallback with local SHA-256 disk cache (.media-cache/icons/).
 */
export async function fetchIconifySvg(
  prefix: string,
  name: string,
  cacheDir = path.resolve(process.env.MDE_CACHE_DIR ?? '.media-cache', 'icons'),
): Promise<string | null> {
  fs.mkdirSync(cacheDir, { recursive: true });
  const key = crypto.createHash('sha256').update(`${prefix}:${name}`).digest('hex').slice(0, 14);
  const filePath = path.join(cacheDir, `${prefix}-${name}-${key}.svg`);
  if (fs.existsSync(filePath)) {
    return fs.readFileSync(filePath, 'utf8');
  }
  try {
    const res = await fetch(`https://api.iconify.design/${encodeURIComponent(prefix)}/${encodeURIComponent(name)}.svg`);
    if (!res.ok) return null;
    const svg = await res.text();
    if (!svg.includes('<svg')) return null;
    fs.writeFileSync(filePath, svg, 'utf8');
    return svg;
  } catch {
    return null;
  }
}
