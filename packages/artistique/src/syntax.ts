function escHtml(s: string): string {
  return s
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

const TOKEN_RE =
  /(\/\*.*?\*\/|\/\/.*$)|("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')|(@(?:import|theme|media|layer|container|apply)\b)|(<\/?[a-zA-Z][\w-]*|\/?>)|\b(module|exports|const|let|return|export|import|from|extend)\b|\b(\d+(?:\.\d+)?(?:px|rem|em|%|ms|s)?)\b/g;

/**
 * Single-pass zero-dependency syntax highlighter for CSS/SCSS, HTML/JSX, JS/TS, and Tailwind classes.
 */
export function highlightCodeLine(rawLine: string): string {
  if (!rawLine.trim()) return '&nbsp;';

  let out = '';
  let lastIdx = 0;
  for (const m of rawLine.matchAll(TOKEN_RE)) {
    const idx = m.index ?? 0;
    if (idx > lastIdx) {
      out += escHtml(rawLine.slice(lastIdx, idx));
    }
    const [full, comment, str, atRule, tag, kw, num] = m;
    const safe = escHtml(full);
    if (comment) out += `<span class="text-slate-400 italic">${safe}</span>`;
    else if (str) out += `<span class="text-emerald-300">${safe}</span>`;
    else if (atRule) out += `<span class="text-fuchsia-400 font-semibold">${safe}</span>`;
    else if (tag) out += `<span class="text-sky-400">${safe}</span>`;
    else if (kw) out += `<span class="text-violet-400 font-semibold">${safe}</span>`;
    else if (num) out += `<span class="text-amber-300">${safe}</span>`;
    else out += safe;
    lastIdx = idx + full.length;
  }
  if (lastIdx < rawLine.length) {
    out += escHtml(rawLine.slice(lastIdx));
  }
  return out;
}
