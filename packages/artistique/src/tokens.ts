/**
 * Single source of truth for Editorial Tech Motion Design tokens.
 * Zero off-token electric blues (#2563EB, #38BDF8, #60A5FA, #3B82F6) allowed in UI accents.
 */
export const TOKENS = {
  canvas: '#FAF7F2',
  cardLight: '#FFFFFF',
  cardDark: '#1A1918',
  codeDark: '#1E1E1E',
  codeHeader: '#252526',
  codeHeaderLight: '#F5F2EB',
  codeBorder: '#2D2D2D',
  codeBorderLight: '#E8E2D8',
  accent: '#E85D22',
  accentSoft: '#FFF7ED',
  amber: '#D99B26',
  success: '#229A52',
  successOnDark: '#4ADE80',
  danger: '#DC2626',
  ink: '#141413',
  muted: '#57534E',
  neutral: '#E8E2D8',
  connector: '#A8A29E',
  textOnDark: '#F5F2EB',
} as const;

export const EDITORIAL_HEX_WHITELIST = new Set<string>([
  '#FAF7F2',
  '#FFFFFF',
  '#1A1918',
  '#1E1E1E',
  '#252526',
  '#F5F2EB',
  '#2D2D2D',
  '#E85D22',
  '#FFF7ED',
  '#FDBA74',
  '#FDE8D7',
  '#D99B26',
  '#E5A93C',
  '#229A52',
  '#4ADE80',
  '#86EFAC',
  '#DC2626',
  '#FCA5A5',
  '#141413',
  '#57534E',
  '#E8E2D8',
  '#A8A29E',
  '#6E7681',
  '#92400E',
  '#B45309',
]);

export const FORBIDDEN_ELECTRIC_BLUES = new Set<string>([
  '#2563EB',
  '#38BDF8',
  '#60A5FA',
  '#3B82F6',
  '#0EA5E9',
  '#93C5FD',
]);

export const SAFE_ZONE = {
  top: 72,
  bottom: 72,
  left: 96,
  right: 96,
} as const;

/**
 * Official Mapper Design Tokens extracted from the Mapper project (frontend/src/index.css)
 * (Bricolage Grotesque display, Plus Jakarta Sans body, JetBrains Mono code).
 */
export const MAPPER_TOKENS = {
  canvas: '#F5F5F6',
  cardLight: '#FFFFFF',
  cardDark: '#0A0A0B',
  codeDark: '#1E1E1E',
  codeHeader: '#252526',
  codeBorder: '#2D2D2D',
  accent: '#2563EB',
  accentSoft: '#EFF6FF',
  primaryHover: '#26262A',
  amber: '#D99B26',
  success: '#229A52',
  successOnDark: '#4ADE80',
  danger: '#DC2626',
  ink: '#0A0A0B',
  muted: '#5C5C62',
  neutral: '#E7E7EA',
  connector: '#A1A1AA',
  textOnDark: '#F5F5F6',
} as const;
