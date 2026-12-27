/**
 * Universal French Editorial Typography & HTML escaping utility for MDE v7.1.
 * Prevents orphaned punctuation (?, !, :, ;, %, €, ¥, », «) and splits in thousands separators
 * across ALL renderers (compiler, archetypes, metaphor-diagram, vector-story, diagrams, spatial-world).
 */
export function escHtml(s: unknown): string {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

export function formatFrenchTypography(s: unknown): string {
  return escHtml(s)
    // Narrow non-breaking space between digit thousands groups (e.g. "7 260" -> "7&#8239;260")
    .replace(/(\d)\s+(?=\d{3}\b)/g, '$1&#8239;')
    // Narrow non-breaking space before French high punctuation & percent
    .replace(/\s+([?!;%])/g, '&#8239;$1')
    // Non-breaking space before colon, closing guillemet, and currency units
    .replace(/\s+([:»€¥$]|Md€)/g, '&nbsp;$1')
    // Non-breaking space after opening guillemet
    .replace(/(«)\s+/g, '$1&nbsp;');
}
