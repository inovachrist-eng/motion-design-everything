import { highlightCodeLine } from './syntax.ts';

function esc(s: string): string {
  return s
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

/**
 * Smart language inference inspired by the Mapper project (extension + content heuristics).
 */
export function inferCodeLanguage(hint?: string, code?: string): string {
  const f = (hint ?? '').toLowerCase();
  if (f.endsWith('.rs') || f.includes('rust')) return 'rust';
  if (f.endsWith('.php') || f.includes('php')) return 'php';
  if (f.endsWith('.tsx')) return 'tsx';
  if (f.endsWith('.ts') || f.includes('typescript')) return 'typescript';
  if (f.endsWith('.jsx')) return 'jsx';
  if (f.endsWith('.js') || f.includes('javascript')) return 'javascript';
  if (f.endsWith('.py') || f.includes('python')) return 'python';
  if (f.endsWith('.go') || f.includes('golang')) return 'go';
  if (f.endsWith('.css') || f.includes('scss')) return 'css';
  if (f.endsWith('.html') || f.includes('html')) return 'html';
  if (f.endsWith('.json') || f.includes('json')) return 'json';
  if (f.endsWith('.sh') || f.includes('bash') || f.includes('terminal')) return 'bash';

  const sample = (code ?? '').trim();
  if (sample.startsWith('<?php')) return 'php';
  if (/\b(pub fn|fn main|let mut|Result<|impl\s)\b/.test(sample)) return 'rust';
  if (sample.startsWith('{') || sample.startsWith('[')) return 'json';
  if (sample.startsWith('<')) return 'html';
  if (/^(import |export |const |await |type |interface )/.test(sample)) return 'typescript';
  if (/^(def |from |import )/.test(sample)) return 'python';
  return 'typescript';
}

export interface CodeSurfaceOptions {
  lines: string[];
  filename: string;
  badge?: string;
  badgeVariant?: 'danger' | 'success' | 'accent' | 'neutral';
  theme?: 'dark-plus' | 'vitesse-dark' | 'github-dark' | 'github-light';
  focusLines?: number[];
  addedLines?: number[];
  removedLines?: number[];
}

/**
 * Offline VS Code TextMate syntax highlighter powered by Shiki.
 * Wraps cleanly (`whitespace-pre-wrap break-words`) and auto-fits font size so zero lines ever clip.
 */
export async function highlightBlockWithShiki(
  lines: string[],
  filename: string,
  theme: 'dark-plus' | 'vitesse-dark' | 'github-dark' | 'github-light' = 'dark-plus',
  opts: { focusLines?: number[]; addedLines?: number[]; removedLines?: number[] } = {},
): Promise<string> {
  const code = lines.join('\n');
  const lang = inferCodeLanguage(filename, code);
  const maxLen = lines.reduce((m, l) => Math.max(m, l.length), 0);
  const sizeClass = maxLen > 68 ? 'text-[14px]' : maxLen > 48 ? 'text-[16px]' : 'text-[18px]';
  const focusSet = opts.focusLines?.length ? new Set(opts.focusLines) : null;
  const addedSet = new Set(opts.addedLines || []);
  const removedSet = new Set(opts.removedLines || []);

  let renderedLines: string[] | null = null;
  try {
    const { codeToHtml } = await import('shiki/bundle/web');
    const html = await codeToHtml(code, { lang, theme: theme === 'dark-plus' ? 'github-dark' : theme });
    const matches = [...html.matchAll(/<span class="line">([\s\S]*?)<\/span>(?=\n|<\/code>)/g)];
    if (matches.length > 0) {
      renderedLines = matches.map((m) => m[1] || '&nbsp;');
    }
  } catch {
    renderedLines = null;
  }

  const finalLines = renderedLines ?? lines.map((l) => highlightCodeLine(l));
  return finalLines
    .map((content, idx) => {
      const lineNo = idx + 1;
      const isDimmed = focusSet && !focusSet.has(lineNo);
      const isAdded = addedSet.has(lineNo);
      const isRemoved = removedSet.has(lineNo);
      const rowBg = isAdded
        ? 'bg-[#229A52]/18 border-l-2 border-[#229A52]'
        : isRemoved
          ? 'bg-[#DC2626]/18 border-l-2 border-[#DC2626]'
          : focusSet && focusSet.has(lineNo)
            ? 'bg-white/[0.06] border-l-2 border-[#E85D22]'
            : 'border-l-2 border-transparent';
      const opStyle = isDimmed ? 'opacity:0.35;' : '';
      return `<div class="art-code-line flex items-start gap-4 px-3 py-0.5 leading-[1.6] ${sizeClass} ${rowBg}" style="${opStyle}">
        <span class="w-7 shrink-0 text-right select-none text-xs text-[#6E7681] font-mono pr-2 border-r border-[#2D2D2D]">${lineNo}</span>
        <span class="flex-1 min-w-0 whitespace-pre-wrap break-words font-mono">${content}</span>
      </div>`;
    })
    .join('');
}

/**
 * Reusable VS Code-grade CodeSurface inspired by the Mapper project (vscode-code-view.tsx).
 */
export function renderCodeSurfaceShell(
  highlightedLinesHtml: string,
  opts: { filename: string; badge?: string; badgeVariant?: 'danger' | 'success' | 'accent' | 'neutral'; iconHtml?: string },
): string {
  const badgeColors = {
    danger: 'bg-[#DC2626]/20 text-[#FCA5A5] border-[#DC2626]/40',
    success: 'bg-[#229A52]/20 text-[#86EFAC] border-[#229A52]/40',
    accent: 'bg-[#E85D22]/20 text-[#FDBA74] border-[#E85D22]/40',
    neutral: 'bg-white/10 text-[#CCCCCC] border-white/15',
  };
  const bClass = badgeColors[opts.badgeVariant || 'neutral'];
  return `<div class="art-card overflow-hidden rounded-[14px] border border-[#2D2D2D] bg-[#1E1E1E] text-[#F5F2EB] shadow-[0_14px_36px_rgba(20,18,15,0.18)]">
    <div class="flex items-center justify-between gap-3 border-b border-[#2D2D2D] bg-[#252526] px-4 py-2.5">
      <div class="flex items-center gap-2.5 min-w-0">
        ${opts.iconHtml || ''}
        <span class="truncate font-mono text-sm font-medium text-[#CCCCCC]">${esc(opts.filename)}</span>
      </div>
      ${opts.badge ? `<span class="shrink-0 px-2.5 py-0.5 rounded-md border text-[11px] font-mono font-bold uppercase tracking-wider ${bClass}">${esc(opts.badge)}</span>` : ''}
    </div>
    <div class="py-3.5 px-1 overflow-hidden">${highlightedLinesHtml}</div>
  </div>`;
}
